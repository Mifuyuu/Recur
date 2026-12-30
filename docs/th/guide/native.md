# งานหนักด้วย Rust

งานที่คำนวณนานจนจอค้าง ให้เขียนเป็นคำสั่ง Rust แล้วเรียกจาก TypeScript

เขียนตัวงานด้วย Rust ในไฟล์ `native/mod.rs` ข้าง ๆ `src` แล้วประกาศชนิดใน TypeScript

```ts
import { command } from "recur";

// ข้อมูลเข้า, ผล, event (ไม่มีก็ได้)
export const countWords = command<{ text: string }, { words: number }, number>("words.count");
```

```rust
use super::commands::*;

pub fn words_count(input: WordsCountInput, job: &Job<WordsCountEvent>) -> Result<WordsCountOutput, Failure> {
    let mut words = 0;
    for (i, _) in input.text.split_whitespace().enumerate() {
        job.check()?;             // หยุดถ้าถูกยกเลิก
        job.latest(i as f64)?;    // บอกความคืบหน้า
        words += 1;
    }
    Ok(WordsCountOutput { words: words as f64 })
}
```

```tsx
const task = startTask(countWords, { text }, {
  onEvent: (n) => setProgress(n),
  onDone: (r) => setWords(r.words),
  onError: (e) => setProblem(e.message),
});
task.cancel();
```

- สิทธิ์ใน `recur.json` คือ `"command:words.count"` ต้องเขียนชื่อเต็ม ไม่มี `*`
- Recur สร้างชนิดฝั่ง Rust จากชนิดใน TypeScript ถ้าสองฝั่งไม่ตรงกัน build ไม่ผ่าน
- เก็บงานไว้ใน state ได้ด้วย `useState<Task>(noTask)`
- ทุกงานจบด้วย `onDone` หรือ `onError` อย่างใดอย่างหนึ่ง ครั้งเดียว
- หลัง `cancel()` จะไม่มี event หรือ `onDone` อีก และ `onError` ได้ `cancelled` เมื่องานหยุดจริง
- งานหยุดได้เมื่อเรียก `job.check()`, `job.send()` หรือ `job.latest()` งานที่ไม่เรียกเลยจะทำต่อจนจบ แต่ผลถูกทิ้ง
- `job.send(x)` ส่งครบทุกตัวตามลำดับ `job.latest(x)` ส่งเฉพาะตัวล่าสุด เหมาะกับแถบความคืบหน้า
- ถ้าโค้ด Rust panic งานนั้นได้ `crashed` แอปไม่ปิด

**สิทธิ์คุมว่าหน้าจอเรียกคำสั่งไหนได้ ไม่ได้คุมว่าโค้ด Rust ของคุณทำอะไร** โค้ดใน `native/` ทำได้ทุกอย่างที่โปรแกรมทั่วไปทำได้ จึงควรตรวจข้อมูลเข้าเองเสมอ

## Crate

โค้ด Rust ของคุณใช้ crate จาก crates.io, git หรือโฟลเดอร์ในเครื่องได้ เช่น ฐานข้อมูล เสียง หรือ PDF ให้เขียนรายชื่อไว้ใน `native/Cargo.toml` ข้าง `native/mod.rs`:

```toml
[dependencies]
rusqlite = { version = "0.32", features = ["bundled"] }
my-helper = { path = "../my-helper" }
```

**crate ทำได้ทุกอย่างเหมือนโค้ด Rust ของคุณเอง สิทธิ์ใน `recur.json` ไม่ได้จำกัดมัน** มันทำงานด้วยสิทธิ์เต็มบนเครื่องของคนที่เปิดแอป และบางส่วนทำงานบนเครื่องของคุณตั้งแต่ตอน build จึงควรเพิ่มเฉพาะ crate ที่ไว้ใจ

- เรียก crate ด้วยชื่อใน `native/mod.rs` เช่น `rusqlite::Connection`
- `path` เริ่มจากโฟลเดอร์ `native`
- build ครั้งแรกหลังเพิ่ม crate ต้องต่ออินเทอร์เน็ตเพื่อดาวน์โหลด ครั้งต่อไปไม่ต้อง
- `recur build` เขียนเวอร์ชันที่ใช้จริงลงใน `native/Cargo.lock` ให้เก็บไฟล์นี้ไว้กับโค้ด ทุก build หลังจากนั้นจะใช้เวอร์ชันเดิม ทั้งหลัง `recur clean` และบนเครื่องอื่น
- ส่วนของ Recur เองใช้เวอร์ชันที่ Recur ทดสอบมาแล้ว ยกเว้นเมื่อ crate ของคุณต้องใช้ crate ตัวเดียวกันในเวอร์ชันอื่น ถ้าเปลี่ยนไปใช้ Recur เวอร์ชันอื่น build ครั้งถัดไปจะใช้เวอร์ชันของ Recur ตัวนั้น และแก้ `native/Cargo.lock` ให้
- ถ้าต้องการ crate เวอร์ชันใหม่กว่า ให้ลบ `native/Cargo.lock` แล้ว build ใหม่
- `native/Cargo.toml` มี `[dependencies]`, `[target.'cfg(...)'.dependencies]` และ `[patch.crates-io]` ได้ ส่วนอื่น เช่น `[features]`, `[build-dependencies]` และ `[profile]` จะเป็น error ส่วน `[package]` และ `[lib]` ใส่ไว้ให้ editor ได้ แต่ไม่มีผลใน Recur
- Recur เพิ่ม `recur-runtime` ให้เอง ไม่ต้องใส่
- บาง crate ต้องมีมากกว่า Rust เช่น `rusqlite` แบบ `bundled` ต้องมีตัวแปลภาษา C
