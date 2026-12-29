//! Versions like `1.4` or `1.4.0.2`: one to four numbers, because that is what Windows can hold.
use std::cmp::Ordering;

pub fn parse(s: &str) -> Option<[u16; 4]> {
    let mut v = [0; 4];
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() > 4 {
        return None;
    }
    for (i, p) in parts.iter().enumerate() {
        // `parse` alone would take "+1", and "01" would look like another version than "1".
        if !p.chars().all(|c| c.is_ascii_digit()) || (p.len() > 1 && p.starts_with('0')) {
            return None;
        }
        v[i] = p.parse().ok()?;
    }
    Some(v)
}

/// How `new` stands to `old`. A version nobody can read counts as older, so that setup can repair it.
pub fn compare(new: &str, old: &str) -> Ordering {
    parse(new).cmp(&parse(old))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions() {
        assert_eq!(parse("1.2.3"), Some([1, 2, 3, 0]));
        assert_eq!(parse("10"), Some([10, 0, 0, 0]));
        assert_eq!(parse("65535.0.0.65535"), Some([65535, 0, 0, 65535]));
        for bad in ["", "1.", ".1", "1.2.3.4.5", "65536", "-1", "+1", "1.02", "v1", "1.0-beta", "1 ", "๑"] {
            assert_eq!(parse(bad), None, "{bad:?}");
        }
        assert_eq!(compare("1.10", "1.9"), Ordering::Greater);
        assert_eq!(compare("1.0", "1.0.0"), Ordering::Equal);
        assert_eq!(compare("0.9", "1.0"), Ordering::Less);
        assert_eq!(compare("0.1", "what"), Ordering::Greater);
    }
}
