# 4. บันทึกลงไฟล์

ตอนนี้จะให้รายการยังอยู่หลังปิดแอป

## ขอสิทธิ์

แอป Recur ทำอะไรกับเครื่องไม่ได้เลยจนกว่าจะขอ เปิด `recur.json` แล้วเพิ่ม `id` กับ `permissions`

```json
{
  "title": "รายจ่าย",
  "width": 420,
  "height": 400,
  "id": "expenses",
  "permissions": ["files:read", "files:write"]
}
```

`id` เป็นชื่อโฟลเดอร์เก็บข้อมูล แอปอ่านและเขียนได้เฉพาะในโฟลเดอร์นี้ ไม่เห็นไฟล์อื่นในเครื่อง

## อ่านและเขียน

แทนที่ทั้งไฟล์ `src/App.tsx`

```tsx
import { loadData, saveData, useEffect, useState } from "recur";
import "./app.css";

type Item = { id: number; name: string; price: number };

const FILE = "expenses.json";

function Row({ item, onRemove }: { item: Item; onRemove: () => void }) {
  return (
    <div className="row">
      <span className="name">{item.name}</span>
      <span>{item.price} บาท</span>
      <button aria-label={`ลบ ${item.name}`} onClick={onRemove}>ลบ</button>
    </div>
  );
}

export default function App() {
  const [items, setItems] = useState<Item[]>([]);
  const [name, setName] = useState("");
  const [price, setPrice] = useState("");
  const [problem, setProblem] = useState("");

  useEffect(() => {
    async function load() {
      try {
        setItems(await loadData<Item[]>(FILE));
      } catch (e) {
        if (e.code !== "not_found") setProblem(e.message);
      }
    }
    load();
  }, []);

  async function change(next: Item[]) {
    setItems(next);
    try {
      await saveData(FILE, next);
      setProblem("");
    } catch (e) {
      setProblem(e.message);
    }
  }

  const amount = Number(price);
  const ready = name.trim() !== "" && amount > 0;

  let total = 0;
  for (const item of items) {
    total += item.price;
  }

  function add() {
    if (!ready) return;
    change([...items, { id: Date.now(), name: name.trim(), price: amount }]);
    setName("");
    setPrice("");
  }

  return (
    <div className="app">
      <h1>รายจ่ายวันนี้ {total} บาท</h1>
      <form className="add" onSubmit={(e) => { e.preventDefault(); add(); }}>
        <input placeholder="ซื้ออะไร" value={name} onChange={(e) => setName(e.target.value)} autoFocus />
        <input placeholder="กี่บาท" value={price} onChange={(e) => setPrice(e.target.value)} />
        <button disabled={!ready}>เพิ่ม</button>
      </form>
      {problem && <p className="problem">{problem}</p>}
      <div className="list">
        {items.length === 0 && <p className="empty">ยังไม่มีรายการ พิมพ์ข้างบนแล้วกด Enter</p>}
        {items.map((item) => (
          <Row key={item.id} item={item} onRemove={() => change(items.filter((x) => x.id !== item.id))} />
        ))}
      </div>
    </div>
  );
}
```

เติมท้ายไฟล์ `src/app.css`

```css
.problem {
  margin: 0;
  color: #b3261e;
}
```

ลองเพิ่มสองสามรายการ ปิดหน้าต่าง แล้วเปิดใหม่ด้วย `recur dev expenses` รายการยังอยู่

## โค้ดนี้ทำอะไร

- **`useEffect(..., [])`** ทำงานครั้งเดียวตอนเปิดแอป เราใช้อ่านไฟล์
- **`await`** รอดิสก์โดยหน้าจอไม่ค้าง
- **`e.code !== "not_found"`** ครั้งแรกยังไม่มีไฟล์ ซึ่งไม่ใช่ปัญหา จึงไม่ต้องแสดงข้อความ
- **`change`** รวมการเปลี่ยนรายการกับการบันทึกไว้ที่เดียว ทั้งเพิ่มและลบจึงบันทึกเสมอ
- **`problem`** แสดงข้อความเมื่อบันทึกไม่ได้ เช่น ดิสก์เต็ม ผู้ใช้จะได้ไม่เข้าใจผิดว่าบันทึกแล้ว

[`e.code`](../reference/errors.md#รหัส-error) บอกว่าผิดพลาดเรื่องอะไร และมี `e.message` เป็นข้อความพร้อมแสดงให้ด้วย เป็นภาษาอังกฤษ

ข้อมูลของ `recur dev` แยกจากแอปที่ build แล้ว ลองผิดลองถูกได้โดยไม่กระทบข้อมูลจริง

อ่านเพิ่ม: [เก็บข้อมูลลงไฟล์](../guide/files.md) และ [async กับ await](../guide/async.md)
