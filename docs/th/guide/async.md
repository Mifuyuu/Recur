# async และ await

ใช้ `await` รอไฟล์ เน็ต หรือเวลา โดยหน้าจอไม่ค้าง

```tsx
const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

async function open() {
  try {
    const [items, names] = await Promise.all([loadData<Item[]>("items.json"), listFiles()]);
    setItems(items);
  } catch (e) {
    setNote(e.message);
  } finally {
    setBusy(false);
  }
}
useEffect(() => { open(); }, []);
```

- **คำสั่งไฟล์ เน็ต และ native** ที่ไม่ใส่ `onDone` กับ `onError` คืน Promise จึงใช้ `await` ได้ แบบเดิมที่ใส่ `onDone` ยังใช้ได้เหมือนเดิม
- ใช้ `await` ได้ใน `const`, ในการคำนวณ, ใน `if`, ใน `for` / `while` / `switch`, ใน `return` และในค่าที่ส่งให้ฟังก์ชัน ลำดับการทำงานตรงกับ JavaScript
- `try` / `catch` / `finally`, `throw new Error("...")`, `new Promise`, `Promise.all`, `Promise.race`, `Promise.resolve`, `Promise.reject`, `.then()`, `.catch()` และ `.finally()` ใช้ได้
- `e` ใน `catch` มี `code`, `message` และ `status` ถ้ามาจาก `new Error` ช่อง `code` จะเป็น `"error"`
- ถ้าไม่มีใครรับข้อผิดพลาด ตัวแปลเตือนตอน build และแอปเขียนลง log ตอนใช้จริง
- จอไม่ค้างระหว่างรอ และ state ที่อ่านหลัง `await` เป็นค่าเดิมตอนกด เหมือน React
- ค่าที่ `.catch()` คืนนำไปใช้ต่อได้ถ้าเป็นชนิดเดียวกับ Promise เช่น `await loadList().catch(() => [])` ถ้าเป็นชนิดอื่น เช่น `null` ผลลัพธ์จะไม่มีค่า
- **ยังไม่ได้:** `Promise<never>`, `Promise.race` ของ Promise ที่ต่างชนิดกัน, `await` ใน `? :` กับ `&&`, `await` และ `return` ใน `finally`, และข้อมูลเสริมของคำสั่ง เช่น `info` ของไฟล์ (ใช้ `onDone` แทน) ตัวแปลบอกทุกแบบพร้อมวิธีแก้
