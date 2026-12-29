//! `recur-tests boxes <app> [text to click or @x,y,wheel]...` prints every box, for `webkit/run.sh`.
//! `recur-tests picture <app> [text to click]...` writes the picture at double size
//! (or `SCALE`) to stdout (PPM). `SIZE=640x480` sets the size of the window, and `TIME` how many
//! milliseconds after its first picture the app is looked at.
fn main() {
    recur_runtime::outside::serve();
    let picture = std::env::args().nth(1).as_deref() == Some("picture");
    let a: Vec<String> = std::env::args().skip(2).collect();
    let app = match a[0].as_str() {
        "counter" => &recur_tests::counter::APP,
        "list" => &recur_tests::list::APP,
        "layout" => &recur_tests::layout::APP,
        "language" => &recur_tests::language::APP,
        "state" => &recur_tests::state::APP,
        "font" => &recur_tests::font::APP,
        "inline" => &recur_tests::inline::APP,
        "fields" => &recur_tests::fields::APP,
        "effects" => &recur_tests::effects::APP,
        "photos" => &recur_tests::photos::APP,
        "todo" => &recur_tests::todo::APP,
        "money" => &recur_tests::money::APP,
        "net" => &recur_tests::net::APP,
        "native" => &recur_tests::native::APP,
        "primes" => &recur_tests::primes::APP,
        "position" => &recur_tests::position::APP,
        "picking" => &recur_tests::picking::APP,
        "notepad" => &recur_tests::notepad::APP,
        "biglist" => &recur_tests::biglist::APP,
        "board" => &recur_tests::board::APP,
        "chooser" => &recur_tests::chooser::APP,
        "rows" => &recur_tests::rows::APP,
        "grid" => &recur_tests::grid::APP,
        "looks" => &recur_tests::looks::APP,
        "pictures" => &recur_tests::pictures::APP,
        "gradients" => &recur_tests::gradients::APP,
        "drawings" => &recur_tests::drawings::APP,
        "moves" => &recur_tests::moves::APP,
        "sizes" => &recur_tests::sizes::APP,
        "outside" => &recur_tests::outside::APP,
        "weather" => &recur_tests::weather::APP,
        "topbar" => &recur_tests::topbar::APP,
        "journal" => &recur_tests::journal::APP,
        "dusk" => &recur_tests::dusk::APP,
        "waiting" => &recur_tests::waiting::APP,
        n => panic!("no app {n}"),
    };
    let mut s = recur_tests::open(app);
    let mut size = (app.width, app.height);
    if let Some((w, h)) = std::env::var("SIZE").ok().as_deref().and_then(|v| v.split_once('x')) {
        size = (w.parse().unwrap(), h.parse().unwrap());
        s.resize(size);
    }
    for t in &a[1..] {
        // `@x,y,by` turns the wheel at a place in the window; anything else is clicked.
        match t.strip_prefix('@').map(|t| t.split(',').map(|n| n.parse::<f32>().unwrap()).collect::<Vec<_>>()) {
            Some(n) => {
                s.pointer_moved(n[0], n[1]);
                s.wheel(0.0, n[2]);
            }
            None => s.click(t),
        }
    }
    if let Ok(t) = std::env::var("TIME") {
        s.tick(1000.0);
        s.painted();
        s.tick(1000.0 + t.parse::<f64>().unwrap());
    }
    if picture {
        let scale: f32 = std::env::var("SCALE").map_or(2.0, |v| v.parse().unwrap());
        let (w, h) = ((size.0 * scale) as u32, (size.1 * scale) as u32);
        let mut px = vec![0u32; (w * h) as usize];
        s.draw_cpu(&mut px, (w, h), scale, &mut Default::default());
        let mut out = format!("P6 {w} {h} 255\n").into_bytes();
        px.iter().for_each(|p| out.extend([(p >> 16) as u8, (p >> 8) as u8, *p as u8]));
        std::io::Write::write_all(&mut std::io::stdout(), &out).unwrap();
        return;
    }
    for (tag, b, text) in s.boxes() {
        println!("{tag}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{text}", b[0], b[1], b[2], b[3]);
    }
}
