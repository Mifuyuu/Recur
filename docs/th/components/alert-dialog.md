# Alert dialog

ถามก่อนทำเรื่องสำคัญ ต้องตอบก่อน คลิกข้างกล่องจึงไม่ปิด

<Example name="alert-dialog" :height="300">

<<< ./examples/alert-dialog.tsx

</Example>

| Prop | คืออะไร |
|---|---|
| `open`, `onClose` | เห็นอยู่หรือไม่ และที่ที่ตั้งเป็น `false` |
| `title`, `text` | คำถาม และจะเกิดอะไรขึ้น |
| `action`, `onAction` | ปุ่มที่ลงมือทำ และสิ่งที่ทำ |
| `cancel` | อีกปุ่มหนึ่ง ถ้าไม่ใส่จะเป็น `Cancel` |
| `bad` | สำหรับคำตอบที่ลบของ จะมีเครื่องหมายเตือนหน้าหัวข้อ |
