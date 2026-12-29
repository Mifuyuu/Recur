//! Icon, version and manifest of a Windows program, written by hand so that making an app needs no
//! resource compiler.
use std::path::Path;

/// Sizes that Windows asks for, from the title bar to the largest view of a folder.
const SIZES: [u32; 8] = [16, 20, 24, 32, 40, 48, 64, 256];

pub struct Resources {
    /// Kind, number, contents. Sorted, as the format wants it.
    items: Vec<(u16, u16, Vec<u8>)>,
}

pub struct About<'a> {
    pub title: &'a str,
    pub publisher: &'a str,
    /// Empty if there is none.
    pub version: &'a str,
    /// File name, `todo.exe`.
    pub file: &'a str,
    /// Shows task dialogs, so it needs the newer controls.
    pub dialogs: bool,
}

struct Picture {
    size: u32,
    /// Red, green, blue, alpha.
    dots: Vec<u8>,
}

fn read(png: &[u8]) -> Result<Picture, String> {
    let mut d = png::Decoder::new_with_limits(std::io::Cursor::new(png), png::Limits { bytes: 1 << 28 });
    d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut r = d.read_info().map_err(|_| "The icon must be a PNG file that is not damaged".to_string())?;
    let (w, h) = (r.info().width, r.info().height);
    if w != h || !(256..=4096).contains(&w) {
        return Err(format!("The icon must be a square image, 256 to 4096 pixels on each side. This one is {w} x {h}"));
    }
    let mut buf = vec![0; r.output_buffer_size().ok_or("The icon is too large")?];
    let i = r.next_frame(&mut buf).map_err(|_| "The icon must be a PNG file that is not damaged".to_string())?;
    let dots = match i.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::GrayscaleAlpha => buf.chunks_exact(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        c => return Err(format!("The icon uses a kind of color that is not supported yet ({c:?})")),
    };
    Ok(Picture { size: w, dots })
}

impl Picture {
    /// Every new dot is the average of what it covers, weighted by how solid that is.
    fn shrink(&self, to: u32) -> Picture {
        let (n, k) = (self.size as usize, self.size as f64 / to as f64);
        // Which old dots one new dot covers, and how much of each.
        let cover = |i: u32| -> Vec<(usize, f64)> {
            let (a, b) = (i as f64 * k, (i + 1) as f64 * k);
            (a as usize..(b.ceil() as usize).min(n)).map(|x| (x, (b.min(x as f64 + 1.0) - a.max(x as f64)).max(0.0))).collect()
        };
        let spans: Vec<_> = (0..to).map(cover).collect();
        let mut dots = Vec::with_capacity((to * to * 4) as usize);
        for y in &spans {
            for x in &spans {
                let mut sum = [0.0; 4];
                let mut all = 0.0;
                for (sy, wy) in y {
                    for (sx, wx) in x {
                        let p = &self.dots[(sy * n + sx) * 4..][..4];
                        let (w, solid) = (wx * wy, p[3] as f64 / 255.0);
                        all += w;
                        sum[3] += w * solid;
                        for c in 0..3 {
                            sum[c] += w * solid * p[c] as f64;
                        }
                    }
                }
                let solid = sum[3];
                for c in 0..3 {
                    dots.push(if solid > 0.0 { (sum[c] / solid).round() as u8 } else { 0 });
                }
                dots.push((solid / all * 255.0).round() as u8);
            }
        }
        Picture { size: to, dots }
    }

    fn png(&self) -> Vec<u8> {
        let mut out = Vec::new();
        let mut e = png::Encoder::new(&mut out, self.size, self.size);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        e.set_compression(png::Compression::High);
        e.write_header().and_then(|mut w| w.write_image_data(&self.dots)).expect("writing to memory");
        out
    }

    /// A bitmap as icons hold it: twice as high, because an old-style mask follows, and upside down.
    fn bitmap(&self) -> Vec<u8> {
        let n = self.size;
        let mut b = Vec::new();
        for v in [40, n, n * 2, 1 | 32 << 16, 0, n * n * 4, 0, 0, 0, 0] {
            b.extend(v.to_le_bytes());
        }
        for row in self.dots.chunks_exact(n as usize * 4).rev() {
            b.extend(row.chunks_exact(4).flat_map(|p| [p[2], p[1], p[0], p[3]]));
        }
        let line = n.div_ceil(32) as usize * 4;
        for row in self.dots.chunks_exact(n as usize * 4).rev() {
            let mut bits = vec![0u8; line];
            for (x, p) in row.chunks_exact(4).enumerate() {
                if p[3] == 0 {
                    bits[x / 8] |= 0x80 >> (x % 8);
                }
            }
            b.extend(bits);
        }
        b
    }
}

