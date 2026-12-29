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
mod picks;
#[cfg(feature = "pictures")]
pub mod pictures;
#[cfg(feature = "update")]
pub mod update;

pub use dialog::Ask;
pub use engine::{Answer, Engine, FileOp, Fresh, Job, Left, Note, Parse, Plain, Setup, EVENTS_WAITING, FILES_WAITING, WORK_RUNNING, WORK_WAITING};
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
}

impl Failure {
    /// For native commands of an app: a short code and a sentence for people.
    pub fn new(code: &'static str, message: impl Into<String>) -> Failure {
        Failure { code, message: message.into(), detail: String::new(), status: 0 }
    }
    pub fn detail(mut self, d: impl Into<String>) -> Failure {
        self.detail = d.into();
        self
    }
    /// One of the failures that Recur itself has, with its words.
    pub fn known(code: &'static str) -> Failure {
        let message = match code {
            "denied" => "แอปนี้ไม่ได้รับสิทธิ์ให้ทำสิ่งนี้",
            "bad_name" => "ใช้ชื่อไฟล์นี้ไม่ได้",
            "not_found" => "ไม่พบไฟล์นี้",
            "too_large" => "ข้อมูลใหญ่เกินเพดานที่แอปตั้งไว้",
            "too_deep" => "ข้อมูลซ้อนกันลึกเกินไป",
            "damaged" => "ไฟล์เสีย เปิดไม่ได้",
            "mismatch" => "ข้อมูลในไฟล์ไม่ตรงกับแบบที่แอปรุ่นนี้รู้จัก",
            "disk_full" => "พื้นที่เก็บข้อมูลในเครื่องเต็ม",
            "in_use" => "แอปนี้เปิดอยู่อีกหน้าต่างหนึ่ง หน้าต่างนี้จึงบันทึกไม่ได้",
            "busy" => "มีงานค้างอยู่มากเกินไป ลองใหม่อีกครั้ง",
            "cancelled" => "ยกเลิกแล้ว",
            "unavailable" => "เปิดที่เก็บข้อมูลของแอปไม่ได้",
            "crashed" => "งานนี้หยุดกลางคัน เพราะโค้ดของงานผิดพลาด",
            "closing" => "แอปกำลังปิด",
            "no_dialog" => "เปิดหน้าต่างเลือกไฟล์ไม่ได้",
            "dialog_open" => "มีหน้าต่างเลือกไฟล์เปิดอยู่แล้ว",
            "not_text" => "ไฟล์นี้ไม่ใช่ข้อความแบบ UTF-8 หรือ UTF-16",
            "not_file" => "สิ่งที่เลือกไม่ใช่ไฟล์ธรรมดา",
            "no_file" => "ยังไม่ได้เลือกไฟล์",
            "changed" => "ไฟล์นี้ถูกโปรแกรมอื่นแก้หลังจากเปิด จึงยังไม่บันทึกทับ",
            "read_only" => "ไฟล์นี้ตั้งไว้ให้อ่านอย่างเดียว",
            "no_access" => "ระบบไม่ให้แอปอ่านหรือเขียนตรงนี้",
            #[cfg(feature = "network")]
            "no_connection" => "ต่อเน็ตไม่ได้ หรือหาเซิร์ฟเวอร์ไม่พบ",
            #[cfg(feature = "network")]
            "timeout" => "เซิร์ฟเวอร์ไม่ตอบในเวลาที่กำหนด",
            #[cfg(feature = "network")]
            "certificate" => "ยืนยันตัวตนของเซิร์ฟเวอร์ไม่ได้ จึงไม่ส่งข้อมูลให้",
            #[cfg(feature = "network")]
            "http" => "เซิร์ฟเวอร์ตอบว่าทำให้ไม่ได้",
            #[cfg(feature = "network")]
            "bad_answer" => "อ่านคำตอบจากเซิร์ฟเวอร์ไม่ได้",
            #[cfg(feature = "network")]
            "redirected" => "เซิร์ฟเวอร์ส่งต่อไปยังที่อยู่ที่แอปไม่ได้ประกาศไว้",
            #[cfg(feature = "network")]
            "bad_address" => "ที่อยู่เว็บนี้ใช้ไม่ได้",
            #[cfg(feature = "network")]
            "bad_header" => "หัวข้อมูลของคำขอใช้ไม่ได้",
            #[cfg(feature = "pictures")]
            "not_image" => "เปิดรูปนี้ไม่ได้ ใช้ได้เฉพาะรูป JPEG, PNG และ WebP",
            #[cfg(feature = "update")]
            "bad_signature" => "ไฟล์อัปเดตนี้ไม่ได้มาจากผู้ทำแอป จึงไม่ติดตั้ง",
            #[cfg(feature = "update")]
            "bad_update" => "ไฟล์อัปเดตเสีย หรือไม่ใช่ของแอปนี้ จึงไม่ติดตั้ง",
            #[cfg(feature = "update")]
            "no_update" => "ใช้รุ่นล่าสุดอยู่แล้ว",
            #[cfg(feature = "update")]
            "not_installed" => "แอปตัวนี้ไม่ได้ติดตั้งด้วยตัวติดตั้ง จึงอัปเดตเองไม่ได้",
            #[cfg(feature = "update")]
            "blocked" => "Windows ไม่ยอมให้เปิดตัวติดตั้งรุ่นใหม่",
            #[cfg(feature = "update")]
            "install_failed" => "ติดตั้งรุ่นใหม่ไม่สำเร็จ แอปยังเป็นรุ่นเดิม",
            _ => "อ่านหรือเขียนไฟล์ไม่ได้",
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
