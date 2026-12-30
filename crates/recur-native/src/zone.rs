//! How far the clock on the wall of this computer is from UTC.

/// Milliseconds that local time is ahead of UTC at a moment, given in milliseconds since 1970.
#[cfg(windows)]
pub fn offset(ms: f64) -> f64 {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    extern "system" {
        fn FileTimeToSystemTime(t: *const u64, out: *mut [u16; 8]) -> i32;
        fn SystemTimeToFileTime(t: *const [u16; 8], out: *mut u64) -> i32;
        // The one without Ex uses this year's rules for every year. This one knows them from about 1987 on.
        fn SystemTimeToTzSpecificLocalTimeEx(zone: *const c_void, utc: *const [u16; 8], out: *mut [u16; 8]) -> i32;
    }
    // Windows counts tenths of microseconds from 1601, and knows years up to 30827.
    let utc = ((ms.floor() + 11_644_473_600_000.0).clamp(86_400_000.0, 8e14) as u64) * 10_000;
    let (mut there, mut here, mut local) = ([0u16; 8], [0u16; 8], 0u64);
    // SAFETY: each call reads and fills structures of the size it expects. No zone means that of the computer.
    let ok = unsafe { FileTimeToSystemTime(&utc, &mut there) != 0 && SystemTimeToTzSpecificLocalTimeEx(std::ptr::null(), &there, &mut here) != 0 && SystemTimeToFileTime(&here, &mut local) != 0 };
    if ok { (local as i64 - utc as i64) as f64 / 10_000.0 } else { 0.0 }
}

#[cfg(unix)]
pub fn offset(ms: f64) -> f64 {
    extern "C" {
        fn tzset();
    }
    static ONCE: std::sync::Once = std::sync::Once::new();
    // SAFETY: `localtime_r` fills the structure, and only it is allowed to leave out reading the zone first.
    unsafe {
        ONCE.call_once(|| tzset());
        let t = (ms / 1000.0).floor() as libc::time_t;
        let mut out: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&t, &mut out).is_null() { 0.0 } else { out.tm_gmtoff as f64 * 1000.0 }
    }
}
