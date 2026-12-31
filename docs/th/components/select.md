# Select

สำหรับเลือกหนึ่งอย่างจากไม่กี่อย่าง ถ้าเกินราวสิบห้า ให้ใช้ [Combobox](combobox.md) ที่พิมพ์ค้นหาได้

<Example name="select" :height="290" :width="240" top>

<<< ./examples/select.tsx

</Example>

| Prop | คืออะไร |
|---|---|
| `value` | `value` ของตัวเลือกที่เลือกอยู่ หรือ `""` ถ้ายังไม่เลือก |
| `options` | แต่ละตัวมี `value` กับ `label` และมี `group` กับ `disabled` ได้ |
| `onChange` | ได้ `value` ใหม่ |
| `label` | คืออะไร สำหรับโปรแกรมอ่านหน้าจอ |
| `placeholder`, `disabled` | ข้อความตอนยังไม่เลือก และใช้ได้หรือไม่ |

- ปุ่มลูกศร Home และ End ใช้เลื่อน Enter ใช้เลือก และ Esc ปิดรายการ
- ตัวเลือกที่มี `group` เดียวกันจะมีหัวข้อ ให้วางไว้ติดกัน
