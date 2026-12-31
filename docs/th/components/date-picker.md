# Date picker

ช่องสำหรับเลือกวัน กดแล้วเปิด [Calendar](calendar.md)

<Example name="date-picker" :height="420" :width="240" top>

<<< ./examples/date-picker.tsx

</Example>

| Prop | คืออะไร |
|---|---|
| `value`, `onChange` | วันที่เลือกอยู่ หรือ `null` |
| `label`, `placeholder` | คืออะไร และข้อความตอนยังไม่เลือกวัน |
| `format` | แปลงวันเป็นข้อความ ถ้าไม่ใส่จะเป็น `24 Dec 2026` |
| `least`, `most`, `names` | เหมือนใน [Calendar](calendar.md) |
