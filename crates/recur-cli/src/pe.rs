//! Looks into a finished Windows program, without running it.

struct Pe<'a> {
    b: &'a [u8],
    /// Start of the optional header, and how many sections follow it, from where.
    optional: usize,
    sections: usize,
    count: usize,
}

impl<'a> Pe<'a> {
    fn open(b: &'a [u8]) -> Option<Pe<'a>> {
        let pe = Pe { b, optional: 0, sections: 0, count: 0 };
        let at = pe.u32(0x3c)? as usize;
        if b.get(at..at + 4)? != b"PE\0\0" || pe.u16(at + 24)? != 0x20b {
            return None;
        }
        Some(Pe { b, optional: at + 24, sections: at + 24 + pe.u16(at + 20)? as usize, count: pe.u16(at + 6)? as usize })
    }
    fn u16(&self, at: usize) -> Option<u16> {
        Some(u16::from_le_bytes(self.b.get(at..at + 2)?.try_into().ok()?))
    }
    fn u32(&self, at: usize) -> Option<u32> {
        Some(u32::from_le_bytes(self.b.get(at..at + 4)?.try_into().ok()?))
    }
    /// Place and size of one of the tables that the header lists.
    fn directory(&self, n: usize) -> Option<(u32, u32)> {
        Some((self.u32(self.optional + 112 + n * 8)?, self.u32(self.optional + 116 + n * 8)?))
    }
    /// From a place in memory to a place in the file.
    fn file(&self, rva: u32) -> Option<usize> {
        (0..self.count).find_map(|i| {
            let s = self.sections + i * 40;
            let (size, start, raw) = (self.u32(s + 8)?.max(self.u32(s + 16)?), self.u32(s + 12)?, self.u32(s + 20)?);
            (start..start.checked_add(size)?).contains(&rva).then(|| (rva - start + raw) as usize)
        })
    }
    fn text(&self, at: usize) -> Option<String> {
        let s = self.b.get(at..)?;
        Some(String::from_utf8_lossy(&s[..s.iter().position(|c| *c == 0)?]).to_string())
    }
}

/// Names of the libraries that Windows loads before the program starts, in small letters.
pub fn libraries(b: &[u8]) -> Option<Vec<String>> {
    let p = Pe::open(b)?;
    let mut all = Vec::new();
    let mut at = p.file(p.directory(1)?.0)?;
    loop {
        let name = p.u32(at + 12)?;
        if name == 0 {
            break;
        }
        let n = p.text(p.file(name)?)?.to_lowercase();
        if !all.contains(&n) {
            all.push(n);
        }
        at += 20;
    }
    Some(all)
}

/// Libraries among them that Windows does not have by itself, so the program would not start on
/// another computer.
pub fn foreign(b: &[u8]) -> Option<Vec<String>> {
    const NOT_THERE: [&str; 8] = ["vcruntime", "msvcp", "ucrtbased", "libgcc", "libstdc++", "libwinpthread", "libunwind", "libc++"];
    Some(libraries(b)?.into_iter().filter(|l| NOT_THERE.iter().any(|n| l.starts_with(n))).collect())
}

/// Whether the file carries a signature. Whether Windows trusts it is another question.
pub fn signed(b: &[u8]) -> bool {
    Pe::open(b).and_then(|p| p.directory(4)).is_some_and(|(at, size)| size > 8 && (at as usize + size as usize) <= b.len())
}

/// Kind, number and contents of every resource, read the way Windows does.
#[cfg(test)]
pub fn resources(b: &[u8]) -> Option<Vec<(u32, u32, Vec<u8>)>> {
    let p = Pe::open(b)?;
    let root = p.file(p.directory(2)?.0)?;
    // The lines of one table: number, and where it leads.
    let lines = |at: usize| -> Option<Vec<(u32, usize)>> {
        let n = p.u16(at + 12)? as usize + p.u16(at + 14)? as usize;
        (0..n).map(|i| Some((p.u32(at + 16 + i * 8)?, root + (p.u32(at + 20 + i * 8)? & 0x7fff_ffff) as usize))).collect()
    };
    let mut all = Vec::new();
    for (kind, at) in lines(root)? {
        for (number, at) in lines(at)? {
            for (_, at) in lines(at)? {
                let from = p.file(p.u32(at)?)?;
                all.push((kind, number, b.get(from..from + p.u32(at + 4)? as usize)?.to_vec()));
            }
        }
    }
    Some(all)
}
