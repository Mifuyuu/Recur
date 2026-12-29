//! Everything people read, in Thai where Windows speaks Thai and in English everywhere else.
#![cfg_attr(not(windows), allow(dead_code))]
use crate::Product;

pub struct Words {
    pub thai: bool,
}

/// `(what stands large, the rest)`
pub type Text = (String, String);

impl Words {
    fn pick(&self, th: impl Into<String>, en: impl Into<String>) -> String {
        if self.thai { th.into() } else { en.into() }
    }
    pub fn title(&self, p: &Product) -> String {
        self.pick(format!("ติดตั้ง {}", p.name), format!("{} setup", p.name))
    }
    pub fn uninstall_title(&self, p: &Product) -> String {
        self.pick(format!("ถอนการติดตั้ง {}", p.name), format!("Uninstall {}", p.name))
    }

    pub fn ask_install(&self, p: &Product, size: usize, folder: &str) -> Text {
        let mb = size as f64 / 1048576.0;
        let by = if p.publisher.is_empty() { self.pick("ไม่ได้ระบุ", "not given") } else { p.publisher.to_string() };
        (
            self.pick(format!("ติดตั้ง \"{}\" ไหม", p.name), format!("Install {}?", p.name)),
            self.pick(
                format!("รุ่น {}\nผู้พัฒนา: {by}\nใช้พื้นที่ {mb:.1} MB\n\nติดตั้งให้เฉพาะบัญชีของคุณ ไม่ต้องใช้สิทธิ์ผู้ดูแล\n{folder}", p.version),
                format!("Version {}\nPublisher: {by}\nNeeds {mb:.1} MB\n\nInstalls for your account only. No administrator rights needed.\n{folder}", p.version),
            ),
        )
    }
    pub fn ask_update(&self, p: &Product, old: &str) -> Text {
        (
            self.pick(format!("อัปเดต \"{}\" ไหม", p.name), format!("Update {}?", p.name)),
            self.pick(format!("จากรุ่น {old} เป็นรุ่น {}\nข้อมูลที่บันทึกไว้ในแอปยังอยู่เหมือนเดิม", p.version), format!("From version {old} to {}\nWhat you saved in the app stays as it is.", p.version)),
        )
    }
    pub fn ask_again(&self, p: &Product) -> Text {
        (
            self.pick(format!("ติดตั้ง \"{}\" อยู่แล้ว", p.name), format!("{} is already installed", p.name)),
            self.pick(
                format!("เป็นรุ่น {} เหมือนกัน ถ้าแอปเปิดไม่ได้หรือไฟล์หาย ให้ติดตั้งซ้ำ\nข้อมูลที่บันทึกไว้ในแอปยังอยู่เหมือนเดิม", p.version),
                format!("It is the same version, {}. If the app does not open, install it again.\nWhat you saved in the app stays as it is.", p.version),
            ),
        )
    }
    pub fn ask_older(&self, p: &Product, there: &str) -> Text {
        (
            self.pick(format!("ในเครื่องมี \"{}\" รุ่นใหม่กว่า", p.name), format!("A newer {} is installed", p.name)),
            self.pick(
                format!("ในเครื่องเป็นรุ่น {there} ส่วนตัวนี้คือรุ่น {}\nถ้าย้อนไปรุ่นเก่า แอปอาจเปิดข้อมูลที่รุ่นใหม่บันทึกไว้ไม่ได้", p.version),
                format!("You have version {there}, and this is {}.\nThe older version may not be able to open what the newer one saved.", p.version),
            ),
        )
    }
    pub fn installed(&self, p: &Product, updated: bool) -> Text {
        (
            if updated { self.pick(format!("อัปเดต \"{}\" แล้ว", p.name), format!("{} is up to date", p.name)) } else { self.pick(format!("ติดตั้ง \"{}\" แล้ว", p.name), format!("{} is installed", p.name)) },
            self.pick("เปิดได้จากเมนู Start\nถอนการติดตั้งได้ที่ Settings > Apps > Installed apps", "Open it from the Start menu.\nTo uninstall it, go to Settings > Apps > Installed apps."),
        )
    }
    pub fn ask_uninstall(&self, p: &Product) -> Text {
        (
            self.pick(format!("ถอนการติดตั้ง \"{}\" ไหม", p.name), format!("Uninstall {}?", p.name)),
            self.pick("ข้อมูลที่บันทึกไว้ในแอปจะยังอยู่ในเครื่อง ติดตั้งใหม่แล้วใช้ต่อได้", "What you saved in the app stays on this computer, for when you install it again."),
        )
    }
    pub fn also_data(&self) -> String {
        self.pick("ลบข้อมูลที่บันทึกไว้ในแอปด้วย (กู้คืนไม่ได้)", "Also delete what I saved in the app (cannot be undone)")
    }
    pub fn uninstalled(&self, p: &Product, data: Option<&str>) -> Text {
        (
            self.pick(format!("ถอนการติดตั้ง \"{}\" แล้ว", p.name), format!("{} is uninstalled", p.name)),
            match data {
                Some(d) => self.pick(format!("ข้อมูลของแอปยังอยู่ที่\n{d}"), format!("Its data is still in\n{d}")),
                None => String::new(),
            },
        )
    }
    pub fn app_open(&self, p: &Product) -> Text {
        (self.pick(format!("\"{}\" เปิดอยู่", p.name), format!("{} is open", p.name)), self.pick("ต้องปิดแอปก่อน แอปจะบันทึกงานให้เสร็จแล้วจึงปิด", "It has to close first. It finishes saving before it closes."))
    }
    pub fn closing(&self, p: &Product) -> Text {
        (self.pick(format!("กำลังรอให้ \"{}\" ปิด", p.name), format!("Waiting for {} to close", p.name)), String::new())
    }
    pub fn still_open(&self, p: &Product) -> Text {
        (
            self.pick(format!("\"{}\" ยังไม่ปิด", p.name), format!("{} did not close", p.name)),
            self.pick("ในแอปอาจมีงานที่ยังไม่ได้บันทึก ลองดูที่หน้าต่างแอปแล้วปิดเอง จากนั้นกดลองอีกครั้ง", "It may have something unsaved. Look at its window, close it yourself, then try again."),
        )
    }
    pub fn working(&self) -> Text {
        (self.pick("กำลังทำงาน", "Working"), String::new())
    }
    pub fn trouble(&self, what: &Trouble) -> Text {
        use Trouble::*;
        let (big, small) = match what {
            DiskFull => (self.pick("พื้นที่ในเครื่องไม่พอ", "The disk is full"), self.pick("ลบไฟล์ที่ไม่ใช้ แล้วลองอีกครั้ง", "Delete something you no longer need, then try again.")),
            InUse => (self.pick("มีไฟล์ของแอปถูกใช้อยู่", "A file of the app is in use"), self.pick("ปิดแอป หรือรอสักครู่ให้โปรแกรมป้องกันไวรัสตรวจเสร็จ แล้วลองอีกครั้ง", "Close the app, or wait until the virus scanner is done, then try again.")),
            Damaged => (self.pick("ตัวติดตั้งเสีย", "This setup file is damaged"), self.pick("ดาวน์โหลดใหม่ แล้วลองอีกครั้ง", "Download it again.")),
            Taken => (self.pick("มีโปรแกรมอื่นใช้ชื่อนี้อยู่", "Another program uses this name"), self.pick("ติดตั้งไม่ได้ เพราะจะไปทับรายการของโปรแกรมนั้น ให้แจ้งผู้พัฒนา", "Installing would replace its entry. Please tell the developer.")),
            Busy => (self.pick("กำลังติดตั้งหรือถอนแอปนี้อยู่แล้ว", "This app is already being installed or uninstalled"), self.pick("ทำหน้าต่างนั้นให้เสร็จก่อน", "Finish that window first.")),
            DataOpen => (self.pick("มีแอปอีกตัวเปิดข้อมูลนี้อยู่", "Another copy of the app is using this data"), self.pick("ปิดแอปตัวนั้นก่อน แล้วลองอีกครั้ง", "Close that copy first, then try again.")),
            Other => (self.pick("ทำไม่สำเร็จ", "It did not work"), String::new()),
        };
        (big, small)
    }
    pub fn unchanged(&self) -> String {
        self.pick("ยังไม่มีอะไรในเครื่องเปลี่ยน", "Nothing on this computer has changed.")
    }

