# เริ่มใช้งาน

Recur แปลงโค้ด `.tsx` กับ `.css` ที่เขียนแบบ React เป็นโปรแกรมเดสก์ท็อปไฟล์เดียว ไม่มีเบราว์เซอร์และไม่มีตัวรัน JavaScript อยู่ข้างใน

::: warning Recur ยังไม่ถึงรุ่น 1.0
ใช้ได้บน Windows, Linux (X11) และ macOS รองรับ React กับ CSS เพียงบางส่วน ถ้าใช้สิ่งที่ยังไม่รองรับ ตัวแปลจะแจ้ง error พร้อมบรรทัดและวิธีแก้ ดู [ระบบที่รองรับ](SUPPORT.md)
:::

## ติดตั้ง

1. ดาวน์โหลดไฟล์สำหรับ Windows หรือ Linux (x64) จาก [รุ่นล่าสุด](https://github.com/Mifuyuu/Recur/releases/latest) แล้วแตกไฟล์
2. เพิ่มโฟลเดอร์ที่มี `recur.exe` (บน Linux คือ `recur`) เข้าใน `PATH` หรือเปิดเทอร์มินัลในโฟลเดอร์นั้น แล้วพิมพ์ `.\recur` (บน Linux คือ `./recur`) แทนคำว่า `recur` ในคู่มือนี้

แค่นี้ก็สร้างแอปและดูผลด้วย `recur dev` ได้แล้ว **ถ้าจะ build เป็นโปรแกรมจริง ต้องมี [Rust](https://rustup.rs) รุ่น 1.97 ขึ้นไปด้วย** บน Windows ตัวติดตั้ง Rust จะบอกเองถ้าต้องลง Visual Studio Build Tools เพิ่ม

- **Windows อาจเตือน** ตอนเปิดโปรแกรม เพราะยังไม่ได้เซ็นชื่อ เครื่องที่เปิด Smart App Control อาจไม่ยอมให้เปิด
- **บน Linux** ต้องมี `libxkbcommon-x11` ด้วย และถ้าแอปเปิดไฟล์ของผู้ใช้ ต้องมี `zenity` หรือ `kdialog`
- **บน macOS** ยังไม่มีไฟล์ให้ดาวน์โหลด ให้ติดตั้งจากซอร์สโค้ดตามด้านล่าง
- **อย่าลบไฟล์อื่นในโฟลเดอร์** `recur build` ใช้โค้ดที่อยู่ข้างตัวโปรแกรม

::: details ติดตั้งจากซอร์สโค้ดแทน
ต้องมี Rust และ [Git](https://git-scm.com)

```sh
git clone https://github.com/Mifuyuu/Recur.git
cd Recur
cargo install --path crates/recur-cli
```

คำสั่ง `recur` ใช้โค้ดในโฟลเดอร์นี้ตอน build ถ้าย้าย ให้ตั้งตัวแปร `RECUR_HOME` ชี้ไปที่ใหม่
:::

## สร้างแอปแรก

```sh
recur new my-app
recur dev my-app
```

หน้าต่างแอปเปิดขึ้นมา ปล่อยค้างไว้ แล้วเปิด `my-app/src/App.tsx` ในโปรแกรมแก้โค้ด เปลี่ยนคำว่า `Hello` เป็นอย่างอื่น แล้วบันทึก หน้าต่างเปลี่ยนตามทันที

## ในโฟลเดอร์มีอะไร

| ไฟล์ | คืออะไร |
|---|---|
| `src/App.tsx` | หน้าจอหลัก |
| `src/app.css` | หน้าตา |
| `recur.json` | ชื่อ ขนาดหน้าต่าง และสิทธิ์ของแอป |
| `tsconfig.json`, `recur.d.ts` | ให้ VS Code เติมชื่อและขีดเส้นใต้ชนิดที่ผิด ไม่ติดไปในแอป |

## คำสั่งที่ใช้บ่อย

ถ้าอยู่ในโฟลเดอร์แอปแล้ว สามารถละ `my-app` ได้ (จะใช้โฟลเดอร์ปัจจุบัน `.` แทน)

| คำสั่ง | ทำอะไร |
|---|---|
| `recur dev [my-app]` | เปิดแอป แก้แล้วเห็นผลทันที |
| `recur check [my-app]` | ตรวจโค้ดอย่างเดียว |
| `recur run [my-app]` | build แล้วเปิด |
| `recur build [my-app]` | สร้างโปรแกรมใน `my-app/dist/` |
| `recur clean [my-app]` | ลบ `.recur/` และโปรแกรมใน `dist/` ส่วนตัวติดตั้งและไฟล์ที่คุณวางไว้เองยังอยู่ |
| `recur doctor [my-app]` | ตรวจ Rust, ไฟล์ runtime ของ Recur และความพร้อมของแอป |
| `recur installer [my-app]` | สร้างตัวติดตั้ง Windows ใน `my-app/dist/` |
| `recur version` | ดูว่าเป็น Recur รุ่นไหน |

## ไปต่อ

- ยังไม่เคยทำแอปด้วย Recur: [บทเรียน ทำแอปรายจ่าย](tutorial/1-screen.md)
- เขียน React เป็นแล้ว: [มาจาก React](from-react.md)
