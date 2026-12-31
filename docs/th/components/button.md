# Button

`<button>` ธรรมดาคือปุ่มหลัก หนึ่งหน้าจอควรมีปุ่มเดียว ไว้ทำสิ่งที่คนเปิดเข้ามาทำ ปุ่มอื่นใส่ class ที่เบากว่า

<Example name="button">

<<< ./examples/button.tsx

</Example>

| Class | ใช้เมื่อไร |
|---|---|
| ไม่ใส่ | สิ่งหลักที่ต้องทำ |
| `ui-outline` | สิ่งอื่นที่ทำได้ |
| `ui-plain` | ยกเลิก ปิด และอื่น ๆ แบบเดียวกัน |
| `ui-bad` | ลบของ หรือทำแล้วย้อนกลับไม่ได้ จะเข้มขึ้นตอนเมาส์ชี้ |
| `ui-link` | คำสั้น ๆ ในข้อความ |

## ขนาดเล็ก

ใส่ `ui-small` เพิ่มได้กับทุกแบบ เหมาะกับปุ่มในแถวและแถบเครื่องมือ

<Example name="button-small">

<<< ./examples/button-small.tsx

</Example>

## มีไอคอน

ใส่ `<svg>` ไว้หน้าข้อความ `currentColor` ทำให้ไอคอนสีเดียวกับข้อความ ดู[ไอคอน svg](../guide/icons.md)

<Example name="button-icon">

<<< ./examples/button-icon.tsx

</Example>

## กดไม่ได้

<Example name="button-disabled">

<<< ./examples/button-disabled.tsx

</Example>

- ใน `<form>` ปุ่มที่ไม่ใส่ `type` จะส่งฟอร์ม ปุ่มอื่นให้ใส่ `type="button"`
- กด Enter หรือ Space แทนการคลิกได้ และกด Tab เพื่อไปปุ่มถัดไป
- ปุ่มที่มีแต่ไอคอนต้องมี `aria-label` บอกว่าทำอะไร
