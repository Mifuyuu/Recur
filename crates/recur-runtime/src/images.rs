//! Pictures. Files stay packed inside the program; only what is on screen is unpacked, straight to
//! the size it is drawn at, and never more than a fixed amount.
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender};

/// A picture file built into the app. Its size was read when the app was built.
#[derive(Clone, Copy)]
pub struct ImageFile {
    pub name: &'static str,
    /// As shown: after turning it the way the camera was held.
    pub width: u32,
    pub height: u32,
    /// EXIF orientation, 1 to 8.
    pub turn: u8,
    pub data: &'static [u8],
}

/// Pixels ready to draw, 0xAARRGGBB with colours already multiplied by alpha.
pub struct Pixmap {
    pub w: u32,
    pub h: u32,
    pub px: Box<[u32]>,
    pub opaque: bool,
}
impl Pixmap {
    fn bytes(&self) -> usize {
        self.px.len() * 4
    }
}

struct Kept {
    map: Pixmap,
    used: u32,
}

type Answer = (u16, (u32, u32), Done);
/// The picture, or that it cannot be shown.
type Done = Result<Pixmap, Trouble>;
#[cfg(feature = "pictures")]
use crate::outside::{Order, Outside, Trouble, FIRST};
#[cfg(not(feature = "pictures"))]
struct Trouble;

/// One picture to unpack.
enum Job {
    Built(ImageFile),
    #[cfg(feature = "pictures")]
    Outside(Order),
}
impl Job {
    fn run(&self, to: (u32, u32), limit: usize) -> Done {
        match self {
            #[cfg(feature = "pictures")]
            Job::Built(f) => unpack(f, to.0, to.1, limit).ok_or(Trouble::Broken),
            #[cfg(not(feature = "pictures"))]
            Job::Built(f) => unpack(f, to.0, to.1, limit).ok_or(Trouble),
            #[cfg(feature = "pictures")]
            Job::Outside(o) => o.unpack(to),
        }
    }
    /// Quick enough to be done while the window waits.
    fn is_small(&self) -> bool {
        match self {
            Job::Built(f) => f.width as u64 * f.height as u64 <= QUICK,
            #[cfg(feature = "pictures")]
            Job::Outside(_) => false,
        }
    }
}

struct Worker {
    ask: Sender<(Job, u16, (u32, u32), usize)>,
    answer: Receiver<Answer>,
}

pub struct Images {
    files: &'static [ImageFile],
    /// Bytes for finished pictures, and the same again for unpacking one at a time.
    half: usize,
    kept: HashMap<u16, Kept>,
    failed: Vec<u16>,
    waiting: Option<u16>,
    /// Pictures on screen in this frame and the largest size each is drawn at.
    wanted: Vec<(u16, (u32, u32))>,
    frame: u32,
    /// Below 1 when everything on screen together would not fit: all of it gets a little coarser.
    quality: f32,
    worker: Option<Worker>,
    /// Calls the window back when a picture is ready. Without it everything is unpacked at once.
    pub(crate) wake: Option<Box<dyn Fn() + Send + Sync>>,
    /// The window is being resized; keep stretching old pixels until it stops.
    pub(crate) moving: bool,
    #[cfg(feature = "pictures")]
    pub(crate) outside: Outside,
    /// Pictures from outside that turned out to be damaged since somebody looked.
    #[cfg(feature = "pictures")]
    pub(crate) broke: Vec<u16>,
}

/// Larger pictures are unpacked beside the window's own thread, so that it never stalls.
const QUICK: u64 = 700_000;

impl Images {
    pub fn new(files: &'static [ImageFile], limit: usize) -> Images {
        Images {
            files, half: limit / 2, kept: HashMap::new(), failed: Vec::new(), waiting: None, wanted: Vec::new(), frame: 0, quality: 1.0,
            worker: None, wake: None, moving: false, #[cfg(feature = "pictures")] outside: Default::default(), #[cfg(feature = "pictures")] broke: Vec::new(),
        }
    }

