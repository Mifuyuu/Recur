# Calendar

แสดงหนึ่งเดือน และให้ `Date` แก่แอปของคุณ

<Example name="calendar" :height="330">

<<< ./examples/calendar.tsx

</Example>

| Prop | คืออะไร |
|---|---|
| `value`, `onChange` | วันที่เลือกอยู่ หรือ `null` |
| `least`, `most` | วันแรกและวันสุดท้ายที่เลือกได้ |
| `names` | `months` และ `days` ในภาษาอื่น วันเริ่มจากวันอาทิตย์ |

- ปุ่มลูกศรเลื่อนทีละวัน Page Up กับ Page Down เลื่อนทีละเดือน
- **ยังไม่ได้:** เลือกเป็นช่วงวัน และปีพุทธศักราช
