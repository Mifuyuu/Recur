//! How a camera was held.

/// Orientation (tag 0x112, 1 to 8) from an EXIF block.
pub fn turn(e: &[u8]) -> Option<u8> {
    let e = e.strip_prefix(b"Exif\0\0").unwrap_or(e);
    let big = match e.get(..2)? { b"MM" => true, b"II" => false, _ => return None };
    let n16 = |i: usize| e.get(i..i + 2).map(|b| if big { u16::from_be_bytes([b[0], b[1]]) } else { u16::from_le_bytes([b[0], b[1]]) });
    let n32 = |i: usize| Some(if big { (n16(i)? as usize) << 16 | n16(i + 2)? as usize } else { (n16(i + 2)? as usize) << 16 | n16(i)? as usize });
    let dir = n32(4)?;
    (0..n16(dir)? as usize).map(|k| dir + 2 + k * 12).find(|&i| n16(i) == Some(0x112)).and_then(|i| n16(i + 8)).filter(|t| (1..=8).contains(t)).map(|t| t as u8)
}
