# Tailwind CSS

Tailwind 4 เขียนไฟล์ CSS ธรรมดาออกมา แล้วแอป import ไฟล์นั้นเหมือนไฟล์ CSS อื่น ใช้ Node.js เฉพาะบนเครื่องของคุณ ไม่มีอะไรติดไปในโปรแกรมที่เสร็จแล้ว

## ตั้งค่า

1. ติดตั้ง Tailwind ในโฟลเดอร์ของแอป

```sh
npm install -D tailwindcss @tailwindcss/cli
```

2. สร้าง `src/input.css`

```css
@layer theme, base, utilities;
@import "tailwindcss/theme.css" layer(theme);
@import "tailwindcss/utilities.css" layer(utilities);

@layer base {
  * { box-sizing: border-box; }
  body, h1, h2, h3, h4, h5, h6, p, ul, ol { margin: 0; }
  h1, h2, h3, h4, h5, h6 { font-size: 1rem; font-weight: 400; }
  ul, ol { padding: 0; list-style: none; }
  button { padding: 0; border-width: 0; background-color: transparent; }
}
```

อย่าเขียน `@import "tailwindcss"` เพราะจะดึง Preflight มาด้วย ซึ่งแต่งหลายอย่างที่มีแต่ในเบราว์เซอร์ `@layer base` ข้างบนทำส่วนที่แอปต้องใช้ให้แล้ว ถ้าใช้ `recur/ui` ให้ตัดส่วนนี้ออก เพราะ `recur/ui` มีของตัวเอง

3. ให้ Tailwind เขียน `src/tailwind.css` ถ้าใส่ `--watch` จะเขียนใหม่ทุกครั้งที่แก้ เปิดคู่กับ `recur dev` ได้

```sh
npx @tailwindcss/cli -i src/input.css -o src/tailwind.css
```

4. import ไฟล์นั้นใน `src/App.tsx`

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

## อะไรที่ยังใช้ไม่ได้

class เหล่านี้ต้องใช้ CSS ที่ Recur ยังไม่มี ตัวแปลแจ้ง error พร้อมบรรทัดใน `tailwind.css`

| กลุ่ม | class |
|---|---|
| ขยับ | `translate-*`, `scale-*`, `rotate-*`, `skew-*`, `origin-*`, `perspective-*`, `transform-gpu` และ `animate-spin` ให้ใช้ `transform` ใน CSS ของตัวเอง ส่วน `rotate()` หมุนได้เฉพาะ `<svg>` |
| เอฟเฟกต์ | `blur-*`, `drop-shadow-*`, `brightness-*`, `contrast-*`, `grayscale`, `invert`, `sepia`, `saturate-*`, `hue-rotate-*`, `backdrop-*`, `mix-blend-*`, `mask-*` |
| ส่วนย่อยของ element | `before:`, `after:`, `placeholder:`, `marker:`, `selection:`, `file:`, `first-letter:`, `first-line:`, `content-none` และ `content-[...]` |
| เงื่อนไข | `data-*:`, `aria-*:`, `has-*:`, `open:`, `inert:`, `visited:`, `enabled:`, `required:`, `invalid:`, `read-only:`, `indeterminate:`, `target:`, `first-of-type:`, `not-hover:`, `rtl:`, `ltr:`, `print:`, `contrast-more:`, `starting:`, `@container` และ `@md:` |
| ตัวอักษร | `tabular-nums` และพวกเดียวกัน, `line-clamp-*`, `text-nowrap` (ใช้ `whitespace-nowrap` แทน), `text-balance`, `text-pretty`, `text-justify`, `break-all`, `hyphens-*`, `indent-*`, `align-*`, `overline`, `decoration-*`, `underline-offset-*`, `caret-*` |
| ฟอนต์ | `font-mono` และ `font-serif` จนกว่าจะเพิ่มฟอนต์ด้วย `@font-face` แล้วตั้ง `--font-mono` หรือ `--font-serif` ใน `@theme` เป็นฟอนต์นั้น |
| สี | `text-current`, `bg-current`, `fill-*`, `stroke-*`, `scheme-*` ส่วน `<svg>` ที่เขียน `fill="currentColor"` ใช้สีตาม `text-*` |
| พื้นหลังและรูป | `bg-cover`, `bg-center`, `bg-no-repeat`, `bg-fixed`, `bg-clip-*`, `bg-origin-*`, `bg-blend-*`, `object-top` และตำแหน่งอื่น |
| จัดหน้า | `contents`, `flow-root`, `table` และส่วนของตาราง, `float-*`, `clear-*`, `columns-*`, `grid-cols-subgrid`, `isolate`, `collapse`, `w-min`, `w-max`, `max-w-prose`, `h-dvh` (ใช้ `h-screen` แทน), `border-double`, `rounded-[50%]` (ใช้ `rounded-full` แทน), `list-inside` |
| อื่น ๆ | `sr-only`, `appearance-*`, `resize`, `field-sizing-*`, `scroll-smooth`, `scroll-m*`, `snap-*`, `touch-*` และ `!` ท้ายชื่อ class เช่น `p-4!` |

`bg-linear-to-r`, `bg-radial` และ `bg-conic` ต้องมีสีคู่กัน เช่น `from-sky-500` หรือ `to-pink-500`

## CSS ที่ไม่ได้ใช้

Recur ตัดกฎของ class ที่ไม่มี element ไหนใช้ออก แต่ทำเฉพาะเมื่อโค้ดบอกได้ว่า `className` ทุกตัวเป็นอะไรได้บ้าง คือ ข้อความตรง ๆ, `a ? "x" : "y"`, template, ข้อความที่ต่อกันด้วย `+` และ `const` ที่อยู่นอกฟังก์ชัน

ถ้ามี `className` แม้แต่ตัวเดียวที่เป็นอย่างอื่นได้ เช่น prop, ตัวแปรใน component หรือ `[a, b].join(" ")` CSS ทั้งหมดของคุณจะอยู่ครบ จึงไม่มีอะไรหายไป และ Tailwind เขียนเฉพาะ class ที่เจอในไฟล์ของคุณอยู่แล้ว จึงแทบไม่มีอะไรให้ตัด

Tailwind มองคำธรรมดาเป็น class ด้วย ถ้าเขียนคำว่า "blur" ในข้อความ จะได้ `.blur` เพิ่มมา ถ้า Recur ตัดกฎนั้นออก คุณจะเห็นคำเตือน แต่ถ้า CSS อยู่ครบ คุณจะเห็น error ให้บอก Tailwind ใน `input.css` ว่าข้ามคำนี้

```css
@source not inline("blur");
```

## ใช้คู่กับ `recur/ui` และแพ็กเกจ

import สิ่งที่ต้องใช้จาก `recur/ui` ได้ตามปกติ ถ้า CSS ของคุณมี `@layer` ทั้งหมดของ `recur/ui` และ CSS ของ[แพ็กเกจ](packages.md)จะนับเป็นชั้นก่อนหน้าของคุณ class ของ Tailwind จึงเปลี่ยนหน้าตาปุ่มหรือ `Dialog` ได้ทุกตัว

ส่วนที่ไม่ได้ import จาก `recur/ui` หรือแพ็กเกจ เช่น `Window` จะถูกตัดออกด้วย ถ้าโค้ดบอกได้ว่า `className` ทุกตัวเป็นอะไรได้บ้าง
