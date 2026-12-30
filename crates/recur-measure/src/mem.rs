//! Reads how much memory a process uses, on Linux and Windows.
#![allow(dead_code)]

/// Megabytes, in the order of `sys::COLUMNS`.
pub type Reading = Option<[f64; 3]>;

/// A process and everything it started, together.
pub fn read(root: u32) -> Reading {
    sys::family(root).into_iter().filter_map(sys::read).reduce(|a, b| [a[0] + b[0], a[1] + b[1], a[2] + b[2]])
}

#[cfg(target_os = "linux")]
pub mod sys {
    pub const COLUMNS: [&str; 3] = ["PSS", "USS", "RSS"];
    pub const LEGEND: &str = "PSS = แรมของแอปโดยแบ่งส่วนที่ใช้ร่วมกับโปรแกรมอื่นตามจำนวนผู้ใช้ (ตัวเลขหลัก)\nUSS = เฉพาะส่วนที่แอปใช้คนเดียว\nRSS = ทั้งหมดที่แอปแตะ รวมส่วนที่ใช้ร่วมเต็มจำนวน";

    /// The process and everything it started.
    pub fn family(root: u32) -> Vec<u32> {
        let mut parents = Vec::new();
        for e in std::fs::read_dir("/proc").into_iter().flatten().flatten() {
            let Some(pid) = e.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else { continue };
            let Ok(stat) = std::fs::read_to_string(e.path().join("stat")) else { continue };
            if let Some(p) = stat.rsplit(')').next().and_then(|s| s.split_whitespace().nth(1)).and_then(|s| s.parse::<u32>().ok()) {
                parents.push((pid, p));
            }
        }
        let mut all = vec![root];
        let mut i = 0;
        while i < all.len() {
            all.extend(parents.iter().filter(|p| p.1 == all[i]).map(|p| p.0).collect::<Vec<_>>());
            i += 1;
        }
        all
    }

    pub fn read(pid: u32) -> super::Reading {
        let mut sum = [0.0; 3];
        for l in std::fs::read_to_string(format!("/proc/{pid}/smaps_rollup")).ok()?.lines() {
            let mut w = l.split_whitespace();
            let (Some(k), Some(v)) = (w.next(), w.next().and_then(|v| v.parse::<f64>().ok())) else { continue };
            match k {
                "Pss:" => sum[0] += v / 1024.0,
                "Private_Clean:" | "Private_Dirty:" => sum[1] += v / 1024.0,
                "Rss:" => sum[2] += v / 1024.0,
                _ => {}
            }
        }
        (sum[0] > 0.0).then_some(sum)
    }

    pub fn system() -> String {
        let get = |f: &str, k: &str| std::fs::read_to_string(f).unwrap_or_default().lines().find(|l| l.starts_with(k)).map(|l| l[k.len()..].trim_matches(|c: char| " \t:=\"".contains(c)).to_string()).unwrap_or_default();
        format!("{}, {}", get("/etc/os-release", "PRETTY_NAME"), get("/proc/cpuinfo", "model name"))
    }
    pub fn prepare() {}
}

#[cfg(windows)]
pub mod sys {
    use std::ffi::c_void;
    pub const COLUMNS: [&str; 3] = ["Private WS", "Working Set", "Commit"];
    pub const LEGEND: &str = "Private WS = แรมที่แอปใช้คนเดียว เป็นตัวเลขเดียวกับช่อง Memory ใน Task Manager (ตัวเลขหลัก)\nWorking Set = รวมส่วนที่ใช้ร่วมกับโปรแกรมอื่นด้วย\nCommit = หน่วยความจำที่จองไว้ อาจไม่ได้อยู่ในแรมทั้งหมด";

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Counters {
        cb: u32, faults: u32, peak_ws: usize, ws: usize, q1: usize, q2: usize, q3: usize, q4: usize,
        pagefile: usize, peak_pagefile: usize, private_usage: usize, private_ws: usize, shared_commit: u64,
    }
    #[repr(C)]
    struct Entry {
        size: u32, usage: u32, pid: u32, heap: usize, module: u32, threads: u32, parent: u32, base: i32, flags: u32, name: [u16; 260],
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn CreateToolhelp32Snapshot(what: u32, pid: u32) -> *mut c_void;
        fn Process32FirstW(h: *mut c_void, e: *mut Entry) -> i32;
        fn Process32NextW(h: *mut c_void, e: *mut Entry) -> i32;
        fn GetProcessTimes(h: *mut c_void, made: *mut u64, gone: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
        fn CloseHandle(h: *mut c_void) -> i32;
        fn K32GetProcessMemoryInfo(h: *mut c_void, c: *mut Counters, size: u32) -> i32;
        fn K32QueryWorkingSet(h: *mut c_void, buf: *mut c_void, size: u32) -> i32;
        fn SetConsoleOutputCP(cp: u32) -> i32;
    }

