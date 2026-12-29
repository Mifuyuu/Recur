# 1. หน้าจอแรก

บทเรียนนี้พาทำแอปจดรายจ่าย ตั้งแต่หน้าจอว่าง ๆ จนได้ไฟล์ติดตั้งที่ส่งให้คนอื่นได้ มี 5 ตอน ทุกตอนมีโค้ดครบให้คัดลอก

ต้อง[ติดตั้ง Recur](../start.md#ติดตั้ง) ก่อน

![หน้าต่างแอปหลังจบตอนนี้ มีหัวข้อ ช่องกรอกสองช่อง และปุ่มเพิ่ม](./1.png)

## สร้างแอป

```sh
recur new expenses
recur dev expenses
```

ปล่อยหน้าต่างไว้ตลอดบทเรียน ทุกครั้งที่บันทึกไฟล์ หน้าต่างจะเปลี่ยนตาม

ตั้งชื่อและขนาดหน้าต่างใน `expenses/recur.json`

```json
{
  "title": "รายจ่าย",
  "width": 420,
  "height": 400
}
```

## เขียนหน้าจอ

แทนที่ทั้งไฟล์ `expenses/src/App.tsx`

```tsx
import "./app.css";

export default function App() {
  return (
    <div className="app">
      <h1>รายจ่ายวันนี้</h1>
      <form className="add">
        <input placeholder="ซื้ออะไร" />
        <input placeholder="กี่บาท" />
        <button>เพิ่ม</button>
      </form>
    </div>
  );
}
```

หน้าจอของ Recur คือฟังก์ชันที่ return แท็กคล้าย HTML เรียกว่าคอมโพเนนต์ ชื่อต้องขึ้นต้นด้วยตัวใหญ่ และใช้ `className` แทน `class`

## ใส่หน้าตา

แทนที่ทั้งไฟล์ `expenses/src/app.css`

```css
body {
  margin: 0;
  background: #f3f6fd;
  color: #101a33;
}

.app {
  display: flex;
  flex-direction: column;
  gap: 16px;
  height: 100vh;
  box-sizing: border-box;
  padding: 20px;
}

h1 {
  margin: 0;
  font-size: 24px;
}

.add {
  display: flex;
  gap: 8px;
}

.add input {
  flex: 1;
  min-width: 0;
  padding: 8px 10px;
  border: 1px solid #c3cde6;
  border-radius: 6px;
  background: white;
  font-size: 16px;
}

.add button {
  padding: 8px 16px;
  border: none;
  border-radius: 6px;
  background: #1f4bd8;
  color: white;
  font-size: 16px;
}

.add button:hover {
  background: #183cb0;
}
```

`height: 100vh` คือสูงเต็มหน้าต่าง ลองลากขอบหน้าต่างดู ช่องกรอกจะยืดตามเพราะ `flex: 1`

## ลองเขียนผิดดู

เปลี่ยน `<h1>` เป็น `<h9>` แล้วบันทึก แอปยังอยู่เหมือนเดิม แต่มีแถบแดงบอกบรรทัดที่ผิด แก้กลับแล้วแถบหายเอง

ตอนนี้กดเพิ่มแล้วยังไม่มีอะไรเกิดขึ้น ตอนหน้าเราจะทำให้แอปจำสิ่งที่พิมพ์
