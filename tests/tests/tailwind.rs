//! What Tailwind 4 writes, and leaving out CSS that no element uses.
use recur_tests::{open, tailwind};

fn pixel(s: &mut recur_runtime::Session, x: f32, y: f32) -> u32 {
    let mut buf = vec![0u32; 400 * 640];
    s.draw_cpu(&mut buf, (400, 640), 1.0, &mut Default::default());
    buf[y as usize * 400 + x as usize] & 0x00ff_ffff
}

fn near(got: u32, want: u32, tol: i32) -> bool {
    let ch = |c: u32, sh: u32| ((c >> sh) & 0xff) as i32;
    (ch(got, 16) - ch(want, 16)).abs() <= tol
        && (ch(got, 8) - ch(want, 8)).abs() <= tol
        && (ch(got, 0) - ch(want, 0)).abs() <= tol
}

#[test]
fn tailwind_v4_cascade_colors_and_logical_layout() {
    let mut s = open(&tailwind::APP);

    // 1. @layer utilities beats @layer base even when base has higher specificity (div.layer-box vs .layer-box).
    let [x, y, w, h] = s.box_bounds("layer").unwrap();
    assert_eq!((w.round(), h.round()), (80.0, 40.0));
    assert_eq!(pixel(&mut s, x + 2.0, y + 2.0), 0x0000ff);

    // 2. Unlayered rule beats @layer utilities.
    let [x, y, _, _] = s.box_bounds("unlayered").unwrap();
    assert_eq!(pixel(&mut s, x + 2.0, y + 2.0), 0x00ff00);

    let [x, y, _, _] = s.box_bounds("inner").unwrap();
    assert_eq!(pixel(&mut s, x + 70.0, y + 2.0), 0x00ff00);

    // 3. oklch(--color-sky-500) ≈ #00a6f4, padding-inline: 16px, padding-block: 8px, hover:bg-emerald-500 ≈ #00bc7d.
    let [x, y, w, h] = s.box_bounds("sky").unwrap();
    assert!(w >= 80.0 && h >= 40.0, "{:?}", [x, y, w, h]);
    let sky = pixel(&mut s, x + w * 0.5, y + 4.0);
    assert!(near(sky, 0x00a6f4, 8), "expected sky oklch (~#00a6f4), got {sky:#08x}");

    // Hovering switches via nested &:hover { @media (hover: hover) { ... } } to emerald-500 (~#00bc7d).
    s.pointer_moved(x + w * 0.5, y + h * 0.5);
    let emerald = pixel(&mut s, x + w * 0.5, y + 4.0);
    assert!(near(emerald, 0x00bc7d, 8), "expected emerald oklch (~#00bc7d), got {emerald:#08x}");

    // 4. color-mix(in oklab, sky 50%, transparent) over white (#ffffff) ≈ #80d2fa.
    let [x, y, _, _] = s.box_bounds("mix").unwrap();
    let mixed = pixel(&mut s, x + 2.0, y + 2.0);
    assert!(near(mixed, 0x80d2fa, 12), "expected 50% sky over white (~#80d2fa), got {mixed:#08x}");

    // 5. @supports (color: color-mix(in lab, red, red)) emits .supports-ok with 50% red + blue = #800080.
    let [x, y, w, h] = s.box_bounds("sup").unwrap();
    assert_eq!((w.round(), h.round()), (60.0, 30.0));
    let sup = pixel(&mut s, x + 2.0, y + 2.0);
    assert!(near(sup, 0x800080, 2), "expected #800080, got {sup:#08x}");
}

/// `real.css` is what Tailwind itself makes. The colours are those of Chrome.
#[test]
fn what_tailwind_makes_looks_as_in_a_browser() {
    let mut s = open(&tailwind::APP);
    let (red, sky) = (0xfb2c36, 0x00a6f4);
    let mut at = |of: &str, x: f32, y: f32| { let b = s.box_bounds(of).unwrap(); pixel(&mut s, b[0] + x, b[1] + y) };

    // Children do not inherit a variable with `inherits: false`: the ring in a ring is black, and has no shadow of its own.
    assert_eq!(at("ring", 40.0, -0.5), 0x000000);
    assert!(near(at("ring", 120.0, -1.5), red, 2));
    assert_eq!(at("ring", 40.0, 23.0), 0xffffff);
    // A solid border in a dashed one.
    assert!((0..80).all(|x| near(at("solid", x as f32, 0.5), sky, 2)));
    assert!((0..150).any(|x| near(at("solid", x as f32, -1.5), 0xffffff, 16)));
    // `in oklab`, and a colour in the middle at its own place.
    assert!(near(at("mix of two", 80.0, 30.0), 0xac80c6, 8), "{:06x}", at("mix of two", 80.0, 30.0));
    assert!(near(at("mix of three", 48.0, 30.0), 0xffffff, 4));
    assert!(near(at("mix of three", 4.0, 32.0), 0xfe4c4b, 4));
    // `:where(.divide-y > :not(:last-child))`
    let (first, second) = (s.box_bounds("first").unwrap(), s.box_bounds("second").unwrap());
    assert_eq!(second[1] - first[1], first[3]);
    assert!(near(pixel(&mut s, first[0] + 100.0, second[1] - 0.5), red, 2));
    // A line height without a unit, `letter-spacing` in em, `fit-content`.
    let large = s.box_bounds("large").unwrap();
    assert_eq!(large[3], 28.0);
    assert!(large[2] > 40.0 && large[2] < 60.0, "{large:?}");
    // `:is(:where(.group):hover .group-hover\:bg-sky-500)`: the mouse is beside the text.
    assert_eq!(pixel(&mut s, large[0] + 2.0, large[1] + 2.0), 0xffffff);
    s.pointer_moved(large[0] + 150.0, large[1] + 10.0);
    s.tick(1000.0);
    assert!(near(pixel(&mut s, large[0] + 2.0, large[1] + 2.0), sky, 2));
    // Five shadows on one element, the ring 4px wide around 2px of white.
    let many = s.box_bounds("many").unwrap();
    let mut at = |x: f32| pixel(&mut s, many[0] + x, many[1] + 30.0);
    assert_eq!((at(0.5), at(-1.0)), (0x000000, 0xffffff));
    assert!(near(at(-4.0), sky, 2));
}

#[test]
fn unused_css_and_unused_recur_ui_rules_are_pruned() {
    let names: Vec<&str> = tailwind::APP.sheet.class_names.iter().map(|(n, _)| *n).collect();
    assert!(names.contains(&"bg-sky-500"), "{names:?}");
    assert!(names.contains(&"bg-sky-500/50"), "{names:?}");
    assert!(names.contains(&"hover:bg-emerald-500"), "{names:?}");
    assert!(names.contains(&"ui-dialog"), "Dialog is used so ui-dialog must stay: {names:?}");

    // Unused Tailwind classes and unused recur/ui Window classes are left out.
    assert!(!names.contains(&"unused-utility"), "{names:?}");
    assert!(!names.contains(&"unused-media-only"), "{names:?}");
    assert!(!names.contains(&"fallback-only"), "{names:?}");
    assert!(!names.contains(&"ui-window"), "Window is not used so ui-window must be pruned: {names:?}");
    assert!(!names.contains(&"ui-bar"), "Window is not used so ui-bar must be pruned: {names:?}");
}
