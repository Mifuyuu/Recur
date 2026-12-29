//! Finds word boundaries in Thai, which has no spaces between words.
//!
//! Tries every split into dictionary words and keeps the one with the fewest leftovers and the
//! fewest words. The word list comes from ICU and stays on disk until pages of it are needed.

const DATA: &[u8] = include_bytes!("../assets/thai_words.bin");

fn u32_at(i: usize) -> usize {
    u32::from_le_bytes(DATA[i * 4..i * 4 + 4].try_into().unwrap()) as usize
}
fn count() -> usize {
    u32_at(0)
}
fn word(i: usize) -> &'static [u8] {
    let base = 4 * (count() + 2);
    &DATA[base + u32_at(1 + i)..base + u32_at(2 + i)]
}

pub fn is_thai(c: char) -> bool {
    ('\u{0e01}'..='\u{0e3a}').contains(&c) || ('\u{0e40}'..='\u{0e4e}').contains(&c)
}

/// First index in `range` whose word, cut after `depth` letters, is not below `c` there.
fn lower(mut lo: usize, mut hi: usize, depth: usize, c: u16) -> usize {
    while lo < hi {
        let mid = (lo + hi) / 2;
        if word(mid).get(depth).map_or(0, |&b| b as u16) < c { lo = mid + 1 } else { hi = mid }
    }
    lo
}

/// Calls `found` with the length of every dictionary word at the start of `t`.
fn words_at(t: &[u8], mut found: impl FnMut(usize)) {
    let (mut lo, mut hi) = (0, count());
    for (depth, &c) in t.iter().enumerate() {
        lo = lower(lo, hi, depth, c as u16);
        hi = lower(lo, hi, depth, c as u16 + 1);
        if lo >= hi {
            return;
        }
        // Words are sorted, so an exact match comes first.
        if word(lo).len() == depth + 1 {
            found(depth + 1);
        }
    }
}

/// Whether a line may start at letter `i`: never before a vowel sign or tone mark, nor after a
/// vowel that is written in front of its consonant.
fn may_split(t: &[u8], i: usize) -> bool {
    i == 0 || i == t.len() || (!matches!(t[i], 0x30..=0x3a | 0x45..=0x4e) && !matches!(t[i - 1], 0x40..=0x44))
}

/// Byte offsets inside `run` (all Thai letters) where one word ends and the next begins.
pub fn breaks(run: &str, mut each: impl FnMut(usize)) {
    // Every Thai letter is three bytes long.
    let t: Vec<u8> = run.chars().map(|c| (c as u32 - 0xe00) as u8).collect();
    let n = t.len();
    #[derive(Clone, Copy)]
    struct Best {
        cost: u32,
        from: u32,
        known: bool,
    }
    let mut best = vec![Best { cost: u32::MAX, from: 0, known: true }; n + 1];
    best[0].cost = 0;
    for i in 0..n {
        let here = best[i];
        if here.cost == u32::MAX {
            continue;
        }
        words_at(&t[i..], |len| {
            let j = i + len;
            let cost = here.cost + if len <= 2 { 3 } else { 2 };
            if may_split(&t, j) && cost <= best[j].cost {
                best[j] = Best { cost, from: i as u32, known: true };
            }
        });
        // Otherwise skip one letter group as unknown.
        let j = (i + 1..=n).find(|&j| may_split(&t, j)).unwrap();
        let cost = here.cost + 3 * (j - i) as u32 + 1;
        if cost < best[j].cost {
            best[j] = Best { cost, from: i as u32, known: false };
        }
    }
    let mut cuts = Vec::new();
    let mut i = n;
    while i > 0 {
        let b = best[i];
        let from = b.from as usize;
        // Unknown groups next to each other are one unknown word.
        if from > 0 && (b.known || best[from].known) {
            cuts.push(from * 3);
        }
        i = from;
    }
    cuts.into_iter().rev().for_each(|c| each(c));
}

#[cfg(test)]
mod tests {
    fn split(s: &str) -> String {
        let mut at = vec![0];
        super::breaks(s, |b| at.push(b));
        at.push(s.len());
        at.windows(2).map(|w| &s[w[0]..w[1]]).collect::<Vec<_>>().join("|")
    }

    #[test]
    #[ignore]
    fn show() {
        for s in std::env::var("THAI").unwrap().split(' ') {
            println!("{}", split(s));
        }
    }

    #[test]
    fn common_sentences() {
        for want in [
            "ภาษา|ไทย|ไม่มี|ช่อง|ว่าง|ระหว่าง|คำ",
            "วัน|นี้|อากาศ|ดี|มาก|เลย|อยาก|ไป|เที่ยว|ทะเล|กับ|เพื่อน",
            "โปรแกรม|นี้|กิน|แรม|น้อย|กว่า|เบราว์เซอร์|มาก",
            "กด|ปุ่ม|เพื่อ|เพิ่ม|จำนวน",
        ] {
            assert_eq!(split(&want.replace('|', "")), want);
        }
    }

    #[test]
    fn never_splits_before_a_mark() {
        for s in ["กี่กี้กํ่", "ิิิ", "เเเ", "ก็", "น้ำ"] {
            let mut last = 0;
            super::breaks(s, |b| {
                assert!(b > last && b < s.len());
                last = b;
            });
        }
        assert_eq!(split("น้ำ"), "น้ำ");
        // An invented name stays in one piece.
        assert_eq!(split("ฟฬซฌ"), "ฟฬซฌ");
    }
}