    #[cfg(feature = "live")]
    pub fn same_files(&self, files: &[ImageFile]) -> bool {
        self.files.len() == files.len() && self.files.iter().zip(files).all(|(a, b)| a.name == b.name && std::ptr::eq(a.data, b.data))
    }
    pub(crate) fn find(&self, name: &str) -> Option<u16> {
        let i = self.files.iter().position(|f| f.name == name);
        if i.is_none() && !name.is_empty() {
            eprintln!("recur: no picture {name:?} was built into this app");
        }
        i.map(|i| i as u16)
    }
    pub(crate) fn size(&self, i: u16) -> Option<(u32, u32)> {
        #[cfg(feature = "pictures")]
        if i >= FIRST {
            return self.outside.size(i);
        }
        let f = &self.files[i as usize];
        Some((f.width, f.height))
    }
    pub(crate) fn is_empty(&self) -> bool {
        #[cfg(feature = "pictures")]
        if !self.outside.is_empty() {
            return false;
        }
        self.files.is_empty()
    }
    /// What has to be done to show this one, if it can be.
    fn job(&self, i: u16) -> Option<Job> {
        #[cfg(feature = "pictures")]
        if i >= FIRST {
            return self.outside.order(i).map(Job::Outside);
        }
        (!self.failed.contains(&i)).then(|| Job::Built(self.files[i as usize]))
    }
    /// Nobody shows it any more, or it is another one now.
    #[cfg(feature = "pictures")]
    pub(crate) fn let_go(&mut self, i: u16) {
        self.kept.remove(&i);
    }

    pub(crate) fn begin(&mut self) {
        self.frame = self.frame.wrapping_add(1);
        self.wanted.clear();
    }
    /// Notes that a picture is on screen at this size, in real pixels.
    pub(crate) fn want(&mut self, i: u16, w: u32, h: u32) {
        let Some((nw, nh)) = self.size(i) else { return };
        // Never larger than the file itself: that would hold more bytes and no more detail.
        let s = (w.min(nw).max(1), h.min(nh).max(1));
        match self.wanted.iter_mut().find(|x| x.0 == i) {
            Some(x) => x.1 = (x.1 .0.max(s.0), x.1 .1.max(s.1)),
            None => self.wanted.push((i, s)),
        }
    }

    /// Unpacks what is missing. Returns whether some of it will only be ready later.
    pub(crate) fn settle(&mut self) -> bool {
        self.receive();
        let total: f64 = self.wanted.iter().map(|w| w.1 .0 as f64 * w.1 .1 as f64 * 4.0).sum();
        let q = if total > self.half as f64 { (self.half as f64 / total).sqrt() as f32 * 0.99 } else { 1.0 };
        // Small changes are not worth unpacking everything again.
        if q < self.quality || q > self.quality * 1.15 || q == 1.0 {
            self.quality = q;
        }
        let q = self.quality;
        let wanted: Vec<(u16, (u32, u32))> = self.wanted.iter().map(|&(i, (w, h))| (i, (((w as f32 * q) as u32).max(1), ((h as f32 * q) as u32).max(1)))).collect();
        for &(i, _) in &wanted {
            if let Some(k) = self.kept.get_mut(&i) {
                k.used = self.frame;
            }
        }
        let mut later = false;
        for (i, size) in wanted {
            let have = self.kept.get(&i).map(|k| (k.map.w, k.map.h));
            if have == Some(size) || (self.moving && have.is_some()) {
                continue;
            }
            let Some(job) = self.job(i) else { continue };
            if self.waiting.is_some() {
                later = true;
                continue;
            }
            if self.wake.is_some() && !job.is_small() {
                self.ask(job, i, size);
                later = true;
            } else {
                let done = job.run(size, self.half);
                self.keep(i, done);
            }
        }
        later
    }

    fn ask(&mut self, job: Job, i: u16, size: (u32, u32)) {
        let wake = self.wake.take();
        let w = self.worker.get_or_insert_with(|| {
            let (ask, jobs) = std::sync::mpsc::channel::<(Job, u16, (u32, u32), usize)>();
            let (tell, answer) = std::sync::mpsc::channel();
            let wake = wake.unwrap();
            let work = move || {
                for (job, i, size, limit) in jobs {
                    let done = job.run(size, limit);
                    if tell.send((i, size, done)).is_err() {
                        return;
                    }
                    wake();
                }
            };
            std::thread::Builder::new().name("pictures".into()).stack_size(512 * 1024).spawn(work).expect("a thread for pictures");
            Worker { ask, answer }
        });
        // `wake` now lives in the thread; what is left only says that there is one.
        self.wake = Some(Box::new(|| {}));
        self.waiting = w.ask.send((job, i, size, self.half)).is_ok().then_some(i);
    }

