# Combobox

เหมือน [Select](select.md) ที่มีช่องค้นหา สำหรับรายการยาว

<Example name="combobox" :height="350" :width="240" top>

<<< ./examples/combobox.tsx

</Example>

| Prop | คืออะไร |
|---|---|
| `value` | `value` ของตัวเลือกที่เลือกอยู่ หรือ `""` ถ้ายังไม่เลือก |
| `options` | แต่ละตัวมี `value` กับ `label` และมี `group` กับ `disabled` ได้ |
| `onChange` | ได้ `value` ใหม่ |
| `label` | คืออะไร สำหรับโปรแกรมอ่านหน้าจอ |
| `placeholder`, `disabled` | ข้อความตอนยังไม่เลือก และใช้ได้หรือไม่ |
| `search`, `empty` | ข้อความในช่องค้นหา และตอนไม่พบอะไร |
