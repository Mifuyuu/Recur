# 2. รับสิ่งที่พิมพ์

ตอนนี้จะให้แอปอ่านช่องกรอก และรวมยอดเมื่อกดเพิ่ม

![แอปที่พิมพ์กาแฟ 45 ค้างไว้ และหัวข้อบอกยอด 50 บาท](./2.png)

แทนที่ทั้งไฟล์ `src/App.tsx`

```tsx
import { useState } from "recur";
import "./app.css";

export default function App() {
  const [name, setName] = useState("");
  const [price, setPrice] = useState("");
  const [total, setTotal] = useState(0);

  const amount = Number(price);
  const ready = name.trim() !== "" && amount > 0;

  function add() {
    if (!ready) return;
    setTotal(total + amount);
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
    </div>
  );
}
```

เติมท้ายไฟล์ `src/app.css`

```css
.add button:disabled {
  background: #a9b6d8;
}
```

## useState คือความจำของหน้าจอ

```tsx
const [name, setName] = useState("");
```

`name` คือค่าตอนนี้ `setName` ใช้เปลี่ยนค่า เมื่อค่าเปลี่ยน Recur วาดหน้าจอใหม่ให้เอง

ช่องกรอกผูกกับค่านี้สองทาง คือ `value={name}` แสดงค่า และ `onChange` เก็บสิ่งที่พิมพ์กลับเข้าไป เราจึงล้างช่องได้ด้วย `setName("")`

## ฟอร์มและปุ่ม Enter

`onSubmit` ทำงานทั้งตอนกดปุ่มและตอนกด Enter ในช่อง จึงไม่ต้องเขียนสองที่

`Number(price)` แปลงข้อความเป็นตัวเลข ถ้าพิมพ์สิ่งที่ไม่ใช่ตัวเลข จะได้ `NaN` ซึ่งไม่มากกว่า 0 ปุ่มจึงกดไม่ได้

ตอนนี้แอปรู้แค่ยอดรวม ตอนหน้าจะเก็บทีละรายการ
