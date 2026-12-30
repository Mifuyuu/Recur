# useRef

`useRef` เก็บค่าที่ไม่ต้องแสดงบนหน้าจอ หรือชี้ไปที่แท็กเพื่อสั่งมัน

```tsx
const field = useRef<HTMLInputElement>(null);
const round = useRef(0);

<input ref={field} />
<button onClick={() => { round.current += 1; field.current?.focus(); }}>กรอกใหม่</button>
```

- **เก็บค่า:** `useRef(0)` เปลี่ยน `.current` แล้วหน้าไม่วาดใหม่ เปลี่ยนได้ในปุ่ม ใน `useEffect` และในฟังก์ชัน async เปลี่ยนระหว่างวาดหน้าจอไม่ได้
- **ชี้ไปที่แท็ก:** `useRef<HTMLElement>(null)` ใช้ได้ 4 อย่าง คือ `focus()`, `blur()`, `select()` และ `scrollIntoView()` เขียน `?.` แบบ React ถ้าตอนนั้นแท็กไม่อยู่บนหน้า จะไม่เกิดอะไรขึ้น
- **ส่ง `ref` ให้คอมโพเนนต์:** รับ `ref?: Ref<HTMLInputElement>` (หรือ `RefObject<HTMLInputElement>`) เป็น prop ปกติได้เลยโดยไม่ต้องใช้ `forwardRef` แล้วส่งต่อไปยังแท็กด้วย `ref={ref}`
- ใน `VirtualList` ref ของแถวจะว่างเมื่อแถวเลื่อนพ้นจอ
- **ยังไม่ได้:** อ่านขนาดหรือค่าจาก ref ของแท็ก
