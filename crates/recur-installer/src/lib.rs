//! What runs on the computer of the person who installs an app: a setup program that also updates,
//! and an uninstaller. Both only touch what belongs to the person who runs them, so neither asks for
//! administrator rights.
//!
//! `place.rs` and `version.rs` are plain file work and run on every system, so that they can be tested
//! anywhere. `win.rs` holds everything that only Windows knows about.
pub mod place;
pub mod version;
mod words;

#[cfg(windows)]
mod dialog;
#[cfg(windows)]
mod run;
#[cfg(windows)]
pub mod win;
#[cfg(windows)]
pub use run::{setup, uninstall};

/// The app, as `recur.json` describes it.
pub struct Product {
    /// Names the folder of the app, the folder of its data, and its entry in the list of installed apps.
    pub id: &'static str,
    /// What people read.
    pub name: &'static str,
    /// File name of the program, `todo.exe`.
    pub exe: &'static str,
    pub version: &'static str,
    /// Empty if `recur.json` names none.
    pub publisher: &'static str,
}

/// One file inside the setup program.
pub struct Packed {
    pub data: &'static [u8],
    /// Bytes once unpacked.
    pub size: usize,
}

/// File name of the uninstaller, beside the app.
pub const UNINSTALLER: &str = "uninstall.exe";

/// How the programs end, for scripts that run them with `--silent`.
pub mod code {
    pub const DONE: i32 = 0;
    pub const CANCELLED: i32 = 1;
    pub const BAD_OPTION: i32 = 2;
    /// The app is open, and `--close-app` was not given or did not help.
    pub const APP_OPEN: i32 = 3;
    /// A newer version is installed, and `--allow-older` was not given.
    pub const NEWER_THERE: i32 = 4;
    pub const FAILED: i32 = 5;
    /// Another setup or uninstall of the same app is at work.
    pub const BUSY: i32 = 6;
}

impl Packed {
    /// The file, or nothing if a single byte of it went bad on the way.
    pub fn unpack(&self) -> Option<Vec<u8>> {
        use std::io::Read;
        let mut out = Vec::with_capacity(self.size);
        // One byte more than there should be, to notice when there is more. The format has its own sums.
        lzma_rust2::XzReader::new(self.data, false).take(self.size as u64 + 1).read_to_end(&mut out).ok()?;
        (out.len() == self.size).then_some(out)
    }
}