fn wide(s: &str) -> Vec<u8> {
    s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

/// One part of a version resource: length, length of its value, kind, name, value, parts inside.
fn part(name: &str, value: &[u8], text: bool, inside: &[Vec<u8>]) -> Vec<u8> {
    fn pad(b: &mut Vec<u8>) {
        while b.len() % 4 != 0 {
            b.push(0);
        }
    }
    let mut b = vec![0; 4];
    b.extend((text as u16).to_le_bytes());
    b.extend(wide(name));
    pad(&mut b);
    b.extend(value);
    for i in inside {
        pad(&mut b);
        b.extend(i);
    }
    let all = b.len() as u16;
    let own = if text { value.len() / 2 } else { value.len() } as u16;
    b[..2].copy_from_slice(&all.to_le_bytes());
    b[2..4].copy_from_slice(&own.to_le_bytes());
    b
}

fn version(a: &About) -> Vec<u8> {
    let v = recur_installer::version::parse(a.version).unwrap_or_default();
    let (hi, lo) = ((v[0] as u32) << 16 | v[1] as u32, (v[2] as u32) << 16 | v[3] as u32);
    let mut fixed = Vec::new();
    for n in [0xFEEF04BD, 0x10000, hi, lo, hi, lo, 0x3f, 0, 0x40004, 1, 0, 0, 0u32] {
        fixed.extend(n.to_le_bytes());
    }
    let shown = if a.version.is_empty() { "0" } else { a.version };
    let words = [("CompanyName", a.publisher), ("FileDescription", a.title), ("FileVersion", shown), ("InternalName", a.file), ("OriginalFilename", a.file), ("ProductName", a.title), ("ProductVersion", shown)];
    let words: Vec<_> = words.iter().filter(|w| !w.1.is_empty()).map(|(k, v)| part(k, &wide(v), true, &[])).collect();
    // Language 0x0409 with Unicode, which every Windows looks for.
    let table = part("StringFileInfo", &[], true, &[part("040904b0", &[], true, &words)]);
    let langs = part("VarFileInfo", &[], true, &[part("Translation", &[0x09, 0x04, 0xb0, 0x04], false, &[])]);
    part("VS_VERSION_INFO", &fixed, false, &[table, langs])
}

/// Says that the program needs no administrator rights and was made for Windows 10 and 11.
fn manifest(dialogs: bool) -> Vec<u8> {
    let more = if dialogs {
        "<application xmlns=\"urn:schemas-microsoft-com:asm.v3\"><windowsSettings><dpiAwareness xmlns=\"http://schemas.microsoft.com/SMI/2016/WindowsSettings\">PerMonitorV2</dpiAwareness></windowsSettings></application>\
         <dependency><dependentAssembly><assemblyIdentity type=\"win32\" name=\"Microsoft.Windows.Common-Controls\" version=\"6.0.0.0\" processorArchitecture=\"*\" publicKeyToken=\"6595b64144ccf1df\" language=\"*\"/></dependentAssembly></dependency>"
    } else {
        ""
    };
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
         <assembly xmlns=\"urn:schemas-microsoft-com:asm.v1\" manifestVersion=\"1.0\">\
         <trustInfo xmlns=\"urn:schemas-microsoft-com:asm.v3\"><security><requestedPrivileges><requestedExecutionLevel level=\"asInvoker\" uiAccess=\"false\"/></requestedPrivileges></security></trustInfo>\
         <compatibility xmlns=\"urn:schemas-microsoft-com:compatibility.v1\"><application><supportedOS Id=\"{{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}}\"/></application></compatibility>\
         {more}</assembly>"
    )
    .into_bytes()
}

