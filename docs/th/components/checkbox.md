# Checkbox และ Radio

<Soon />

Checkbox ใช้กับคำถามใช่หรือไม่ วางไว้ใน `<label className="ui-check">` พร้อมข้อความ คลิกที่ข้อความจะได้ผลด้วย

<Example name="checkbox">

<<< ./examples/checkbox.tsx

</Example>

## เลือกหนึ่งจากหลายข้อ

Radio ที่มี `name` เดียวกันอยู่กลุ่มเดียวกัน เลือกได้ทีละข้อ

<Example name="radio" :height="170">

<<< ./examples/radio.tsx

</Example>

## กดไม่ได้

<Example name="checkbox-disabled">

<<< ./examples/checkbox-disabled.tsx

</Example>

- กด Tab ไปถึงแล้วกด Space เพื่อเปลี่ยน
- สีของเครื่องหมายติ๊กมาจาก `--ui-main` และ `--ui-on-main` ดู[ใช้สีของคุณเอง](index.md#ใช้สีของคุณเอง)