    fn receive(&mut self) {
        while let Some((i, _, done)) = self.worker.as_ref().and_then(|w| w.answer.try_recv().ok()) {
            self.waiting = None;
            self.keep(i, done);
        }
    }

    fn keep(&mut self, i: u16, done: Done) {
        #[cfg(feature = "pictures")]
        let done = match done {
            // It may have been exchanged or dropped while somebody was busy with it.
            Ok(m) if i >= FIRST && self.outside.order(i).is_none() => return drop(m),
            Err(t) if i >= FIRST => {
                let broken = matches!(t, Trouble::Broken);
                self.outside.failed(i, t);
                if broken {
                    self.broke.push(i);
                }
                return;
            }
            d => d,
        };
        let Ok(map) = done else {
            eprintln!("recur: cannot show the picture {:?}", self.files[i as usize].name);
            self.failed.push(i);
            return;
        };
        self.kept.remove(&i);
        // Make room: what has been off screen longest goes first.
        while self.bytes() + map.bytes() > self.half {
            let Some(old) = self.kept.iter().min_by_key(|(_, k)| k.used).map(|(i, _)| *i) else { break };
            self.kept.remove(&old);
        }
        self.kept.insert(i, Kept { map, used: self.frame });
    }

    pub(crate) fn get(&self, i: u16) -> Option<&Pixmap> {
        self.kept.get(&i).map(|k| &k.map)
    }
    pub(crate) fn bytes(&self) -> usize {
        self.kept.values().map(|k| k.map.bytes()).sum()
    }
}

/// Shrinks a picture while its rows arrive, so the full picture is never held. Averages all pixels
/// that fall into each new one.
struct Shrink {
    from: (u32, u32),
    to: (u32, u32),
    turn: u8,
    row: Vec<[f32; 4]>,
    /// Part of the current new row that is filled, in old rows.
    filled: f32,
    y: u32,
    out: Vec<u32>,
    opaque: bool,
}

impl Shrink {
    /// `to` is the size after turning.
    fn new(from: (u32, u32), to: (u32, u32), turn: u8) -> Shrink {
        let to = if turn >= 5 { (to.1, to.0) } else { to };
        Shrink { from, to, turn, row: vec![[0.0; 4]; to.0 as usize], filled: 0.0, y: 0, out: vec![0; to.0 as usize * to.1 as usize], opaque: true }
    }

    fn row(&mut self, mut pixel: impl FnMut(usize) -> [u8; 4]) {
        // One old row, squeezed sideways, spread over the new rows it touches.
        let (fw, tw) = (self.from.0 as usize, self.to.0 as usize);
        let step = fw as f32 / tw as f32;
        let mut line = vec![[0.0f32; 4]; tw];
        let mut x = 0usize;
        let mut left = 1.0f32;
        let mut p = premultiply(pixel(0));
        for d in line.iter_mut() {
            let mut need = step;
            while need > 1e-4 && x < fw {
                let take = need.min(left);
                (0..4).for_each(|c| d[c] += p[c] * take);
                need -= take;
                left -= take;
                if left <= 1e-4 {
                    x += 1;
                    left = 1.0;
                    if x < fw {
                        p = premultiply(pixel(x));
                    }
                }
            }
            (0..4).for_each(|c| d[c] /= step - need.max(0.0).min(step - 1e-4));
        }
        let step = self.from.1 as f32 / self.to.1 as f32;
        let mut left = 1.0f32;
        while left > 1e-4 && self.y < self.to.1 {
            let take = (step - self.filled).min(left);
            for (r, d) in self.row.iter_mut().zip(&line) {
                (0..4).for_each(|c| r[c] += d[c] * take);
            }
            self.filled += take;
            left -= take;
            if self.filled >= step - 1e-3 {
                self.finish_row();
            }
        }
    }

