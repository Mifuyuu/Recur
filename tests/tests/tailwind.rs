//! Tailwind CSS v4 features (@layer, @property, oklch, color-mix, logical properties, @supports, hover media) and unused CSS tree-shaking.
use recur_tests::{open, tailwind};

fn pixel(s: &mut recur_runtime::Session, x: f32, y: f32) -> u32 {
    let mut buf = vec![0u32; 400 * 300];
    s.draw_cpu(&mut buf, (400, 300), 1.0, &mut Default::default());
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
    // Unused @media (max-width: 123px) was also pruned (only recur/ui's own active media queries remain).
    assert!(
        !tailwind::APP.sheet.media.iter().any(|any| any.iter().any(|all| all.iter().any(|c| matches!(c, recur_runtime::style::Cond::Width(_, hi) if (*hi - 123.0).abs() < 1.0)))),
        "unused @media (max-width: 123px) must be pruned: {:?}",
        tailwind::APP.sheet.media
    );
}
