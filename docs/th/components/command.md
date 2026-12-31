# Command

ทุกอย่างที่แอปทำได้ รวมในรายการเดียวที่พิมพ์ค้นหาได้

<Example name="command" :height="380" :width="420">

<<< ./examples/command.tsx

</Example>

## ขึ้นมาทับหน้าจอ

`CommandDialog` คือสิ่งเดียวกันในกล่องโต้ตอบ หลายโปรแกรมเปิดด้วย Ctrl+K

<Example name="command-dialog" :height="300">

<<< ./examples/command-dialog.tsx

</Example>

| Prop | คืออะไร |
|---|---|
| `items` | เหมือนใน [Dropdown menu](dropdown-menu.md#entries) |
| `placeholder`, `empty` | ข้อความในช่อง และตอนไม่พบอะไร |
| `open`, `onClose` | เฉพาะ `CommandDialog` |
