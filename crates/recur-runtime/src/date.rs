//! `Date`. Counting goes as in JavaScript, and the zone is that of the computer.
use crate::value::Str;
use recur_native::zone::offset;
use std::cell::Cell;
use std::rc::Rc;

const DAY: f64 = 86_400_000.0;
/// What each part is counted in, from hours down.
const UNITS: [f64; 4] = [3_600_000.0, 60_000.0, 1000.0, 1.0];

/// Milliseconds since 1970, or NaN. Every copy is the same one, so a change shows in all of them.
#[derive(Clone)]
pub struct JsDate(Rc<Cell<f64>>);
impl JsDate {
    pub fn dep(&self) -> crate::Dep {
        crate::Dep::held(self.0.clone())
    }
}

/// Year, month from 0, day, hour, minute, second and millisecond as one number. Any of them may be past its end.
fn join(p: &[f64; 7]) -> f64 {
    if p.iter().any(|x| !x.is_finite()) {
        return f64::NAN;
    }
    let p = p.map(f64::trunc);
    let m = p[1].rem_euclid(12.0);
    // Years that begin in March have the odd day at their end.
    let y = p[0] + (p[1] / 12.0).floor() - if m < 2.0 { 1.0 } else { 0.0 };
    let before = 365.0 * y + (y / 4.0).floor() - (y / 100.0).floor() + (y / 400.0).floor() + ((153.0 * ((m + 10.0) % 12.0) + 2.0) / 5.0).floor() - 719_468.0;
    (before + p[2] - 1.0) * DAY + p[3..].iter().zip(UNITS).map(|(n, u)| n * u).sum::<f64>()
}

/// The other way round, with the day of the week last.
fn split(t: f64) -> [f64; 8] {
    let day = (t / DAY).floor();
    let rest = (t - day * DAY) as i64;
    let z = day as i64 + 719_468;
    let (era, d) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let y = (d - d / 1460 + d / 36_524 - d / 146_096) / 365;
    let d = d - (365 * y + y / 4 - y / 100);
    let m = (5 * d + 2) / 153;
    let month = (m + 2) % 12;
    let year = y + era * 400 + i64::from(month < 2);
    [year, month, d - (153 * m + 2) / 5 + 1, rest / 3_600_000, rest / 60_000 % 60, rest / 1000 % 60, rest % 1000, (day as i64 + 4).rem_euclid(7)].map(|n| n as f64)
}

fn clip(t: f64) -> f64 {
    if t.abs() <= 8.64e15 { t.trunc() + 0.0 } else { f64::NAN }
}

/// The moment when clocks show `t`. An hour that is there twice is the first one, and one that is
/// left out counts on from before it.
fn moment(t: f64, offset: impl Fn(f64) -> f64) -> f64 {
    if !(t.abs() <= 8.64e15 + DAY) {
        return f64::NAN;
    }
    let (before, after) = (offset(t - DAY), offset(t + DAY));
    clip(if before != after && offset(t - before) != before && offset(t - after) == after { t - after } else { t - before })
}

/// The forms that every browser reads the same: `2026-12-31`, with or without a time and a zone.
fn read(s: &str) -> Option<f64> {
    fn digits(s: &mut &[u8], n: usize) -> Option<f64> {
        let (a, rest) = s.split_at_checked(n)?;
        *s = rest;
        a.iter().try_fold(0.0, |sum, b| b.is_ascii_digit().then(|| sum * 10.0 + f64::from(b - b'0')))
    }
    fn eat(s: &mut &[u8], c: u8) -> bool {
        let there = s.first() == Some(&c);
        if there {
            *s = &s[1..];
        }
        there
    }
    let s = &mut s.as_bytes();
    let year = if eat(s, b'+') { digits(s, 6)? } else if eat(s, b'-') { -digits(s, 6).filter(|y| *y != 0.0)? } else { digits(s, 4)? };
    let mut p = [year, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0];
    if eat(s, b'-') {
        p[1] = digits(s, 2)?;
        if eat(s, b'-') {
            p[2] = digits(s, 2)?;
        }
    }
    // A day alone is in UTC, and one with a time is where the computer is.
    let mut zone = Some(0.0);
    if eat(s, b'T') || eat(s, b' ') {
        p[3] = digits(s, 2)?;
        p[4] = eat(s, b':').then(|| digits(s, 2))??;
        if eat(s, b':') {
            p[5] = digits(s, 2)?;
            if eat(s, b'.') {
                let n = s.iter().take_while(|b| b.is_ascii_digit()).count();
                p[6] = digits(&mut &s[..n.min(3)], n.min(3)).filter(|_| n > 0)? * [100.0, 10.0, 1.0][n.min(3) - 1];
                *s = &s[n..];
            }
        }
        zone = if s.is_empty() {
            None
        } else if eat(s, b'Z') {
            Some(0.0)
        } else {
            let sign = if eat(s, b'+') { 1.0 } else if eat(s, b'-') { -1.0 } else { return None };
            let hours = digits(s, 2).filter(|h| *h < 24.0)?;
            eat(s, b':');
            Some(sign * (hours * 60.0 + digits(s, 2).filter(|m| *m < 60.0)?))
        };
    }
    let midnight = p[3] == 24.0 && p[4..] == [0.0; 3];
    if !s.is_empty() || !(1.0..=12.0).contains(&p[1]) || !(1.0..=31.0).contains(&p[2]) || (p[3] > 23.0 && !midnight) || p[4] > 59.0 || p[5] > 59.0 {
        return None;
    }
    p[1] -= 1.0;
    let t = join(&p);
    Some(zone.map_or_else(|| moment(t, offset), |z| clip(t - z * 60_000.0)))
}

