# มาจาก React

ถ้าเขียน React เป็นอยู่แล้ว คุณใช้ความรู้เดิมได้เกือบหมด หน้านี้บอกเฉพาะส่วนที่ต่าง

## เหมือนเดิม

- คอมโพเนนต์, props, `children`, `key`, `<>...</>` และการแสดงผลตามเงื่อนไข
- `useState`, `useEffect`, `useRef`, `useMemo`, `useCallback`, `useReducer`, `createContext` / `useContext` และ custom hook (`useXxx`) ทำงานตามลำดับเดียวกับ React
- ช่องกรอกแบบ `value` + `onChange` และแบบ `defaultValue`
- `async` / `await`, `try` / `catch` และ TypeScript ส่วนที่ใช้บ่อย
- Flexbox, Grid, `@media`, `transition` และ `@keyframes`

## เปลี่ยนตรงไหน

| ใน React | ใน Recur |
|---|---|
| `from "react"` | `from "recur"` |
| `fetch(url)` | [`fetchJson<T>(url)`](guide/network.md) และประกาศเซิร์ฟเวอร์ใน `recur.json` |
| `localStorage` | [`saveData` และ `loadData`](guide/files.md) |
| `style={{ color: "red" }}` | class ในไฟล์ `.css` |
| `<a>` | `<button>` |
| `<select>` | ปุ่มหลายปุ่ม หรือ [`showMenu`](guide/menus.md) |
| react-window | [`<VirtualList>`](guide/long-lists.md) ที่มีมาให้ |
| Web Worker | [คำสั่ง Rust](guide/native.md) |

## ตัวแปลเข้มกว่า

ตัวแปลตรวจชนิดทุกบรรทัด เพราะโค้ดกลายเป็นโปรแกรมจริง

- **props และ parameter ต้องบอกชนิด**
- **ค่าที่อาจไม่มีต้องเช็กก่อนใช้** เช่น `items.find(...)` อาจได้ `undefined` ดู [ค่าที่อาจไม่มี](LANGUAGE.md#ค่าที่อาจไม่มี-null-และ-undefined)
- **แก้ array หรือ object ในที่เดิมไม่ได้** `items.push(x)` เป็น error ให้เขียน `[...items, x]`
- **`{count && <A />}`** เป็น error เมื่อ `count` เป็นตัวเลข เพราะ React จะแสดงเลข 0 ให้เขียน `{count > 0 && <A />}`

## ยังไม่มี

- แพ็กเกจ npm ทุกตัว เพราะไม่มีตัวรัน JavaScript
- class component
- ใน custom hook: ตัวแปรชนิด (`useBox<T>`), `throw` และการคืนรายการที่มีหลายชนิดปนกันแบบ `[on, toggle] as const` ให้คืน `{ on, toggle }` แทน
- regular expression และ `toLocaleDateString` ดู [วันที่และเวลา](guide/dates.md)

รายการทั้งหมดอยู่ใน[ภาษาที่ใช้ได้](LANGUAGE.md) และ [CSS ที่ใช้ได้](reference/css.md)