    fn finish_row(&mut self) {
        let (w, h) = (self.to.0 as usize, self.to.1 as usize);
        let y = self.y as usize;
        let k = 1.0 / self.filled.max(1e-4);
        for x in 0..w {
            let v = self.row[x].map(|v| (v * k + 0.5) as u32);
            self.opaque &= v[3] >= 255;
            let at = match self.turn {
                2 => y * w + (w - 1 - x),
                3 => (h - 1 - y) * w + (w - 1 - x),
                4 => (h - 1 - y) * w + x,
                5 => x * h + y,
                6 => x * h + (h - 1 - y),
                7 => (w - 1 - x) * h + (h - 1 - y),
                8 => (w - 1 - x) * h + y,
                _ => y * w + x,
            };
            self.out[at] = v[3].min(255) << 24 | v[0].min(255) << 16 | v[1].min(255) << 8 | v[2].min(255);
        }
        self.row.fill([0.0; 4]);
        self.filled = 0.0;
        self.y += 1;
    }

    fn done(mut self) -> Pixmap {
        // Rounding may leave the last row a hair short.
        if self.y < self.to.1 && self.filled > 0.0 {
            self.finish_row();
        }
        let (w, h) = if self.turn >= 5 { (self.to.1, self.to.0) } else { self.to };
        Pixmap { w, h, px: self.out.into_boxed_slice(), opaque: self.opaque }
    }
}

fn premultiply([r, g, b, a]: [u8; 4]) -> [f32; 4] {
    if a == 255 {
        return [r as f32, g as f32, b as f32, 255.0];
    }
    let k = a as f32 / 255.0;
    [r as f32 * k, g as f32 * k, b as f32 * k, a as f32]
}

/// Unpacks a picture to a size. `limit` caps the memory used meanwhile.
fn unpack(f: &ImageFile, w: u32, h: u32, limit: usize) -> Option<Pixmap> {
    let from = if f.turn >= 5 { (f.height, f.width) } else { (f.width, f.height) };
    if f.data.starts_with(b"\x89PNG") { png(std::io::Cursor::new(f.data), from, f.turn, (w, h), limit) } else { jpeg(zune_jpeg::zune_core::bytestream::ZCursor::new(f.data), from, f.turn, (w, h), limit) }
}

/// `from` is the size that somebody read before, as stored. A file that says something else now is refused.
pub(crate) fn png(f: impl std::io::BufRead + std::io::Seek, from: (u32, u32), turn: u8, to: (u32, u32), limit: usize) -> Option<Pixmap> {
    let mut d = png::Decoder::new_with_limits(f, png::Limits { bytes: limit });
    d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut r = d.read_info().ok()?;
    let (color, _) = r.output_color_type();
    let n = color.samples();
    let size = (r.info().width, r.info().height);
    if size != from {
        return None;
    }
    let mut s = Shrink::new(size, to, turn);
    let pixel = |row: &[u8], x: usize| {
        let p = &row[x * n..x * n + n];
        match n { 1 => [p[0], p[0], p[0], 255], 2 => [p[0], p[0], p[0], p[1]], 3 => [p[0], p[1], p[2], 255], _ => [p[0], p[1], p[2], p[3]] }
    };
    if r.info().interlaced {
        // The rows of these files are scattered, so the whole picture has to be there at once.
        let mut all = vec![0; r.output_buffer_size().filter(|b| *b <= limit)?];
        let info = r.next_frame(&mut all).ok()?;
        all.chunks(info.line_size).for_each(|row| s.row(|x| pixel(row, x)));
    } else {
        while let Some(row) = r.next_row().ok()? {
            s.row(|x| pixel(row.data(), x));
        }
    }
    Some(s.done())
}

