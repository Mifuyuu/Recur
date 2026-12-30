# วันที่และเวลา

`Date` ใช้เหมือนใน JavaScript ตามเขตเวลาของเครื่องผู้ใช้

```tsx
import { useEffect, useState } from "recur";

const two = (n: number) => String(n).padStart(2, "0");
const months = ["ม.ค.", "ก.พ.", "มี.ค.", "เม.ย.", "พ.ค.", "มิ.ย.", "ก.ค.", "ส.ค.", "ก.ย.", "ต.ค.", "พ.ย.", "ธ.ค."];

function show(d: Date): string {
  return `${d.getDate()} ${months[d.getMonth()] ?? ""} ${d.getFullYear() + 543} ${two(d.getHours())}:${two(d.getMinutes())}`;
}

export default function App() {
  const [now, setNow] = useState(new Date());

  useEffect(() => {
    const timer = setInterval(() => setNow(new Date()), 1000);
    return () => clearInterval(timer);
  }, []);

  const tomorrow = new Date(now);
  tomorrow.setDate(tomorrow.getDate() + 1);

  return <p>{show(now)} พรุ่งนี้: {show(tomorrow)}</p>;
}
```

ตัวอย่างนี้แสดงปี พ.ศ. ด้วยการบวก 543

| วิธีสร้าง | ได้อะไร |
|---|---|
| `new Date()` | ตอนนี้ |
| `new Date(2026, 11, 31, 18, 30)` | เวลาตามเครื่องผู้ใช้ เดือนนับจาก 0 ดังนั้น 11 คือธันวาคม |
| `new Date("2026-12-31T18:30")` | แบบเดียวกัน จากข้อความ |
| `new Date("2026-12-31")` | มีแค่วันที่จะเป็นเที่ยงคืน **ของ UTC** เหมือนใน JavaScript ถ้าต้องการเที่ยงคืนตามเครื่องผู้ใช้ ให้เขียน `new Date(2026, 11, 31)` |
| `new Date(date)` | สำเนา ไว้แก้โดยไม่กระทบตัวเดิม |

- **อ่านค่า:** `getFullYear getMonth getDate getDay getHours getMinutes getSeconds getMilliseconds getTime` แบบ UTC ใช้ `getUTC...` และมี `getTimezoneOffset`
- **แก้ค่า:** `setFullYear setMonth setDate setHours setMinutes setSeconds setMilliseconds setTime` วันที่เกินสิ้นเดือนจะนับต่อไปในเดือนถัดไป
- **เทียบกัน:** ใช้ `<`, `<=`, `>` และ `>=` ระหว่างวันที่ได้ ถ้าต้องการระยะห่างหรือดูว่าเท่ากันไหม ให้ใช้ `a.getTime()` กับ `b.getTime()`

## การบันทึก

JSON ไม่มีชนิดวันที่ ให้บันทึก `date.toISOString()` หรือ `date.getTime()` แล้วสร้างใหม่ด้วย `new Date(...)` ตอนอ่าน

## ข้อความที่ไม่ใช่วันที่

- ข้อความจากผู้ใช้หรือเซิร์ฟเวอร์ต้องเป็นแบบ `2026-12-31`, `2026-12-31T18:30`, `2026-12-31T18:30:05Z` หรือ `2026-12-31T18:30:05+07:00` แบบอื่นแต่ละเบราว์เซอร์อ่านไม่เหมือนกัน Recur จึงไม่เดาให้
- ข้อความแบบอื่นจะได้วันที่ว่าง ตรวจด้วย `Number.isNaN(date.getTime())`
- `toISOString()` ของวันที่ว่างได้ `"Invalid Date"` ส่วนใน JavaScript จะเกิด error

**ยังไม่มี:** `toLocaleDateString`, `toLocaleTimeString`, `Intl`, `Date.parse`, `Date.UTC` และ `setUTC...` ให้ต่อข้อความเองตามตัวอย่าง
