# Input

<Soon />

`<input>` และ `<textarea>` ได้หน้าตาเองโดยไม่ต้องใส่ class วางไว้ใน `ui-field` คู่กับ `<label>` คนใช้จะได้รู้เสมอว่าต้องพิมพ์อะไร

<Example name="input" :width="340" :height="170">

<<< ./examples/input.tsx

</Example>

`htmlFor` ของป้ายชื่อกับ `id` ของช่องต้องตรงกัน คลิกที่ป้ายชื่อแล้วจะไปที่ช่องนั้น

## หลายบรรทัด

<Example name="input-lines" :width="340" :height="220">

<<< ./examples/input-lines.tsx

</Example>

## ในฟอร์ม

กด Enter ในช่องจะส่งฟอร์ม เหมือนกดปุ่ม

<Example name="input-form" :width="340" :height="160">

<<< ./examples/input-form.tsx

</Example>

## กรอกไม่ได้

<Example name="input-disabled" :width="340">

<<< ./examples/input-disabled.tsx

</Example>

สิ่งที่ทำได้ในช่องกรอก เช่น เลิกทำ และคลิปบอร์ด อยู่ใน[ช่องกรอกข้อความ](../guide/fields.md)
