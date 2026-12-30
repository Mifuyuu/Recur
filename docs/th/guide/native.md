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

## ใช้ Rust crate จากภายนอก

ถ้าต้องการใช้ crate จาก crates.io, git หรือโฟลเดอร์ในเครื่อง (เช่น SQLite, เสียง, PDF, บีบอัดไฟล์) ให้สร้างไฟล์ `native/Cargo.toml` ไว้ข้าง `native/mod.rs`:

```toml
[dependencies]
rusqlite = { version = "0.32", features = ["bundled"] }
my-helper = { path = "../my-helper" }
```

- crate ที่ประกาศใต้ `[dependencies]`, `[target.'cfg(...)'.dependencies]` หรือ `[patch.crates-io]` จะถูกคอมไพล์รวมเข้าแอป และเรียกใช้ด้วย `use` ใน `native/mod.rs` (รวมถึงไฟล์ `.rs` อื่นใน `native/`) ได้ทันที
- `path` แบบสัมพัทธ์จะอ้างอิงจากโฟลเดอร์ `native/`
- ไม่ต้องประกาศ `recur-runtime` ใน `native/Cargo.toml` เพราะ Recur เพิ่มให้อัตโนมัติ
- ถ้าต้องการล็อกเวอร์ชัน crate ให้ตรงกันทุกเครื่อง สามารถวาง `native/Cargo.lock` ไว้ข้าง `native/Cargo.toml` ได้
- แอปที่ไม่มี `native/Cargo.toml` จะไม่มีภาระ build หรือแรมเพิ่มเลย

**สิทธิ์คุมว่าหน้าจอเรียกคำสั่งไหนได้ ไม่ได้คุมว่าโค้ด Rust ของคุณทำอะไร** โค้ดใน `native/` ทำได้ทุกอย่างที่โปรแกรมทั่วไปทำได้ จึงควรตรวจข้อมูลเข้าเองเสมอ
