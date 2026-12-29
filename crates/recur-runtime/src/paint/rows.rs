//! What happens to long stretches of pixels in a row. Apps are built for size, which leaves loops as
//! they are written, so the ones that most of a frame goes into are written for speed here. Every
//! x86-64 processor has the instructions used; others take the plain way, with the same result.
use crate::style::Color;

/// `a` is coverage times alpha, 0..=255.
#[inline(always)]
pub fn blend(dst: &mut u32, c: Color, a: u32) {
    if a >= 255 {
        *dst = c & 0x00ff_ffff;
        return;
    }
    let inv = 255 - a;
    // Two channels at once; +0x80 and the shift make this the exact division by 255.
    let rb = (c & 0x00ff_00ff) * a + (*dst & 0x00ff_00ff) * inv + 0x0080_0080;
    let g = ((c >> 8) & 0xff) * a + ((*dst >> 8) & 0xff) * inv + 0x80;
    let rb = ((rb + ((rb >> 8) & 0x00ff_00ff)) >> 8) & 0x00ff_00ff;
    let g = ((g + (g >> 8)) >> 8) & 0xff;
    *dst = rb | g << 8;
}

/// One colour, nothing of what was there stays.
pub fn fill(row: &mut [u32], c: Color) {
    let c = c & 0x00ff_ffff;
    #[cfg(target_arch = "x86_64")]
    {
        use std::arch::x86_64::*;
        let mut four = row.chunks_exact_mut(4);
        // SAFETY: SSE2 is part of x86-64, and every chunk has room for the 16 bytes written to it.
        unsafe {
            let v = _mm_set1_epi32(c as i32);
            for p in &mut four {
                _mm_storeu_si128(p.as_mut_ptr().cast(), v);
            }
        }
        four.into_remainder().iter_mut().for_each(|p| *p = c);
    }
    #[cfg(not(target_arch = "x86_64"))]
    row.fill(c);
}

/// One colour over all of it, `a` of 255 of it. The same as `blend` for every pixel.
pub fn mix(row: &mut [u32], c: Color, a: u32) {
    if a >= 255 {
        return fill(row, c);
    }
    #[cfg(target_arch = "x86_64")]
    {
        use std::arch::x86_64::*;
        let mut four = row.chunks_exact_mut(4);
        // SAFETY: SSE2 is part of x86-64, and every chunk has the 16 bytes that are read and written.
        unsafe {
            let zero = _mm_setzero_si128();
            let inv = _mm_set1_epi16((255 - a) as i16);
            let half = _mm_set1_epi16(0x80);
            let add = _mm_add_epi16(_mm_mullo_epi16(_mm_unpacklo_epi8(_mm_set1_epi32((c & 0x00ff_ffff) as i32), zero), _mm_set1_epi16(a as i16)), half);
            let keep = _mm_set1_epi32(0x00ff_ffff);
            let one = |v: __m128i| {
                let s = _mm_add_epi16(_mm_mullo_epi16(v, inv), add);
                _mm_srli_epi16(_mm_add_epi16(s, _mm_srli_epi16(s, 8)), 8)
            };
            for p in &mut four {
                let p = p.as_mut_ptr().cast();
                let d = _mm_loadu_si128(p);
                let v = _mm_packus_epi16(one(_mm_unpacklo_epi8(d, zero)), one(_mm_unpackhi_epi8(d, zero)));
                _mm_storeu_si128(p, _mm_and_si128(v, keep));
            }
        }
        four.into_remainder().iter_mut().for_each(|p| blend(p, c, a));
    }
    #[cfg(not(target_arch = "x86_64"))]
    row.iter_mut().for_each(|p| blend(p, c, a));
}

/// Gives part of what was there before back: `back` of 256. Pixels that are still the same stay so.
pub fn give_back(row: &mut [u32], was: &[u32], back: u32) {
    let one = |d: &mut u32, s: u32| {
        if *d != s {
            let rb = ((*d & 0xff_00ff) * (256 - back) + (s & 0xff_00ff) * back + 0x80_0080) >> 8 & 0xff_00ff;
            let g = ((*d & 0xff00) * (256 - back) + (s & 0xff00) * back + 0x8000) >> 8 & 0xff00;
            *d = rb | g;
        }
    };
    #[cfg(target_arch = "x86_64")]
    {
        use std::arch::x86_64::*;
        let mut four = row.chunks_exact_mut(4);
        let mut old = was.chunks_exact(4);
        // SAFETY: SSE2 is part of x86-64, and every chunk has the 16 bytes that are read and written.
        unsafe {
            let zero = _mm_setzero_si128();
            let (b, f, half) = (_mm_set1_epi16(back as i16), _mm_set1_epi16((256 - back) as i16), _mm_set1_epi16(0x80));
            let keep = _mm_set1_epi32(0x00ff_ffff);
            let one = |d: __m128i, s: __m128i| _mm_srli_epi16(_mm_add_epi16(_mm_add_epi16(_mm_mullo_epi16(d, f), _mm_mullo_epi16(s, b)), half), 8);
            for (p, s) in (&mut four).zip(&mut old) {
                let p = p.as_mut_ptr().cast();
                let (d, s) = (_mm_loadu_si128(p), _mm_loadu_si128(s.as_ptr().cast()));
                let same = _mm_cmpeq_epi32(d, s);
                if _mm_movemask_epi8(same) == 0xffff {
                    continue;
                }
                let v = _mm_packus_epi16(one(_mm_unpacklo_epi8(d, zero), _mm_unpacklo_epi8(s, zero)), one(_mm_unpackhi_epi8(d, zero), _mm_unpackhi_epi8(s, zero)));
                _mm_storeu_si128(p, _mm_or_si128(_mm_and_si128(same, d), _mm_andnot_si128(same, _mm_and_si128(v, keep))));
            }
        }
        four.into_remainder().iter_mut().zip(old.remainder()).for_each(|(d, s)| one(d, *s));
    }
    #[cfg(not(target_arch = "x86_64"))]
    row.iter_mut().zip(was).for_each(|(d, s)| one(d, *s));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers that look like chance, the same every time.
    fn some(n: usize, mut s: u32) -> Vec<u32> {
        (0..n).map(|_| {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            s & 0xff_ffff
        }).collect()
    }

    #[test]
    fn the_fast_ways_give_what_the_plain_ones_do() {
        for a in 0..=255 {
            // Lengths that leave every kind of rest.
            let row = some(259 + a as usize % 4, 7 + a);
            let c = some(1, 99 + a * 31)[0];
            let (mut x, mut y) = (row.clone(), row.clone());
            mix(&mut x, c | 0xff00_0000, a);
            y.iter_mut().for_each(|p| blend(p, c, a));
            assert_eq!(x, y, "{a}");
        }
        for back in 0..=256 {
            let row = some(262, 3 + back);
            let mut was = some(262, 1000 + back);
            // Some that are the same, in stretches and alone.
            (0..262).filter(|i| i % 11 < 5 || i % 7 == 0).for_each(|i| was[i] = row[i]);
            let mut x = row.clone();
            give_back(&mut x, &was, back);
            for i in 0..row.len() {
                let ch = |s: u32| ((row[i] >> s & 255) * (256 - back) + (was[i] >> s & 255) * back + 128 >> 8) << s;
                assert_eq!(x[i], if row[i] == was[i] { row[i] } else { ch(16) | ch(8) | ch(0) }, "{back} {i}");
            }
        }
    }
}
