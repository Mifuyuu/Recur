//! What a Recur app may do outside its own window: keep files in its own folder, open and save the
//! files that somebody chooses, and run its native commands. Everything goes through [`Engine`], which checks permissions on every call.
#[cfg(feature = "pictures")]
pub mod apart;
pub mod dialog;
mod engine;
pub mod exif;
mod files;
pub mod json;
mod log;
pub mod name;
#[cfg(feature = "network")]
pub mod net;
pub mod open;
mod picks;
#[cfg(feature = "pictures")]
pub mod pictures;
mod seal;
#[cfg(feature = "update")]
pub mod update;
pub mod zone;

pub use dialog::{Ask, Mode};
pub use engine::{Answer, Engine, FileOp, Fresh, Job, Left, Note, Parse, Plain, Setup, UrlOpener, EVENTS_WAITING, FILES_WAITING, WORK_RUNNING, WORK_WAITING};
#[cfg(feature = "pictures")]
pub use engine::Opener;
pub use files::{Files, Info};
pub use json::{Bad, Json};

/// What the app knows about its own updates, from `recur.json`.
#[derive(Debug)]
pub struct Update {
    pub id: &'static str,
    /// The version that runs now.
    pub version: &'static str,
    /// Where the file that describes the newest version is.
    pub address: &'static str,
    /// Any of these may have signed it. 64 hexadecimal digits each.
    pub keys: &'static [&'static str],
    /// Places that may be asked, as `network:https://...`.
    pub places: &'static [&'static str],
}

/// Why a command did not work. `code` is for the app to decide by, `message` is for people.
#[derive(Clone, Debug, PartialEq)]
pub struct Failure {
    pub code: &'static str,
    pub message: String,
    /// More for whoever repairs the app. Goes to the log only, and never holds names or contents.
    pub(crate) detail: String,
    /// What a server answered (404, 500), or 0 if it was not that.
    pub status: u16,
    /// Text body returned with an HTTP error status (4xx/5xx), or empty if none. Never written to logs.
    pub body: String,
}

impl Failure {
    /// For native commands of an app: a short code and a sentence for people.
    pub fn new(code: &'static str, message: impl Into<String>) -> Failure {
        Failure { code, message: message.into(), detail: String::new(), status: 0, body: String::new() }
    }
    pub fn detail(mut self, d: impl Into<String>) -> Failure {
        self.detail = d.into();
        self
    }
    /// One of the failures that Recur itself has, with its words.
    pub fn known(code: &'static str) -> Failure {
        let message = match code {
            "denied" => "This app does not have permission to do this",
            "bad_name" => "This file name cannot be used",
            "not_found" => "The file was not found",
            "too_large" => "The data is larger than this app allows",
            "too_many" => "There are more files than this app can handle at once",
            "too_deep" => "The data is nested too deeply",
            "damaged" => "The file is damaged and cannot be opened",
            "mismatch" => "The data in the file does not match what this version of the app expects",
            "disk_full" => "The disk is full",
            "in_use" => "This app is open in another window, so this window cannot save",
            "busy" => "Too much is still waiting to be done. Try again",
            "cancelled" => "Cancelled",
            "cannot_encrypt" => "The data could not be encrypted, so it was not saved",
            "unavailable" => "The app's data folder cannot be opened",
            "crashed" => "This task stopped because of an error in its code",
            "closing" => "The app is closing",
            "no_dialog" => "The window for choosing files cannot be opened",
            "dialog_open" => "A window for choosing files is already open",
            "not_text" => "This file is not UTF-8 or UTF-16 text",
            "not_file" => "What was chosen is not an ordinary file",
            "no_file" => "No file has been chosen yet",
            "not_folder" => "What was chosen is not a folder",
            "no_folder" => "No folder has been chosen yet",
            "changed" => "Another program changed this file after it was opened, so it was not overwritten",
            "read_only" => "This file is read-only",
            "no_access" => "The system does not let the app read or write here",
            "bad_address" => "This web address cannot be used",
            "open_failed" => "The link could not be opened in the browser",
            #[cfg(feature = "network")]
            "no_connection" => "There is no connection, or the server was not found",
            #[cfg(feature = "network")]
            "timeout" => "The server did not answer in time",
            #[cfg(feature = "network")]
            "certificate" => "The server's identity could not be confirmed, so nothing was sent",
            #[cfg(feature = "network")]
            "http" => "The server could not do what was asked",
            #[cfg(feature = "network")]
            "bad_answer" => "The server's answer could not be read",
            #[cfg(feature = "network")]
            "redirected" => "The server redirected to an address that the app did not declare",
            #[cfg(feature = "network")]
            "bad_header" => "The headers of the request cannot be used",
            #[cfg(feature = "pictures")]
            "not_image" => "This image cannot be opened. Only JPEG, PNG and WebP images work",
            #[cfg(feature = "update")]
            "bad_signature" => "This update is not from the maker of the app, so it was not installed",
            #[cfg(feature = "update")]
            "bad_update" => "The update is damaged or belongs to another app, so it was not installed",
            #[cfg(feature = "update")]
            "no_update" => "This is already the latest version",
            #[cfg(feature = "update")]
            "not_installed" => "This app was not installed with its installer, so it cannot update itself",
            #[cfg(feature = "update")]
            "blocked" => "Windows did not let the installer of the new version run",
            #[cfg(feature = "update")]
            "install_failed" => "The new version could not be installed. The app is still the old version",
            _ => "The file could not be read or written",
        };
        Failure::new(code, message)
    }
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({})", self.message, self.code)
    }
}
impl std::error::Error for Failure {}

impl From<std::io::Error> for Failure {
    fn from(e: std::io::Error) -> Failure {
        use std::io::ErrorKind as K;
        let code = match e.kind() {
            K::NotFound => "not_found",
            K::PermissionDenied => "no_access",
            K::StorageFull | K::QuotaExceeded => "disk_full",
            // Windows has a second code for a full disk.
            _ if cfg!(windows) && e.raw_os_error() == Some(39) => "disk_full",
            _ => "io",
        };
        // The number only: messages of the system can hold the path, and with it the person's name.
        let detail = e.raw_os_error().map_or(format!("{:?}", e.kind()), |n| format!("os error {n}"));
        Failure::known(code).detail(detail)
    }
}