pub(crate) fn jpeg(f: impl zune_jpeg::zune_core::bytestream::ZByteReaderTrait, from: (u32, u32), turn: u8, (w, h): (u32, u32), limit: usize) -> Option<Pixmap> {
    use zune_jpeg::{zune_core::colorspace::ColorSpace, zune_core::options::DecoderOptions, JpegDecoder, JpegScale};
    let options = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGB).set_strict_mode(false);
    let mut d = JpegDecoder::new_with_options(f, options);
    d.decode_headers().ok()?;
    let (w0, h0) = if turn >= 5 { (h, w) } else { (w, h) };
    // The format can leave out detail while unpacking, in steps of an eighth. Take the smallest step
    // that is still large enough, or the largest that fits.
    let full = d.dimensions()?;
    if (full.0 as u32, full.1 as u32) != from {
        return None;
    }
    let size_at = |s: Option<JpegScale>| match s { Some(s) => d.scaled_dimensions(s), None => Some(full) };
    let mut pick = Some(JpegScale::Eighth);
    for s in [Some(JpegScale::Eighth), Some(JpegScale::Quarter), Some(JpegScale::Half), Some(JpegScale::ThreeQuarters), None] {
        let have = size_at(s)?;
        // Three bytes for each finished pixel, and about as much again for each of its two stages.
        if have.0 * have.1 * 9 > limit {
            break;
        }
        pick = s;
        if have.0 >= w0 as usize && have.1 >= h0 as usize {
            break;
        }
    }
    let size = size_at(pick)?;
    let mut all = vec![0u8; size.0 * size.1 * 3];
    match pick { Some(s) => d.decode_scaled_into(s, &mut all), None => d.decode_into(&mut all) }.ok()?;
    drop(d);
    let mut s = Shrink::new((size.0 as u32, size.1 as u32), (w, h), turn);
    all.chunks_exact(size.0 * 3).for_each(|row| s.row(|x| [row[x * 3], row[x * 3 + 1], row[x * 3 + 2], 255]));
    Some(s.done())
}

#[cfg(feature = "pictures")]
pub(crate) fn webp(f: impl std::io::BufRead + std::io::Seek, from: (u32, u32), to: (u32, u32), limit: usize) -> Option<Pixmap> {
    let mut d = image_webp::WebPDecoder::new(f).ok()?;
    d.set_memory_limit(limit);
    if d.dimensions() != from {
        return None;
    }
    // This kind can only be had as a whole.
    let mut all = vec![0; d.output_buffer_size().filter(|b| *b <= limit)?];
    d.read_image(&mut all).ok()?;
    let n = if d.has_alpha() { 4 } else { 3 };
    let mut s = Shrink::new(from, to, 1);
    all.chunks_exact(from.0 as usize * n).for_each(|row| s.row(|x| [row[x * n], row[x * n + 1], row[x * n + 2], if n == 4 { row[x * n + 3] } else { 255 }]));
    Some(s.done())
}

/// What the compiler checks before a file goes into an app: size as shown, turn, and the memory needed
/// to unpack it however small it is drawn.
pub struct Probe {
    pub width: u32,
    pub height: u32,
    pub turn: u8,
    pub needs: usize,
}

