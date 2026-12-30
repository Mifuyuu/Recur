<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/logo-dark.svg">
    <img src="docs/brand/logo-light.svg" alt="Recur" width="340">
  </picture>
</p>

<p align="center">
  เขียนแอปเดสก์ท็อปด้วย TSX และ CSS แล้วได้โปรแกรม native ที่ไม่มีเบราว์เซอร์อยู่ข้างใน
</p>

<p align="center">
  <a href="https://github.com/Mifuyuu/Recur/releases/latest"><img src="https://img.shields.io/github/v/release/Mifuyuu/Recur?label=version&color=1f4bd8" alt="รุ่นล่าสุด"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux-1f4bd8" alt="รองรับ Windows และ Linux">
  <img src="https://img.shields.io/badge/Rust-1.97%2B-1f4bd8" alt="Rust 1.97 ขึ้นไป">
</p>

<p align="center">
  <a href="README.md">English</a> | <strong>ภาษาไทย</strong>
</p>

<p align="center">
  <a href="#เริ่มใช้งาน">เริ่มใช้งาน</a> |
  <a href="#ประสิทธิภาพ">ประสิทธิภาพ</a> |
  <a href="#ระบบที่รองรับ">ระบบที่รองรับ</a> |
  <a href="#ความปลอดภัย">ความปลอดภัย</a> |
  <a href="#เอกสาร">เอกสาร</a>
</p>

Recur เป็น framework สำหรับสร้างแอปเดสก์ท็อป คุณเขียนหน้าจอด้วยไฟล์ `.tsx` แบบ React กับไฟล์ `.css` แล้ว Recur แปลงเป็น Rust ตอน build โปรแกรมที่ได้ไม่มีเบราว์เซอร์และไม่มีตัวรัน JavaScript

- **ใช้ทรัพยากรน้อย:** แอปตัวอย่าง 11 จาก 12 ตัวใช้แรม 3.2 ถึง 7.7 MB ตอนเปิดเฉย ๆ บน Windows
- **เขียนแบบที่คุ้นเคย:** `useState`, `useEffect`, `useRef`, `async`/`await`, grid, transition และ `@media`
- **แก้แล้วเห็นผลทันที:** `recur dev` แสดงผลที่แก้โดยไม่ต้อง build ใหม่
- **กำหนดสิทธิ์ได้:** หน้าจอเรียกได้เฉพาะคำสั่งและเซิร์ฟเวอร์ที่ประกาศไว้
- **แจกได้ครบ:** สร้างตัวติดตั้ง Windows และอัปเดตที่เซ็นด้วยกุญแจของคุณ

> [!NOTE]
> Recur ยังไม่ถึงรุ่น 1.0 และรองรับ React กับ CSS เพียงบางส่วน ถ้าใช้สิ่งที่ยังไม่รองรับ ตัวแปลจะแจ้ง error พร้อมบรรทัดและวิธีแก้ รายการทั้งหมดและข้อยกเว้นอยู่ใน [docs/th/LANGUAGE.md](docs/th/LANGUAGE.md)

## เริ่มใช้งาน