    /// Every process: number, parent, name.
    pub fn processes() -> Vec<(u32, u32, String)> {
        let mut out = Vec::new();
        // Safety: the structure has the size that it says it has, and the handle is closed.
        unsafe {
            let h = CreateToolhelp32Snapshot(2, 0);
            let mut e: Entry = std::mem::zeroed();
            e.size = std::mem::size_of::<Entry>() as u32;
            let mut more = Process32FirstW(h, &mut e) != 0;
            while more {
                let n = e.name.iter().position(|c| *c == 0).unwrap_or(260);
                out.push((e.pid, e.parent, String::from_utf16_lossy(&e.name[..n])));
                more = Process32NextW(h, &mut e) != 0;
            }
            CloseHandle(h);
        }
        out
    }
    /// When a process began, and the processor time it has used, in units of 100 ns.
    pub fn times(pid: u32) -> Option<(u64, u64)> {
        // Safety: four numbers to write to, and the handle is closed.
        unsafe {
            let h = OpenProcess(0x1000, 0, pid);
            if h.is_null() {
                return None;
            }
            let mut t = [0u64; 4];
            let p = t.as_mut_ptr();
            let ok = GetProcessTimes(h, p, p.add(1), p.add(2), p.add(3)) != 0;
            CloseHandle(h);
            ok.then_some((t[0], t[2] + t[3]))
        }
    }
    /// The process and everything it started.
    pub fn family(root: u32) -> Vec<u32> {
        let all = processes();
        let mut out = vec![root];
        let mut i = 0;
        while i < out.len() {
            let me = times(out[i]).map(|t| t.0);
            // Numbers are used again. A child is never older than its parent.
            let kids: Vec<u32> = all.iter().filter(|p| p.1 == out[i] && !out.contains(&p.0) && times(p.0).map(|t| t.0) >= me).map(|p| p.0).collect();
            out.extend(kids);
            i += 1;
        }
        out
    }

    pub fn read(pid: u32) -> super::Reading {
        const MB: f64 = 1048576.0;
        // Safety: plain Win32 calls with buffers of the sizes we state.
        unsafe {
            let h = OpenProcess(0x0400 | 0x0010, 0, pid);
            if h.is_null() {
                return None;
            }
            let mut c: Counters = std::mem::zeroed();
            // Windows 10 22H2 and later report the private working set directly.
            let full = std::mem::size_of::<Counters>() as u32;
            c.cb = full;
            let mut private = 0.0;
            if K32GetProcessMemoryInfo(h, &mut c, full) != 0 && c.private_ws > 0 {
                private = c.private_ws as f64 / MB;
            } else {
                c = std::mem::zeroed();
                c.cb = full - 16;
                if K32GetProcessMemoryInfo(h, &mut c, full - 16) == 0 {
                    CloseHandle(h);
                    return None;
                }
                // Older systems: count pages that nobody else shares.
                let mut pages = vec![0usize; c.ws / 4096 * 2 + 4096];
                if K32QueryWorkingSet(h, pages.as_mut_ptr().cast(), (pages.len() * 8) as u32) != 0 {
                    let n = pages[0].min(pages.len() - 1);
                    private = pages[1..=n].iter().filter(|p| **p & 0x100 == 0).count() as f64 * 4096.0 / MB;
                }
            }
            CloseHandle(h);
            Some([private, c.ws as f64 / MB, c.private_usage as f64 / MB])
        }
    }

    pub fn system() -> String {
        let ver = std::process::Command::new("cmd").args(["/c", "ver"]).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
        format!("{ver}, {}", std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_default())
    }
    pub fn prepare() {
        // Safety: only switches the console to UTF-8, so Thai shows correctly.
        unsafe { SetConsoleOutputCP(65001) };
    }
}

#[cfg(not(any(target_os = "linux", windows)))]
pub mod sys {
    pub const COLUMNS: [&str; 3] = ["RSS", "RSS", "RSS"];
    pub const LEGEND: &str = "RSS = หน่วยความจำทั้งหมดที่โปรเซสแตะ (MB)";

    pub fn family(root: u32) -> Vec<u32> {
        let mut parents: Vec<(u32, u32)> = Vec::new();
        if let Ok(out) = std::process::Command::new("ps").args(["-axo", "pid=,ppid="]).output() {
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                let mut parts = line.split_whitespace();
                if let (Some(pid), Some(ppid)) = (parts.next().and_then(|s| s.parse().ok()), parts.next().and_then(|s| s.parse().ok())) {
                    parents.push((pid, ppid));
                }
            }
        }
        let mut all = vec![root];
        let mut i = 0;
        while i < all.len() {
            all.extend(parents.iter().filter(|p| p.1 == all[i]).map(|p| p.0).collect::<Vec<_>>());
            i += 1;
        }
        all
    }

    pub fn read(pid: u32) -> super::Reading {
        let out = std::process::Command::new("ps").args(["-o", "rss=", "-p", &pid.to_string()]).output().ok()?;
        let kb: f64 = String::from_utf8_lossy(&out.stdout).trim().parse().ok()?;
        let mb = kb / 1024.0;
        (mb > 0.0).then_some([mb, mb, mb])
    }

    pub fn system() -> String {
        let run = |cmd: &str, args: &[&str]| {
            std::process::Command::new(cmd)
                .args(args)
                .output()
                .ok()
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .unwrap_or_default()
        };
        let os = run("sw_vers", &["-productVersion"]);
        let cpu = run("sysctl", &["-n", "machdep.cpu.brand_string"]);
        format!("macOS {os}, {cpu}")
    }

    pub fn prepare() {}
}

