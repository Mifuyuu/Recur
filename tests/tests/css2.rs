//! `aspect-ratio`, `visibility`, `text-transform`, `text-overflow`, `white-space`, dashed/dotted borders, and `text-shadow`.
use recur_runtime::Session;
use recur_tests::{css2, open};

fn picture(s: &mut Session, w: u32, h: u32) -> Vec<u32> {
    let mut px = vec![0u32; (w * h) as usize];
    s.draw_cpu(&mut px, (w, h), 1.0, &mut Default::default());
    px
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.6
}

fn rgb(p: u32) -> [u8; 3] {
    [(p >> 16 & 255) as u8, (p >> 8 & 255) as u8, (p & 255) as u8]
}

fn crop(px: &[u32], r: [f32; 4]) -> Vec<u32> {
    let (x0, y0) = (r[0].floor() as usize, r[1].floor() as usize);
    let (w, h) = (r[2].ceil() as usize, r[3].ceil() as usize);
    let mut out = Vec::with_capacity(w * h);
    for y in y0..(y0 + h).min(700) {
        for x in x0..(x0 + w).min(600) {
            out.push(px[y * 600 + x]);
        }
    }
    out
}

#[test]
fn aspect_ratio_sizes_boxes() {
    let s = open(&css2::APP);
    let wide = s.box_bounds("ratio-wide").unwrap();
    assert!(near(wide[2], 160.0) && near(wide[3], 90.0), "16/9 box: {wide:?}");
    let num = s.box_bounds("ratio-num").unwrap();
    assert!(near(num[2], 80.0) && near(num[3], 40.0), "2:1 box: {num:?}");
}

#[test]
fn visibility_hides_painting_and_clicks_while_keeping_space_and_visible_children() {
    let mut s = open(&css2::APP);
    let after = s.box_bounds("after").unwrap();
    // Hidden sibling is 120px wide + 10px gap + 16px body padding = 146px.
    assert!(near(after[0], 146.0), "after box should keep hidden sibling space: {after:?}");

    let px = picture(&mut s, 600, 700);
    // Inside the hidden parent (near its top-left corner, away from the centered visible child),
    // background must stay white (#ffffff), NOT red (#ef4444).
    let hx = 16 + 4;
    let hy = after[1] as usize + 4;
    assert_eq!(rgb(px[hy * 600 + hx]), [255, 255, 255], "hidden parent painted at ({hx}, {hy})");

    // Clicking the hidden parent's own area must NOT fire its onClick.
    s.pointer_moved(hx as f32, hy as f32);
    s.pointer_down();
    s.pointer_up();
    assert!(s.text().contains("hits:none"), "hidden parent received click: {}", s.text());

    // The `visibility: visible` child inside the hidden parent IS painted and clickable.
    let child = s.box_bounds("vis-btn").unwrap();
    let cx = (child[0] + 3.0) as usize;
    let cy = (child[1] + 3.0) as usize;
    assert_eq!(rgb(px[cy * 600 + cx]), [0x25, 0x63, 0xeb], "visible child not painted blue");
    s.click("vis-btn");
    assert!(s.text().contains("hits:visible-child"), "visible child click failed: {}", s.text());
}

#[test]
fn text_transform_and_ellipsis_and_white_space() {
    let mut s = open(&css2::APP);
    let px = picture(&mut s, 600, 700);

    // Compare pixels of `text-transform: uppercase` ("hello world") against literal "HELLO WORLD".
    let up = s.bounds("hello world").unwrap();
    let lit = s.bounds("HELLO WORLD").unwrap();
    assert!(near(up[2], lit[2]), "uppercase width {:?} != literal {:?}", up, lit);
    assert_eq!(crop(&px, up), crop(&px, lit), "uppercase pixels should match literal uppercase");

    // `text-overflow: ellipsis` vs `text-overflow: clip` on the exact same overflowing string.
    let t = s.bounds("This is a very long sentence that overflows").unwrap();
    let rect = [16.0, t[1], 90.0, t[3]];
    let ell_px = crop(&px, rect);
    s.click("toggle-clip");
    let px2 = picture(&mut s, 600, 700);
    let clip_px = crop(&px2, rect);
    assert_ne!(ell_px, clip_px, "ellipsis should render differently from clip");

    // `white-space: pre` preserves newlines (taller than `white-space: normal`) and extra spaces (wider than `pre-line`).
    let pre = s.bounds("p      q\nr").unwrap();
    let pre_line = s.bounds("p q\ns").unwrap();
    let normal = s.bounds("p q t").unwrap();
    assert!(pre[3] > normal[3] * 1.5, "pre should be 2 lines tall: pre={pre:?} normal={normal:?}");
    assert!(pre_line[3] > normal[3] * 1.5, "pre-line should preserve newline: pre_line={pre_line:?} normal={normal:?}");
    assert!(pre[2] > pre_line[2] + 5.0, "pre should preserve spaces wider than pre-line: pre={pre:?} pre_line={pre_line:?}");

    // `white-space: pre-wrap` wraps inside 100px width, producing >= 3 lines.
    let pre_wrap = s.bounds("first\nword1 word2 word3 word4 word5").unwrap();
    assert!(pre_wrap[3] > normal[3] * 2.5, "pre-wrap should wrap onto 3+ lines: {pre_wrap:?}");
}

