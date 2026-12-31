//! Encrypts the app's files with a key that Windows keeps for this person (DPAPI), so that a copy of
//! the folder is of no use elsewhere. Programs of the same person can still ask Windows to open them.
//!
//! shortcut: Windows only, use the Keychain and the Secret Service when apps need this on macOS and Linux
use crate::Failure;

/// Every encrypted file begins with this. No text has the byte 0xFF, so files from before stay readable.
const MARK: &[u8] = b"\xFFrecur-sealed-1\n";
/// Most bytes that encryption adds to a file.
pub const EXTRA: usize = 1024;

pub fn is_sealed(file: &[u8]) -> bool {
    file.starts_with(MARK)
}

pub fn seal(text: &str) -> Result<Vec<u8>, Failure> {
    let made = system::run(c"CryptProtectData", text.as_bytes()).map_err(|e| Failure::known("cannot_encrypt").detail(e))?;
    Ok([MARK, &made].concat())
}

/// The bytes that were encrypted, or nothing if the file changed or belongs to another person or computer.
pub fn open(file: &[u8]) -> Option<Vec<u8>> {
    system::run(c"CryptUnprotectData", file.strip_prefix(MARK)?).ok()
}

#[cfg(windows)]
mod system {
    use std::ffi::{c_void, CStr};
    use std::ptr::null;

    #[repr(C)]
    struct Blob(u32, *mut u8);
    /// Both functions take the same things, except for a description that we do not use.
    type Call = unsafe extern "system" fn(*const Blob, *const c_void, *const Blob, *const c_void, *const c_void, u32, *mut Blob) -> i32;
    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryExA(name: *const u8, file: *const c_void, flags: u32) -> *mut c_void;
        fn GetProcAddress(library: *mut c_void, name: *const u8) -> *mut c_void;
        fn LocalFree(p: *mut u8) -> *mut u8;
    }
    /// Look for the library in the system's own folder only.
    const SYSTEM32: u32 = 0x800;
    /// Fail rather than show a window of the system.
    const NO_WINDOW: u32 = 1;

    /// Loads the library only now: most apps never need it.
    pub fn run(function: &CStr, bytes: &[u8]) -> Result<Vec<u8>, String> {
        let input = Blob(bytes.len().try_into().map_err(|_| "too long")?, bytes.as_ptr().cast_mut());
        let mut out = Blob(0, std::ptr::null_mut());
        // SAFETY: the names end in 0 and `Call` is what Microsoft documents for both. The input is only
        // read. The output is `out.0` bytes that are ours until we give them back.
        unsafe {
            let library = LoadLibraryExA(c"crypt32.dll".as_ptr().cast(), null(), SYSTEM32);
            let f = if library.is_null() { library } else { GetProcAddress(library, function.as_ptr().cast()) };
            if f.is_null() {
                return Err("no crypt32.dll".into());
            }
            let f = std::mem::transmute::<*mut c_void, Call>(f);
            if f(&input, null(), null(), null(), null(), NO_WINDOW, &mut out) == 0 {
                return Err(std::io::Error::last_os_error().to_string());
            }
            let made = if out.0 == 0 { Vec::new() } else { std::slice::from_raw_parts(out.1, out.0 as usize).to_vec() };
            LocalFree(out.1);
            Ok(made)
        }
    }
}

#[cfg(not(windows))]
mod system {
    pub fn run(_: &std::ffi::CStr, _: &[u8]) -> Result<Vec<u8>, String> {
        Err("encryptFiles works only on Windows".into())
    }
}
