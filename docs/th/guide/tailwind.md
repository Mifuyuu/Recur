# Tailwind CSS v4

Tailwind v4 สร้างไฟล์ CSS ธรรมดา จึงรันผ่าน Tailwind CLI แล้ว `import` ไฟล์ที่ได้เข้ามาในแอป Recur ได้เลย โดย Recur รองรับ `@layer`, `@property`, `oklch()`, `oklab()`, `color-mix()`, logical properties (`padding-inline`, `margin-block`, `inset-inline`, `inline-size` ฯลฯ), `@supports`, การซ้อนด้วย `&` รวมถึง `@media (hover: hover)` / `(pointer: fine)` และจะตัด CSS ที่ไม่ได้ใช้ออกให้อัตโนมัติตอน build

## การตั้งค่า

1. ติดตั้ง Tailwind CSS v4 CLI ในโฟลเดอร์แอป (ใช้เฉพาะตอนพัฒนา ไม่ได้ติดไปในไฟล์แอปที่ build):

```sh
npm install -D tailwindcss @tailwindcss/cli
```

2. สร้างไฟล์ `src/input.css` โดยนำเข้าเฉพาะ `theme.css` และ `utilities.css` แล้ว **ข้าม Preflight** (เพราะ `preflight.css` ใช้กฎรีเซ็ตเฉพาะเบราว์เซอร์ ซึ่ง Recur จัดการค่าเริ่มต้นให้เองอยู่แล้ว):

```css
@import "tailwindcss/theme.css" layer(theme);
@import "tailwindcss/utilities.css" layer(utilities);
```

3. สั่งสร้าง `src/tailwind.css` ด้วย Tailwind CLI (หรือใส่ `--watch` รันคู่กับ `recur dev`):

```sh
npx @tailwindcss/cli -i src/input.css -o src/tailwind.css
```

4. นำเข้าไฟล์ที่สร้างไว้ใน `src/App.tsx`:

```tsx
import "./tailwind.css";

export default function App() {
  return (
    <div className="flex flex-col gap-3 p-6 bg-sky-500/10 rounded-xl">
      <h1 className="text-xl font-bold text-sky-700">สวัสดี Tailwind</h1>
      <button className="px-4 py-2 rounded-full bg-sky-500 hover:bg-sky-600 text-white">
        กดเลย
      </button>
    </div>
  );
}
```

## ใช้คู่กับ `recur/ui`

`recur/ui` (`Dialog`, `Window` และสไตล์ในตัว) โหลดก่อน CSS ของแอป และตัวแปลของ Recur จะตัดคลาสที่ไม่ได้ใช้ออกให้โดยอัตโนมัติ:

- นำเข้า component จาก `"recur/ui"` คู่กับ `import "./tailwind.css";` ได้ทันที
- ถ้าใช้แค่ `Dialog` สไตล์ของ `Window` และคลาส Tailwind ที่ไม่ได้เรียกใช้จะถูกตัดออกทั้งตอน `recur build` และ `recur dev`
- กฎ CSS ที่อยู่นอก `@layer` หรืออยู่ใน `@layer utilities` จะทับค่าเริ่มต้นได้อย่างเป็นระบบตามลำดับชั้นของ `@layer`

## ข้อควรรู้

- ตัวแปลจะแจ้ง error ทันทีถ้าเจอ property ที่ยังไม่รองรับ (เช่น `filter`, `backdrop-filter` หรือ pseudo-element `::before`/`::after`) ดังนั้นให้หลีกเลี่ยง utility ที่สร้างคำสั่งเหล่านั้น (`blur-*`, `backdrop-*`, `before:*`)
- คลาสที่เขียนใน `className` แบบข้อความคงที่ เงื่อนไข `?:` template literal (`\`btn \${active ? "bg-sky-500" : ""}\``) หรือ `[a, b].join(" ")` จะถูก tree-shake อัตโนมัติ แต่ถ้าต่อชื่อคลาสแบบไดนามิก (เช่น `` `col-${n}` ``) ตัวแปลจะเก็บทุกคลาสไว้ให้เพื่อไม่ให้สไตล์หาย