impl Resources {
    /// `icon` is a PNG. Without one, Recur's own is used.
    pub fn new(icon: Option<&Path>, about: &About) -> Result<Resources, String> {
        let png = match icon {
            Some(p) => std::fs::read(p).map_err(|e| format!("Cannot read the icon {}: {e}", p.display()))?,
            None => include_bytes!("../assets/icon.png").to_vec(),
        };
        let picture = read(&png)?;
        let mut items = Vec::new();
        // The group lists every size: width, height, colours, 0, planes, bits, bytes, number.
        let mut group: Vec<u8> = [0u16, 1, SIZES.len() as u16].iter().flat_map(|v| v.to_le_bytes()).collect();
        for (i, size) in SIZES.iter().enumerate() {
            let p = picture.shrink(*size);
            // Only the largest may be a PNG everywhere in Windows.
            let bytes = if *size == 256 { p.png() } else { p.bitmap() };
            group.extend([*size as u8, *size as u8, 0, 0, 1, 0, 32, 0]);
            group.extend((bytes.len() as u32).to_le_bytes());
            group.extend((i as u16 + 1).to_le_bytes());
            items.push((3, i as u16 + 1, bytes));
        }
        items.push((14, 1, group));
        items.push((16, 1, version(about)));
        items.push((24, 1, manifest(about.dialogs)));
        Ok(Resources { items })
    }

    /// A `.res` file, for Microsoft's linker.
    pub fn res(&self) -> Vec<u8> {
        let mut b = Vec::new();
        for (kind, number, data) in [(0u16, 0u16, &Vec::new())].into_iter().chain(self.items.iter().map(|i| (i.0, i.1, &i.2))) {
            b.extend((data.len() as u32).to_le_bytes());
            b.extend(32u32.to_le_bytes());
            for v in [0xffff, kind, 0xffff, number, 0, 0, if kind == 0 { 0 } else { 0x1030 }, if kind == 0 { 0 } else { 0x409 }, 0, 0, 0, 0] {
                b.extend(v.to_le_bytes());
            }
            b.extend(data);
            while b.len() % 4 != 0 {
                b.push(0);
            }
        }
        b
    }