    pub fn install(&self) -> String {
        self.pick("ติดตั้ง", "Install")
    }
    pub fn update(&self) -> String {
        self.pick("อัปเดต", "Update")
    }
    pub fn again(&self) -> String {
        self.pick("ติดตั้งซ้ำ", "Install again")
    }
    pub fn older(&self) -> String {
        self.pick("ย้อนเป็นรุ่นเก่า", "Use the older version")
    }
    pub fn uninstall(&self) -> String {
        self.pick("ถอนการติดตั้ง", "Uninstall")
    }
    pub fn cancel(&self) -> String {
        self.pick("ยกเลิก", "Cancel")
    }
    pub fn close(&self) -> String {
        self.pick("ปิด", "Close")
    }
    pub fn open_app(&self) -> String {
        self.pick("เปิดแอป", "Open the app")
    }
    pub fn close_app(&self) -> String {
        self.pick("ปิดแอปแล้วทำต่อ", "Close it and go on")
    }
    pub fn please_wait(&self) -> String {
        self.pick("รอสักครู่", "Please wait")
    }
    pub fn retry(&self) -> String {
        self.pick("ลองอีกครั้ง", "Try again")
    }
}

/// Why something did not work, as far as a person can do something about it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trouble {
    DiskFull,
    InUse,
    Damaged,
    /// The entry in the list of installed apps belongs to something that is not a Recur app.
    Taken,
    Busy,
    DataOpen,
    Other,
}

impl From<&std::io::Error> for Trouble {
    fn from(e: &std::io::Error) -> Trouble {
        match (e.kind(), e.raw_os_error()) {
            (std::io::ErrorKind::StorageFull, _) => Trouble::DiskFull,
            // Sharing, lock and access: the last is also what replacing a running program gives.
            (_, Some(5 | 32 | 33)) if cfg!(windows) => Trouble::InUse,
            _ => Trouble::Other,
        }
    }
}
