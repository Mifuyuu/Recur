use recur_runtime::Session;
use recur_tests::*;

fn pixel(s: &mut Session, x: u32, y: u32) -> u32 {
    let mut pixels = vec![0u32; 400 * 400];
    s.draw_cpu(&mut pixels, (400, 400), 1.0, &mut Default::default());
    pixels[(y * 400 + x) as usize] & 0x00ff_ffff
}

#[test]
fn scoped_vars_conic_gradient_logical_props_and_order() {
    let mut s = open(&css_scoped::APP);

    // 1. Scoped CSS variable inherited through `.chain` (`--derived: var(--tone)`):
    // Initially `:root` `--tone` is red (#ff0000).
    let swatch = s.box_bounds("s").unwrap();
    let p_light = pixel(&mut s, swatch[0] as u32 + 25, swatch[1] as u32 + 25);
    assert_eq!(p_light, 0x00ff0000, "expected red swatch before .dark, got {p_light:#010x}");

    // Toggle `.dark` on parent -> child swatch updates to blue (#0000ff).
    s.click("toggle-dark");
    let p_dark = pixel(&mut s, swatch[0] as u32 + 25, swatch[1] as u32 + 25);
    assert_eq!(p_dark, 0x000000ff, "expected blue swatch under .dark, got {p_dark:#010x}");

    // 2. Logical properties + self-declared scoped variable (`--pad: 12px` after `padding-inline: var(--pad)`):
    // Box starts at x=10 (`margin-inline-start: 10px`), width=100 (`inline-size`), height=30 (`block-size`).
    // Child text starts at x=10+12=22 (`padding-inline: 12px`).
    let self_box = s.box_bounds("in").unwrap();
    assert!((self_box[0] - 10.0).abs() < 1.0 && (self_box[2] - 100.0).abs() < 1.0 && (self_box[3] - 30.0).abs() < 1.0, "unexpected self-var box: {self_box:?}");
    let inner = s.bounds("in").unwrap();
    assert!((inner[0] - 22.0).abs() < 1.0, "expected x=22 from margin-inline-start(10)+padding-inline(12), got {inner:?}");

    // 3. Conic gradient quadrants (100x100 wheel):
    // 0-90deg = top-right (red), 90-180deg = bottom-right (green),
    // 180-270deg = bottom-left (blue), 270-360deg = top-left (yellow).
    let w = s.box_bounds("w").unwrap();
    let (wx, wy) = (w[0] as u32, w[1] as u32);
    assert_eq!(pixel(&mut s, wx + 75, wy + 25), 0x00ff0000, "top-right should be red");
    assert_eq!(pixel(&mut s, wx + 75, wy + 75), 0x0000ff00, "bottom-right should be green");
    assert_eq!(pixel(&mut s, wx + 25, wy + 75), 0x000000ff, "bottom-left should be blue");
    assert_eq!(pixel(&mut s, wx + 25, wy + 25), 0x00ffff00, "top-left should be yellow");

    // 4. CSS `order`: A has order 2, B has order -1, C has default order 0 -> layout order B, C, A.
    let (a, b, c) = (s.box_bounds("A").unwrap(), s.box_bounds("B").unwrap(), s.box_bounds("C").unwrap());
    assert!(b[0] < c[0] && c[0] < a[0], "expected B < C < A, got A={a:?}, B={b:?}, C={c:?}");

    // Toggle B's order to 5 -> layout order C (0), A (2), B (5).
    s.click("toggle-order");
    let (a2, b2, c2) = (s.box_bounds("A").unwrap(), s.box_bounds("B").unwrap(), s.box_bounds("C").unwrap());
    assert!(c2[0] < a2[0] && a2[0] < b2[0], "expected C < A < B, got A={a2:?}, B={b2:?}, C={c2:?}");
}

#[test]
fn variables_made_of_others() {
    let mut s = open(&css_scoped::APP);
    s.click("toggle-dark");
    let mut colour = |of: &str| { let b = s.box_bounds(of).unwrap(); pixel(&mut s, b[0] as u32 + 45, b[1] as u32 + 15) };
    // Of one that a later rule sets on the same element.
    assert_eq!(colour("D"), 0x0000ff00);
    // In `:root`, where `.dark` changes nothing.
    assert_eq!(colour("R"), 0x00ff0000);
}