    /// An object file with one `.rsrc` section, for the GNU linker.
    pub fn object(&self) -> Vec<u8> {
        let mut kinds: Vec<u16> = self.items.iter().map(|i| i.0).collect();
        kinds.dedup();
        // Three levels of tables, kind, number, language, then one entry of 16 bytes per item, then
        // the contents. A table is 16 bytes, and 8 for each line in it.
        let level2 = 16 + 8 * kinds.len();
        let level3 = level2 + kinds.len() * 16 + self.items.len() * 8;
        let entries = level3 + self.items.len() * 24;
        let mut data_at = entries + self.items.len() * 16;
        let table = |b: &mut Vec<u8>, lines: usize| {
            b.extend([0; 14]);
            b.extend((lines as u16).to_le_bytes());
        };
        let line = |b: &mut Vec<u8>, id: u16, to: usize, more: bool| {
            b.extend((id as u32).to_le_bytes());
            b.extend((to as u32 | if more { 1 << 31 } else { 0 }).to_le_bytes());
        };
        let mut s = Vec::new();
        table(&mut s, kinds.len());
        let mut at = level2;
        for k in &kinds {
            line(&mut s, *k, at, true);
            at += 16 + 8 * self.items.iter().filter(|i| i.0 == *k).count();
        }
        let mut n = 0;
        for k in &kinds {
            table(&mut s, self.items.iter().filter(|i| i.0 == *k).count());
            for i in self.items.iter().filter(|i| i.0 == *k) {
                line(&mut s, i.1, level3 + n * 24, true);
                n += 1;
            }
        }
        for i in 0..self.items.len() {
            table(&mut s, 1);
            line(&mut s, 0x409, entries + i * 16, false);
        }
        let mut fix = Vec::new();
        let mut contents = Vec::new();
        for i in &self.items {
            fix.push(s.len() as u32);
            for v in [data_at, i.2.len(), 0, 0] {
                s.extend((v as u32).to_le_bytes());
            }
            contents.extend(&i.2);
            while contents.len() % 8 != 0 {
                contents.push(0);
            }
            data_at = entries + self.items.len() * 16 + contents.len();
        }
        s.extend(contents);

        let (raw, fixes) = (20 + 40, 20 + 40 + s.len());
        let mut o = Vec::new();
        // File: x86-64, one section, one symbol with its extra line.
        o.extend(0x8664u16.to_le_bytes());
        o.extend(1u16.to_le_bytes());
        for v in [0, (fixes + fix.len() * 10) as u32, 2, 0] {
            o.extend(v.to_le_bytes());
        }
        // Section: read-only data, on 8 bytes.
        o.extend(b".rsrc\0\0\0");
        for v in [0, 0, s.len() as u32, raw as u32, fixes as u32, 0, fix.len() as u32, 0x4040_0040] {
            o.extend(v.to_le_bytes());
        }
        o.extend(&s);
        // Where the linker has to fill in how far from the start of the program the contents end up.
        for f in &fix {
            o.extend(f.to_le_bytes());
            o.extend(0u32.to_le_bytes());
            o.extend(3u16.to_le_bytes());
        }
        o.extend(b".rsrc\0\0\0");
        o.extend(0u32.to_le_bytes());
        for v in [1u16, 0] {
            o.extend(v.to_le_bytes());
        }
        o.extend([3, 1]);
        o.extend((s.len() as u32).to_le_bytes());
        o.extend((fix.len() as u32).to_le_bytes());
        o.extend([0; 10]);
        // No long names.
        o.extend(4u32.to_le_bytes());
        o
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(size: u32, f: impl Fn(u32, u32) -> [u8; 4]) -> Picture {
        Picture { size, dots: (0..size * size).flat_map(|i| f(i % size, i / size)).collect() }
    }

    #[test]
    fn shrinks_without_dark_edges() {
        // Left half solid red, right half clear but black underneath.
        let p = picture(300, |x, _| if x < 150 { [255, 0, 0, 255] } else { [0, 0, 0, 0] });
        let s = p.shrink(20);
        assert_eq!(s.dots[..4], [255, 0, 0, 255]);
        assert_eq!(s.dots[19 * 4..][..4], [0, 0, 0, 0]);
        // 300 / 16 is not whole: the dot across the edge is half clear, and still pure red.
        let s = p.shrink(15);
        assert_eq!(s.dots[7 * 4..][..4], [255, 0, 0, 128]);
    }

    #[test]
    fn refuses_other_pictures() {
        let odd = Picture { size: 300, dots: vec![0; 300 * 300 * 4] };
        assert!(read(&odd.png()).is_ok());
        assert!(read(&picture(64, |_, _| [0; 4]).png()).is_err());
        assert!(read(b"not a picture").is_err());
        let mut cut = odd.png();
        cut.truncate(cut.len() / 2);
        assert!(read(&cut).is_err());
    }

    /// Microsoft's linker takes the `.res` file and GNU's the object. Both have to lead to the same resources.
    /// Rust brings a linker that speaks both languages.
    #[test]
    fn linkers_take_both_kinds() {
        let sys = std::process::Command::new("rustc").args(["--print", "sysroot"]).output().unwrap().stdout;
        let host = std::process::Command::new("rustc").arg("-vV").output().unwrap().stdout;
        let host = String::from_utf8(host).unwrap().lines().find_map(|l| l.strip_prefix("host: ").map(String::from)).unwrap();
        let lld = Path::new(String::from_utf8(sys).unwrap().trim()).join("lib/rustlib").join(host).join("bin/rust-lld");
        let r = Resources::new(None, &About { title: "ทดสอบ", publisher: "Recur", version: "1.2.3", file: "a.exe", dialogs: true }).unwrap();
        let d = std::env::temp_dir().join(format!("recur-res-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let mut found = Vec::new();
        for (name, bytes) in [("a.res", r.res()), ("a.obj", r.object())] {
            std::fs::write(d.join(name), bytes).unwrap();
            let o = std::process::Command::new(&lld).args(["-flavor", "link", "/dll", "/noentry", "/machine:x64", "/manifest:no", "/out:a.dll", name]).current_dir(&d).output().unwrap();
            assert!(o.status.success(), "{name}: {}", String::from_utf8_lossy(&o.stderr));
            let dll = std::fs::read(d.join("a.dll")).unwrap();
            for i in &r.items {
                assert!(dll.windows(i.2.len()).any(|w| w == i.2), "{name}: kind {} number {}", i.0, i.1);
            }
            found.push(crate::pe::resources(&dll).unwrap());
        }
        std::fs::remove_dir_all(&d).unwrap();
        let mine: Vec<_> = r.items.iter().map(|i| (i.0 as u32, i.1 as u32, i.2.clone())).collect();
        assert!(found[0] == mine, "res");
        assert!(found[1] == mine, "object");
    }

    #[test]
    fn version_parts_are_aligned() {
        let v = version(&About { title: "สิ่งที่ต้องทำ", publisher: "", version: "1.2.3", file: "todo.exe", dialogs: false });
        assert_eq!(u16::from_le_bytes([v[0], v[1]]) as usize, v.len());
        assert_eq!(u16::from_le_bytes([v[2], v[3]]), 52);
        assert_eq!(v[40..44], 0xFEEF04BDu32.to_le_bytes());
        assert_eq!(v[48..52], 0x0001_0002u32.to_le_bytes());
    }
}