#[test]
fn dashed_dotted_borders_and_text_shadow_paint_correctly() {
    let mut s = open(&css2::APP);
    let px = picture(&mut s, 600, 700);

    // Dashed red border: top edge must contain both red and white pixels.
    let dashed = s.box_bounds("dashed").unwrap();
    let y = dashed[1] as usize + 1;
    let (x0, x1) = (dashed[0] as usize + 4, (dashed[0] + dashed[2]) as usize - 4);
    let red = (x0..x1).filter(|&x| rgb(px[y * 600 + x])[0] > 200 && rgb(px[y * 600 + x])[1] < 80).count();
    let white = (x0..x1).filter(|&x| rgb(px[y * 600 + x]) == [255, 255, 255]).count();
    assert!(red > 10 && white > 10, "dashed border missing dashes/gaps: red={red}, white={white}");

    // Dotted blue border: top edge must contain both blue and white pixels.
    let dotted = s.box_bounds("dotted").unwrap();
    let y = dotted[1] as usize + 1;
    let (x0, x1) = (dotted[0] as usize + 4, (dotted[0] + dotted[2]) as usize - 4);
    let blue = (x0..x1).filter(|&x| rgb(px[y * 600 + x])[2] > 200 && rgb(px[y * 600 + x])[0] < 80).count();
    let white = (x0..x1).filter(|&x| rgb(px[y * 600 + x]) == [255, 255, 255]).count();
    assert!(blue > 10 && white > 10, "dotted border missing dots/gaps: blue={blue}, white={white}");

    // Dashed green outline: 3px above top of box (offset 2px + width 3px).
    let out = s.box_bounds("outline").unwrap();
    let y = (out[1] - 3.0) as usize;
    let (x0, x1) = (out[0] as usize + 4, (out[0] + out[2]) as usize - 4);
    let green = (x0..x1).filter(|&x| rgb(px[y * 600 + x])[1] > 120 && rgb(px[y * 600 + x])[0] < 80).count();
    let white = (x0..x1).filter(|&x| rgb(px[y * 600 + x]) == [255, 255, 255]).count();
    assert!(green > 10 && white > 10, "dashed outline missing dashes/gaps: green={green}, white={white}");

    // `text-shadow: 8px 6px 0px #ff0000` paints red shadow pixels, unlike `text-shadow: none`.
    let s1 = s.bounds("SHADOW1").unwrap();
    let s2 = s.bounds("SHADOW2").unwrap();
    let count_red = |r: [f32; 4]| {
        let (x0, y0) = (r[0].floor() as usize, r[1].floor() as usize);
        let (x1, y1) = ((r[0] + r[2] + 16.0).ceil() as usize, (r[1] + r[3] + 12.0).ceil() as usize);
        let mut n = 0;
        for y in y0..y1.min(700) {
            for x in x0..x1.min(600) {
                let c = rgb(px[y * 600 + x]);
                if c[0] > 200 && c[1] < 80 && c[2] < 80 {
                    n += 1;
                }
            }
        }
        n
    };
    assert!(count_red(s1) > 40, "expected red text-shadow pixels, got {}", count_red(s1));
    assert_eq!(count_red(s2), 0, "unshadowed text should have no red pixels");
}