ดาวน์โหลดไฟล์สำหรับ Windows หรือ Linux จาก [รุ่นล่าสุด](https://github.com/Mifuyuu/Recur/releases/latest) แตกไฟล์ แล้วเพิ่มโฟลเดอร์นั้นเข้าใน `PATH`

```sh
recur new my-app
recur dev my-app
```

เปิด `my-app/src/app.css` แก้สี แล้วบันทึก หน้าต่างแอปจะเปลี่ยนตามทันที เมื่อพร้อมแล้วใช้ `recur build my-app` เพื่อสร้างโปรแกรมใน `my-app/dist/` เฉพาะขั้นนี้ต้องมี [Rust](https://rustup.rs) รุ่น 1.97 ขึ้นไป (ทดสอบถึงรุ่น 1.101.0)

`recur new` สร้าง `tsconfig.json` และ `recur.d.ts` ให้ด้วย VS Code และ editor อื่นจึงเติมชื่อและขีดเส้นใต้ชนิดที่ผิดได้ โดยไม่ต้องลงแพ็กเกจ npm

- **Linux:** ต้องมี `libxkbcommon-x11` และต้องมี `zenity` หรือ `kdialog` ถ้าแอปเปิดไฟล์ของผู้ใช้
- **สร้างตัวติดตั้ง Windows จาก Linux:** ต้องมี `gcc-mingw-w64-x86-64` และ `rustup target add x86_64-pc-windows-gnu`
- **Windows อาจเตือน** ตอนเปิด `recur.exe` เพราะยังไม่ได้เซ็นชื่อ
- **ติดตั้งจากซอร์สโค้ด:** clone repo นี้ แล้วรัน `cargo install --path crates/recur-cli` ข้างใน ถ้าย้ายโฟลเดอร์ทีหลัง ให้ตั้ง `RECUR_HOME`

## ตัวอย่างโค้ด

```tsx
import { useState } from "recur";
import "./app.css";

export default function App() {
  const [name, setName] = useState("");

  return (
    <label>
      ชื่อ <input value={name} onChange={(e) => setName(e.target.value)} autoFocus />
      {name !== "" && <strong>สวัสดี {name}</strong>}
    </label>
  );
}
```

แอปตัวอย่างใน `examples/` เปิดได้ด้วย `recur run` เช่น `recur run examples/journal`

| แอป | แสดงอะไร |
|---|---|
| `journal` | แถบหัวหน้าต่างที่วาดเอง โหมดมืด async และ `useRef` |
| `album` | รูปจากเน็ตและจากเครื่อง และการอัปเดตตัวเอง |
| `money` | ดึงข้อมูลจากเน็ต |
| `weather` | ภาพเคลื่อนไหว ไล่สี svg และ `@media` |
| `notepad` | เปิดและบันทึกไฟล์ |
| `biglist` | รายชื่อ 100,000 แถว |
| `board` | เงา grid และ transition |
| `primes` | งานนานที่ยกเลิกได้ |
| `todo`, `photos`, `counter`, `list` | จดรายการ ดูรูป ตัวนับเลข และรายการ 1,000 แถว |

## คำสั่ง

| คำสั่ง | ทำอะไร |
|---|---|
| `recur new my-app` | สร้างแอปใหม่ |
| `recur dev my-app` | เปิดแอปและแสดงผลที่แก้ทันที ขั้นตอนนี้ไม่ใช้ Rust |
| `recur check my-app` | ตรวจโค้ดอย่างเดียว |
| `recur run my-app` | build แล้วเปิด |
| `recur build my-app` | สร้างโปรแกรมใน `my-app/dist/` |
| `recur installer my-app` | สร้างตัวติดตั้ง Windows ใน `my-app/dist/` |
| `recur key C:\keys\my-app.key` | สร้างกุญแจสำหรับเซ็นไฟล์อัปเดต |
| `recur update my-app --key ...` | สร้างตัวติดตั้งกับไฟล์อัปเดตที่เซ็นแล้ว |
| `recur version` | ดูว่าเป็น Recur รุ่นไหน |

## ประสิทธิภาพ

### เทียบกับ Tauri

แอปเดียวกันจากไฟล์ `.tsx` และ `.css` ชุดเดียวกัน วัดด้วย Recur v0.4 บน Windows 11 เครื่องเดียว 3 รอบ ใช้ค่ากลาง

<img src="docs/brand/performance.th.svg" alt="แรม เวลาเปิด เวลา CPU และเวลาตอบสนองของ Recur กับ Tauri ใน 3 แอป ตัวเลขอยู่ในตารางด้านล่าง" width="100%">

<details>
<summary>ตัวเลขแบบตาราง พร้อมจำนวนโปรเซสและขนาดโปรแกรม</summary>

ในแต่ละช่องคือ **Recur** / Tauri

| | ตัวนับเลข | รายการ 1,000 แถว | กระดานงาน |
|---|---|---|---|
| แรมเปิดเฉย ๆ (MB) | **3.1** / 71.2 | **7.6** / 94.4 | **4.9** / 72.6 |
| แรมหลังทำงาน (MB) | **3.2** / 75.7 | **8.6** / 122.5 | **5.3** / 90.1 |
| เห็นภาพแรก (ms) | **115** / 666 | **197** / 681 | **134** / 680 |
| กดแล้วภาพเปลี่ยน (ms) | **28** / 33 | **29** / 34 | ไม่ได้วัด |
| เวลา CPU ตอนทำงาน (ms) | **328** / 1,359 | **1,000** / 1,328 | **1,469** / 2,641 |
| จำนวนโปรเซส | **1** / 7 | **1** / 7 | **1** / 7 |
| ขนาดโปรแกรม (MB) | **2.7** / 3.4 | **2.7** / 3.4 | **2.7** / 3.4 |

</details>

เวลาตอบเมื่อกดเกือบเท่ากัน ต่างราว 5 ms โปรแกรม Tauri ในชุดนี้ build ด้วย mingw ไม่ใช่ MSVC และเวลา CPU ของ Tauri อาจรวมช่วงเริ่มต้นของ WebView2 วิธีวัด ข้อจำกัด และเรื่องที่ Tauri ทำได้ดีกว่า อยู่ใน [tests/compare/README.md](tests/compare/README.md)

### ผลของ v0.9

| | Windows 11 24H2 (เครื่องเดียว รอบเดียว) | Linux |
|---|---|---|
| ตัวตรวจอัตโนมัติ | ผ่าน 85 จาก 85 ข้อ | ใช้ชุดทดสอบใน `tests/` |
| แรมของรายชื่อ 100,000 แถว | 22.2 MB | ดูใน [docs/th/MEMORY.md](docs/th/MEMORY.md) |
| CPU ของแอปอากาศซึ่งขยับตลอด เทียบกับ v0.8 | 143.0 เหลือ 57.3 ms ต่อวินาทีของหนึ่งคอร์ | 40 ถึง 43 เหลือ 23 ms ต่อวินาทีของหนึ่งคอร์ |
| CPU เมื่อไม่มีอะไรขยับ | 0 | 0 |

ตารางเต็ม ผลดิบ และเรื่องที่ยังเป็นการอนุมาน อยู่ใน [docs/th/MEMORY.md](docs/th/MEMORY.md)

## ระบบที่รองรับ

<img src="docs/brand/platforms.th.svg" alt="Recur บน Windows 11 24H2 และ Ubuntu 24.04 (ทดสอบแล้ว) Windows และ Linux รุ่นอื่น กับ macOS (น่าจะใช้ได้ ยังไม่ได้ลองด้วยมือ)" width="100%">

<details>
<summary>แบบตาราง</summary>

| ระบบ | สถานะ |
|---|---|
| Windows 11 24H2 x64 | ทดสอบแล้วบนเครื่องจริงหนึ่งเครื่อง |
| Ubuntu 24.04 x64 (X11) | ทดสอบแล้วบนจอจำลอง |
| Windows 10 และ Windows 11 รุ่นอื่น x64 | คาดว่าใช้ได้ ยังไม่ได้ทดสอบ |
| Linux รุ่นอื่น x64 (X11 หรือ XWayland) | คาดว่าใช้ได้ ยังไม่ได้ทดสอบ |
| macOS | คาดว่าใช้ได้ เทสต์อัตโนมัติผ่านบน Mac แต่ยังไม่มีใครลองแอปด้วยมือ |

</details>

บน Windows ยังไม่มีคนยืนยันด้วยมือเรื่องการเปิดและบันทึกไฟล์ข้อความ การเลื่อนรายชื่อ 100,000 แถว emoji และ Narrator รายการอยู่ใน [tests/windows/README.txt](tests/windows/README.txt) ข้อ ค ส่วนหลักฐานของแต่ละระบบอยู่ใน [docs/th/SUPPORT.md](docs/th/SUPPORT.md)

## ความปลอดภัย

**กันได้ และมีชุดทดสอบ**

- โค้ดหน้าจอเรียกคำสั่งที่ไม่ได้ประกาศ
- ชื่อไฟล์ที่พยายามออกนอกโฟลเดอร์: `..`, ที่อยู่เต็ม, ไดรฟ์, ชื่ออุปกรณ์ Windows และลิงก์
- ไฟล์หรือข้อมูลที่ใหญ่หรือซ้อนลึกผิดปกติ
- การต่อไปยังเซิร์ฟเวอร์ที่ไม่ได้ประกาศ รวมทั้งเมื่อเซิร์ฟเวอร์ส่งต่อไปที่อื่น และเซิร์ฟเวอร์ที่ใบรับรองใช้ไม่ได้
- รูปที่ทำมาโจมตีตัวอ่านรูป คลี่ในโปรแกรมแยกที่มีเพดานแรมและเวลา ล้มแล้วแอปไม่ล้มตาม
- ไฟล์อัปเดตที่ไม่ได้มาจากผู้ทำแอป เสีย หรือเป็นรุ่นเก่า
- การแตะไฟล์ของผู้ใช้ที่ไม่ได้เลือก รวมทั้งไฟล์ที่เลือกแล้วถูกสลับเป็นลิงก์ไปที่อื่น

**กันไม่ได้**

- โค้ด Rust ใน `native/` ของแอปเอง และ crate ที่มันใช้ ซึ่งทำได้ทุกอย่างที่โปรแกรมทั่วไปทำได้
- โปรแกรมอื่นที่รันด้วยบัญชีเดียวกัน และเข้ามาแก้โฟลเดอร์ของแอปในจังหวะเดียวกัน
- กุญแจลับของผู้ทำแอปหลุด หรือเซิร์ฟเวอร์ซ่อนรุ่นใหม่ไว้ (ดู [docs/th/UPDATE.md](docs/th/UPDATE.md))
- บน Windows ถ้าตัวอ่านรูปมีช่องโหว่จริง โปรแกรมแยกนั้นยังอ่านไฟล์หรือต่อเน็ตได้ แต่เขียนไฟล์ของคุณไม่ได้
- hard link ที่มีคนเอามาวางไว้ในโฟลเดอร์ของแอป (อ่านได้ แต่การบันทึกไม่แก้ไฟล์ต้นทาง)

### ข้อมูลของแอป

| ระบบ | โฟลเดอร์ |
|---|---|
| Windows | `%LOCALAPPDATA%\<id ของแอป>` เช่น `C:\Users\คุณ\AppData\Local\recur-todo` |
| Linux | `~/.local/share/<id ของแอป>` หรือใน `$XDG_DATA_HOME` ถ้าตั้งไว้ |

ข้างในมี `files` (ข้อมูล), `logs` (บันทึกปัญหา) และ `lock`

**ลบข้อมูล:** ปิดแอปแล้วลบโฟลเดอร์นั้นทั้งโฟลเดอร์ หรือติ๊กช่องลบข้อมูลตอนถอนการติดตั้ง ถ้าไม่ติ๊ก ข้อมูลยังอยู่

ข้อมูลเก็บเป็นข้อความธรรมดา ไม่ได้เข้ารหัส โปรแกรมอื่นที่รันด้วยบัญชีของคุณอ่านได้ จึงไม่ควรเก็บรหัสผ่าน

## เอกสาร

**เว็บ: <https://mifuyuu.github.io/Recur/th/>** มีบทเรียน 5 ตอน พาทำแอปตั้งแต่หน้าต่างว่าง ๆ จนได้ตัวติดตั้ง

เนื้อหาชุดเดียวกันอยู่ใน `docs/th/` ส่วนฉบับอังกฤษอยู่ใน `docs/` ถ้าจะเปิดเว็บในเครื่อง ให้รัน `npm install` และ `npm run dev` ในโฟลเดอร์ `docs/`

| เอกสาร | เนื้อหา |
|---|---|
| [LANGUAGE.md](docs/th/LANGUAGE.md) | TSX ที่ใช้ได้และยังใช้ไม่ได้ พร้อมลิงก์ไปทุกเรื่อง |
| [WINDOW.md](docs/th/WINDOW.md) | แถบหัวหน้าต่างที่วาดเอง |
| [INSTALLER.md](docs/th/INSTALLER.md) | ตัวติดตั้งและการเซ็นโปรแกรม |
| [UPDATE.md](docs/th/UPDATE.md) | การอัปเดตตัวเองและกุญแจ |
| [SUPPORT.md](docs/th/SUPPORT.md) | ระบบที่รองรับพร้อมหลักฐาน |
| [MEMORY.md](docs/th/MEMORY.md) | ผลวัดแรมและ CPU |
| [PLAN.md](docs/PLAN.md) | แผนและความคืบหน้า |

## โครงสร้าง repo

| ที่ | คืออะไร |
|---|---|
| `crates/recur-compiler` | ตัวแปล `.tsx` และ `.css` เป็น Rust |
| `crates/recur-runtime` | ส่วนที่ติดไปในแอป: state, จัดหน้า, ข้อความ, ช่องกรอก, รูป, ตัววาด, หน้าต่าง |
| `crates/recur-native` | ไฟล์ เน็ต สิทธิ์ คิว และ log แยกจากส่วนหน้าจอทั้งหมด |
| `crates/recur-live` | ส่วนของ `recur dev`: อ่านโค้ดที่แปลแล้วและทำตามโดยไม่ต้อง build ไม่ติดไปในแอป |
| `crates/recur-cli` | คำสั่ง `recur` รวมไอคอน เลขรุ่น และการเซ็น |
| `crates/recur-installer` | ตัวติดตั้งและตัวถอนที่ผู้ใช้เปิด |
| `crates/recur-measure` | ตัววัดแรม ตัวตรวจบน Windows และตัวเทียบกับ Tauri |
| `examples/` | บันทึกประจำวัน, อัลบั้มรูป, แลกเงิน, อากาศ, สมุดบันทึก, รายชื่อ 100,000 แถว, กระดานงาน, จดรายการ, นับจำนวนเฉพาะ, ดูรูป, ตัวนับเลข และรายการ 1,000 แถว |
| `tests/` | ชุดทดสอบ |
| `tests/compare/` | แอปเดียวกันใน Tauri และวิธีเทียบ |
| `tests/windows/` | รายการทดสอบบน Windows และที่วางโปรแกรมที่ build เอง (ไม่เก็บใน git) |

## ทดสอบ

```sh
cargo test                      # ทั้งหมดที่ไม่ต้องใช้หน้าจอ
cargo test -p recur-tests --features live   # แอปทดสอบชุดเดียวกัน แต่ทำงานแบบ recur dev
tests/types.sh                  # ตรวจชนิดสำหรับ editor กับแอปทุกตัว (ต้องมี Node.js)
tests/dev.sh RECUR              # recur dev กับหน้าต่างจริง (Linux)
tests/webkit/run.sh             # เทียบตำแหน่งกล่องและภาพกับ WebKit (Linux)
tests/memory.sh                 # วัดแรมซ้ำ (Linux)
tests/growth.sh                 # ใช้ซ้ำแล้วดูว่าแรมโตไหม (Linux)
tests/cpu.py โฟลเดอร์แอป           # CPU และเวลาวาดต่อภาพ ตอนนิ่งและตอนขยับ (Linux)
tests/latency/run.sh            # กดแล้วจอตอบเร็วแค่ไหน ระหว่างทำงานหนัก (Linux)
tests/screen-reader/run.sh      # อ่านแอปแบบโปรแกรมอ่านหน้าจอ (Linux)
tests/installer/build.sh OUT    # สร้างตัวติดตั้งทดสอบ แล้วลองใน Wine:
tests/installer/wine.py OUT
tests/installer/album.sh OUT    # สร้างชุดลองอัปเดตด้วยมือ กุญแจทำใหม่และทิ้งทุกครั้ง
tests/screen-reader/memory.sh   # วัดแรมตอนมีโปรแกรมขอข้อมูลอ่านหน้าจอ (Linux)
```

ตั้ง GitHub Actions ไว้ให้รัน `cargo test` ทั้งสองบรรทัดและตรวจชนิดบน Windows และ Ubuntu แล้ว (`.github/workflows/test.yml`)

<details>
<summary>แต่ละส่วนทดสอบอย่างไร</summary>

- ผลของโค้ดคำนวณ เทียบกับ Node.js
- ตำแหน่งและขนาดกล่อง เทียบกับ React ใน WebKit โดยใช้ไฟล์ชุดเดียวกัน ภาพเคลื่อนไหวเทียบโดยหยุดทั้งสองฝั่งที่เวลาเดียวกัน
- ไล่สีและ svg เทียบทีละจุดบนจอ
- การวาดเฉพาะส่วนที่ขยับ ต้องได้ภาพเดียวกับการวาดทั้งหน้าทุกจุด (`tests/tests/moves.rs`)
- เน็ต ทดสอบกับเซิร์ฟเวอร์จำลองในเครื่อง ไม่ต้องต่ออินเทอร์เน็ต ทั้งใบรับรองปลอม การส่งต่อ คำตอบใหญ่เกิน และสายหลุด (`crates/recur-native/tests/net.rs`)
- รูปจากข้างนอก ทดสอบกับเซิร์ฟเวอร์จำลอง สีทุกชนิดไฟล์ การส่งต่อ การเก็บและลบ และไฟล์ที่ทำให้เสียแบบสุ่ม 240 แบบ (`tests/tests/outside.rs`)
- ไฟล์อัปเดต เปลี่ยนทีละบิตทุกไบต์แล้วต้องถูกปฏิเสธ (`crates/recur-native/src/update.rs`) การติดตั้งจริงและการถูกปิดกลางคันลองใน Wine
- `recur dev` ทดสอบด้วยโค้ดที่ตั้งใจทำให้เสีย 4,000 แบบ ต้องไม่ล้ม (`crates/recur-live/tests`)
- ไฟล์ สิทธิ์ ไฟล์ที่ผู้ใช้เลือก และคิว ทดสอบแบบคนพยายามเจาะ รวมทั้งฆ่าโปรแกรมระหว่างบันทึก 60 ครั้ง (`crates/recur-native/tests`)
- ดิสก์เต็ม ต้องมีดิสก์เล็ก ๆ ให้ลอง: `RECUR_SMALL_DISK=<โฟลเดอร์> cargo test -p recur-native -- --ignored full`
- โค้ด async ชุดเดียวกันรันใน Node.js แล้วต้องได้ผลตรงกัน (`tests/tests/waiting.rs`)
- แถบหัวหน้าต่างที่แอปวาดเอง ลาก ปรับขนาดทุกด้าน และปิดด้วยเมาส์จริงบน Linux (`tests/tests/window.rs`) และถามหน้าต่างทีละจุดใน Wine ที่จอ 100% และ 150%
- การกด พิมพ์ไทย คัดลอก วาง และเลื่อนในหน้าต่างจริง เทียบภาพทีละพิกเซล (`tests/tests/window.rs`)

</details>

### ตรวจและวัดแรมบน Windows

ใน repo นี้ไม่มีไฟล์ `.exe` ต้อง build เอง ตัวตรวจและตัววัดสร้างด้วย `tests/installer/build.sh tests/windows` บน Linux ที่มี mingw-w64

1. เปิดโฟลเดอร์ `tests/windows/` บน Windows
2. ดับเบิลคลิก `recur-check.exe` แล้วกด Enter
3. รอราว 5 นาที ผลอยู่ใน `results-check.txt`

ถ้าอยากวัดแรมหลังลองใช้ด้วย ให้เปิด `recur-measure.exe` แทน

ตัวตรวจครบทุกข้อต้องมีแอปตัวอย่างที่ build แล้วใน `tests/windows/` และ `recur.exe` กับโฟลเดอร์ `my-app` ใน `tests/windows/live/` ด้วย

## สัญญาอนุญาต

Recur ใช้สัญญาอนุญาต [MIT](LICENSE-MIT) หรือ [Apache 2.0](LICENSE-APACHE) เลือกแบบใดแบบหนึ่งได้ตามต้องการ ใช้ทำแอปขายหรือแอปที่ไม่เปิดโค้ดได้

แอปทุกตัวที่ build มีบางส่วนของ Recur ติดไปด้วย เวลาแจกแอปจึงต้องแนบข้อความของสัญญาที่เลือก

### ของคนอื่นที่ใช้

- ตัวติดตั้งใช้ `lzma-rust2` (Apache 2.0) แตกไฟล์
- ฟอนต์ Sarabun, IBM Plex Sans Thai และสัญลักษณ์จาก Noto ใช้สัญญาอนุญาต SIL OFL 1.1
- รายการคำไทยจาก ICU ใช้สัญญาอนุญาต Unicode
- บน Linux แอปที่ต่อเน็ตมี `ureq` (MIT หรือ Apache 2.0) `rustls` (Apache 2.0, ISC หรือ MIT) และ `ring` (Apache 2.0 กับ ISC) บน Windows ใช้ WinHTTP ของระบบแทน
- แอปที่เปิดรูปจากข้างนอกมี `image-webp` (MIT หรือ Apache 2.0) และแอปที่อัปเดตตัวเองมี `ed25519-dalek` กับ `curve25519-dalek` (BSD 3 ข้อ) และ `sha2` (MIT หรือ Apache 2.0) ถ้าแจกแอปแบบหลัง ให้แนบ [docs/LICENSES-update.txt](docs/LICENSES-update.txt)
- รูปตัวอย่างจากเว็บในแอปอัลบั้มมาจาก Lorem Picsum (picsum.photos) โหลดตอนกดเท่านั้น ไม่มีรูปของเขาติดมาในชุดนี้
- อัตราแลกเปลี่ยนในแอปตัวอย่างมาจาก Frankfurter ซึ่งไม่ต้องสมัครและไม่ต้องมีรหัส
- ไลบรารี Rust จาก crates.io ใช้สัญญาอนุญาตแบบเปิด (เช่น MIT, Apache 2.0, MPL 2.0, Zlib) รายชื่ออยู่ใน `Cargo.lock`
- ฝั่ง Tauri ใน `windows/compare` ของ v0.4 มี React และ Tauri (MIT หรือ Apache 2.0) กับ `WebView2Loader.dll` ของ Microsoft (ข้อความเต็มใน `tests/compare/LICENSE-WebView2Loader.txt`)

ข้อความเต็มของฟอนต์และคำไทยอยู่ใน `crates/recur-runtime/assets/`

---

<p align="center">
  สร้างด้วย ❤️ เพื่อคนที่อยากได้แอปเล็กและเร็ว
</p>
