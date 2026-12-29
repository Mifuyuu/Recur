# 3. แสดงเป็นรายการ

ตอนนี้จะเก็บรายจ่ายทีละรายการ แสดงเป็นแถว และลบได้

![แอปที่มีสามรายการ รวม 128 บาท](./3.png)

แทนที่ทั้งไฟล์ `src/App.tsx`

```tsx
import { useState } from "recur";
import "./app.css";

type Item = { id: number; name: string; price: number };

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

  const amount = Number(price);
  const ready = name.trim() !== "" && amount > 0;

  let total = 0;
  for (const item of items) {
    total += item.price;
  }

  function add() {
    if (!ready) return;
    setItems([...items, { id: Date.now(), name: name.trim(), price: amount }]);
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
      <div className="list">
        {items.length === 0 && <p className="empty">ยังไม่มีรายการ พิมพ์ข้างบนแล้วกด Enter</p>}
        {items.map((item) => (
          <Row key={item.id} item={item} onRemove={() => setItems(items.filter((x) => x.id !== item.id))} />
        ))}
      </div>
    </div>
  );
}
```

เติมท้ายไฟล์ `src/app.css`

```css
.list {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
}

.row {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 0;
  border-bottom: 1px solid #d9e0f2;
}

.name {
  flex: 1;
}

.row button {
  padding: 4px 10px;
  border: 1px solid #c3cde6;
  border-radius: 6px;
  background: white;
  color: #101a33;
}

.empty {
  color: #5b678a;
}
```

## บอกชนิดของข้อมูล

```tsx
type Item = { id: number; name: string; price: number };
```

ถ้าพิมพ์ `item.prise` ผิด ตัวแปลจะบอกทันที ไม่ต้องรอไปเจอตอนใช้จริง

## แยกแถวเป็นคอมโพเนนต์

`Row` รับข้อมูลผ่าน props และไม่ได้ลบเอง แต่เรียก `onRemove` ให้ `App` ซึ่งเป็นเจ้าของรายการจัดการ

`key={item.id}` บอกว่าแถวไหนเป็นแถวไหน เมื่อลบแถวกลาง แถวอื่นจึงไม่สลับกัน

## สร้างรายการใหม่ ไม่แก้ของเดิม

```tsx
setItems([...items, newItem]);                   // เพิ่ม
setItems(items.filter((x) => x.id !== item.id)); // ลบ
```

แบบ `items.push(newItem)` ใช้ไม่ได้ ตัวแปลจะแจ้ง error

ลองปิดแอปแล้วเปิดใหม่ รายการหายหมด ตอนหน้าจะบันทึกลงไฟล์