pub fn probe(data: &[u8]) -> Result<Probe, String> {
    if data.starts_with(b"\x89PNG") {
        let r = png::Decoder::new(std::io::Cursor::new(data)).read_info().map_err(|e| e.to_string())?;
        let i = r.info();
        let needs = if i.interlaced { r.output_buffer_size().unwrap_or(usize::MAX) } else { 0 };
        return Ok(Probe { width: i.width, height: i.height, turn: 1, needs });
    }
    if data.starts_with(&[0xff, 0xd8]) {
        use zune_jpeg::{zune_core::bytestream::ZCursor, JpegDecoder, JpegScale};
        let mut d = JpegDecoder::new(ZCursor::new(data));
        d.decode_headers().map_err(|e| format!("{e:?}"))?;
        let (w, h) = d.dimensions().ok_or("no size")?;
        let turn = d.exif().and_then(|e| recur_native::exif::turn(e)).unwrap_or(1);
        // Files made to sharpen as they load keep every detail in memory until the end.
        let late = data.windows(2).take_while(|w| *w != [0xff, 0xda]).any(|w| w == [0xff, 0xc2]);
        let needs = if late { w * h * 3 } else { d.scaled_output_buffer_size(JpegScale::Eighth).unwrap_or(0) * 3 };
        let (w, h) = if turn >= 5 { (h, w) } else { (w, h) };
        return Ok(Probe { width: w as u32, height: h as u32, turn, needs });
    }
    Err("not a PNG or JPEG file".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A PNG with a colour for every pixel.
    fn png_file(w: u32, h: u32, f: impl Fn(u32, u32) -> [u8; 4]) -> &'static [u8] {
        let mut out = Vec::new();
        let mut e = png::Encoder::new(&mut out, w, h);
        e.set_color(png::ColorType::Rgba);
        let px: Vec<u8> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).flat_map(|(x, y)| f(x, y)).collect();
        e.write_header().unwrap().write_image_data(&px).unwrap();
        out.leak()
    }
    fn file(data: &'static [u8], turn: u8) -> ImageFile {
        let p = probe(data).unwrap();
        let (width, height) = if turn >= 5 { (p.height, p.width) } else { (p.width, p.height) };
        ImageFile { name: "x", width, height, turn, data }
    }

    #[test]
    fn same_size_keeps_every_pixel_and_shrinking_averages() {
        let d = png_file(8, 4, |x, y| [(x * 30) as u8, (y * 60) as u8, 7, 255]);
        let m = unpack(&file(d, 1), 8, 4, 1 << 20).unwrap();
        assert!(m.opaque);
        assert_eq!(m.px[1 * 8 + 3], 0xff00_0000 | 90 << 16 | 60 << 8 | 7);
        let m = unpack(&file(d, 1), 4, 2, 1 << 20).unwrap();
        assert_eq!((m.w, m.h), (4, 2));
        assert_eq!(m.px[0], 0xff00_0000 | 15 << 16 | 30 << 8 | 7);
        // Sizes that do not divide evenly still use every pixel.
        let white = png_file(37, 23, |_, _| [255; 4]);
        for (w, h) in [(5, 3), (36, 22), (1, 1), (37, 1), (13, 23)] {
            let m = unpack(&file(white, 1), w, h, 1 << 20).unwrap();
            assert!(m.px.iter().all(|p| *p == 0xffff_ffff), "{w}x{h}");
        }
    }

    #[test]
    fn see_through_pixels_do_not_bleed_colour() {
        let d = png_file(2, 1, |x, _| if x == 0 { [255, 0, 0, 0] } else { [0, 0, 255, 255] });
        let m = unpack(&file(d, 1), 1, 1, 1 << 20).unwrap();
        assert!(!m.opaque);
        assert_eq!(m.px[0], 0x8000_0080);
    }

    #[test]
    fn all_eight_turns() {
        // Letters are pixels: ab / cd / ef, stored as turn 1.
        let d = png_file(2, 3, |x, y| [(y * 2 + x) as u8 + 1, 0, 0, 255]);
        let read = |t: u8| {
            let f = file(d, t);
            unpack(&f, f.width, f.height, 1 << 20).unwrap().px.iter().map(|p| (b'a' + (p >> 16) as u8 - 1) as char).collect::<String>()
        };
        assert_eq!([1, 2, 3, 4, 5, 6, 7, 8].map(read), ["abcdef", "badcfe", "fedcba", "efcdab", "acebdf", "ecafdb", "fdbeca", "bdface"]);
    }

    #[test]
    fn total_stays_below_the_limit() {
        let d = png_file(200, 200, |x, y| [x as u8, y as u8, 0, 255]);
        let files: &'static [ImageFile] = (0..6).map(|_| file(d, 1)).collect::<Vec<_>>().leak();
        let mut im = Images::new(files, 400_000);
        im.begin();
        (0..6).for_each(|i| im.want(i, 200, 200));
        assert!(!im.settle());
        assert!((0..6).all(|i| im.get(i).is_some()), "all six are shown, only coarser");
        assert!(im.bytes() <= 200_000, "{}", im.bytes());
        assert!(im.get(0).unwrap().w > 80);
        // One alone is sharp again, and the ones off screen make room.
        im.begin();
        im.want(3, 200, 200);
        im.settle();
        assert_eq!(im.get(3).unwrap().w, 200);
        assert!(im.bytes() <= 200_000);
    }

    #[test]
    fn broken_files_do_not_stop_the_app() {
        let good = png_file(20, 20, |x, y| [x as u8, y as u8, 9, 255]);
        for cut in [9, 40, good.len() / 2, good.len() - 5] {
            let f = ImageFile { name: "x", width: 20, height: 20, turn: 1, data: good[..cut].to_vec().leak() };
            let _ = unpack(&f, 10, 10, 1 << 20);
        }
        let f = ImageFile { name: "x", width: 20, height: 20, turn: 1, data: b"\xff\xd8 not a picture" };
        assert!(unpack(&f, 10, 10, 1 << 20).is_none());
        assert!(probe(b"GIF89a").is_err());
    }
}
