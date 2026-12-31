# Toggle and Toggle group

ปุ่มที่กดค้างไว้ขณะบางอย่างเปิดอยู่ เหมือนในแถบเครื่องมือของโปรแกรมพิมพ์

<Example name="toggle">

<<< ./examples/toggle.tsx

</Example>

| Prop | คืออะไร |
|---|---|
| `on`, `onChange` | กดค้างอยู่หรือไม่ และสิ่งที่ทำเมื่อเปลี่ยน |
| `label` | ทำอะไร สำหรับโปรแกรมอ่านหน้าจอ |

## เลือกหนึ่งจากหลายปุ่ม {#one-of-several}

<Example name="toggle-group">

<<< ./examples/toggle-group.tsx

</Example>

| Prop | คืออะไร |
|---|---|
| `value`, `onChange` | ปุ่มที่กดอยู่ |
| `options` | `value` `label` และถ้าต้องการ `icon` ที่แสดงแทน |
| `label` | ใช้ทำอะไร |