// ---- what the code of an app calls ----

/// `new Date(ms)`
pub fn date_at(ms: f64) -> JsDate {
    JsDate(Rc::new(Cell::new(clip(ms))))
}
/// `new Date("2026-12-31")`
pub fn date_from(s: &str) -> JsDate {
    date_at(read(s).unwrap_or(f64::NAN))
}
/// `new Date(date)`
pub fn date_copy(d: &JsDate) -> JsDate {
    date_at(d.0.get())
}
/// `new Date(2026, 11, 31)`, with two to seven values.
pub fn date_of(given: Vec<f64>) -> JsDate {
    let mut p = [0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0];
    p[..given.len()].copy_from_slice(&given);
    if (0.0..=99.0).contains(&p[0].trunc()) {
        p[0] = 1900.0 + p[0].trunc();
    }
    date_at(moment(join(&p), offset))
}
pub fn date_time(d: &JsDate) -> f64 {
    d.0.get()
}
/// Number `n` of what `split` gives, and minutes behind UTC as number 8.
pub fn date_part(d: &JsDate, n: f64) -> f64 {
    let t = d.0.get();
    if t.is_nan() {
        return t;
    }
    let ahead = offset(t);
    // Without the sum it would be -0 in UTC.
    if n == 8.0 { 0.0 - ahead / 60_000.0 } else { split(t + ahead)[n as usize] }
}
pub fn date_part_utc(d: &JsDate, n: f64) -> f64 {
    let t = d.0.get();
    if t.is_nan() { t } else { split(t)[n as usize] }
}
/// `setHours(8, 30)` and the like: the parts from number `n` on.
pub fn date_set(d: &JsDate, n: f64, given: Vec<f64>) -> f64 {
    let t = d.0.get();
    // Only a year makes a date out of one that is not.
    let t = if t.is_nan() && n == 0.0 { 0.0 } else { t + offset(t) };
    if t.is_nan() {
        return t;
    }
    let mut p = [0.0; 7];
    p.copy_from_slice(&split(t)[..7]);
    p[n as usize..][..given.len()].copy_from_slice(&given);
    date_put(d, moment(join(&p), offset))
}
/// `setTime(ms)`
pub fn date_put(d: &JsDate, ms: f64) -> f64 {
    d.0.set(clip(ms));
    d.0.get()
}
/// `toISOString()`. JavaScript throws for a date that is none. Here that would end the app.
pub fn date_text(d: &JsDate) -> Str {
    let t = d.0.get();
    if t.is_nan() {
        return Str::Static("Invalid Date");
    }
    let [y, m, d, h, min, s, ms, _] = split(t);
    let year = if (0.0..=9999.0).contains(&y) { format!("{y:04}") } else { format!("{y:+07}") };
    format!("{year}-{:02}-{d:02}T{h:02}:{min:02}:{s:02}.{ms:03}Z", m + 1.0).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clocks_that_change_twice_a_year() {
        // New York in 2026: forward on 8 March at 07:00 UTC, back on 1 November at 06:00 UTC.
        let (forward, back) = (read("2026-03-08T07:00Z").unwrap(), read("2026-11-01T06:00Z").unwrap());
        let york = |t: f64| if t >= forward && t < back { -4.0 } else { -5.0 } * 3_600_000.0;
        // What Node.js says with TZ=America/New_York.
        for (local, utc) in [
            ("2026-03-08T01:59", "2026-03-08T06:59"), ("2026-03-08T02:30", "2026-03-08T07:30"), ("2026-03-08T03:00", "2026-03-08T07:00"),
            ("2026-11-01T00:59", "2026-11-01T04:59"), ("2026-11-01T01:30", "2026-11-01T05:30"), ("2026-11-01T02:00", "2026-11-01T07:00"),
            ("2026-07-01T12:00", "2026-07-01T16:00"), ("2026-12-31T12:00", "2026-12-31T17:00"),
        ] {
            let at = |s: &str| read(&format!("{s}Z")).unwrap();
            assert_eq!(moment(at(local), york), at(utc), "{local}");
        }
    }

    #[test]
    fn every_day_comes_back_as_it_went() {
        for day in (-1_000_000..1_000_000).step_by(37) {
            let t = f64::from(day) * DAY + 12_345_678.0;
            let p = split(t);
            assert_eq!(join(p[..7].try_into().unwrap()), t, "{p:?}");
        }
    }
}
