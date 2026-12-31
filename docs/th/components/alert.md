# Alert

บอกสิ่งสำคัญในหน้า และอยู่ตรงนั้นตลอด

<Example name="alert" :width="440">

<<< ./examples/alert.tsx

</Example>

| Prop | คืออะไร |
|---|---|
| `title`, `children` | เกิดอะไรขึ้น และต้องทำอะไร |
| `kind` | `good` `warn` หรือ `bad` แต่ละแบบมีเครื่องหมายของตัวเอง ยิ่งเข้มยิ่งด่วน |
| `icon` | `<svg>` หน้าข้อความ แทนเครื่องหมายของ `kind` |
