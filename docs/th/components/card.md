# Card

`ui-card` จัดกลุ่มสิ่งที่อยู่ด้วยกัน ของข้างในเรียงลงมาโดยเว้นระยะเท่ากัน แทบไม่ต้องเขียน CSS เอง

<Example name="card" :width="400" :height="220">

<<< ./examples/card.tsx

</Example>

## มีเส้นคั่น

`<hr />` วาดเส้นบาง ๆ ส่วน `ui-ends` วางข้อความไว้ปลายหนึ่ง และ[ป้าย](badge.md)ไว้อีกปลาย

<Example name="card-list" :width="340" :height="300">

<<< ./examples/card-list.tsx

</Example>

- วางหัวข้อกับข้อความใต้หัวข้อไว้ใน `<div>` เดียวกัน จะได้อยู่ชิดกัน
- การ์ดกว้างเท่าที่ที่วางอยู่ ถ้าจะเปลี่ยน ให้ตั้ง `width` หรือ `max-width` ใน class ของคุณเอง
