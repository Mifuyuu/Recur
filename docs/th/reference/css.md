# CSS ที่ใช้ได้

ถ้าเขียนสิ่งที่ยังไม่รองรับ ตัวแปลแจ้ง error พร้อมบรรทัด ไม่ข้ามไปเงียบ ๆ

- selector: แท็ก, `.class`, `*`, ช่องว่าง (ลูกหลาน), `>` (ลูกโดยตรง), `+` (พี่น้องถัดไปทันที), `~` (พี่น้องที่ตามมา), จุลภาค
- `input[type="checkbox"]`, `input[type="radio"]` และ `input[type="range"]` ส่วน `[attribute]` แบบอื่นยังไม่รองรับ
- สถานะและตำแหน่งลูก: `:hover`, `:active`, `:disabled`, `:focus`, `:focus-visible`, `:focus-within`, `:checked`, `:first-child`, `:last-child`, `:only-child`, `:empty`, `:nth-child()`, `:nth-last-child()`, `:not()`
- ตัวแปรใน `:root` / `:host`, ค่าเริ่มต้นจาก `@property` และตัวแปร `--*` ภายในกฎ ด้วย `var(--x)`
- ลำดับชั้นสไตล์ (`@layer`), `@supports`, การซ้อนด้วย `&` (`&:hover`, `& > ...`) และตัด CSS ที่ไม่ได้ใช้ออกอัตโนมัติตอน build
- `@font-face` กับไฟล์ `.ttf` หรือ `.otf`
- สี: hex, ชื่อสี, `rgb()`/`rgba()`, `hsl()`/`hsla()`, `oklch()`, `oklab()`, `lab()` และ `color-mix()`
- หน่วยและการคำนวณ: `px`, `%`, `rem`, `vw`, `vh` และ `calc()` ด้วย `+`, `-`, `*`, `/`, วงเล็บ, `infinity`, `pi` และ `e`
- `@media` และ `@keyframes` ดูข้างล่าง

| กลุ่ม | property |
|---|---|
| จัดหน้า | `display` (block, flex, grid, inline, inline-block, inline-flex, inline-grid, none), `flex*`, `justify-*`, `align-*`, `place-*`, `gap` |
| ตาราง | `grid-template-columns`, `grid-template-rows`, `grid-template-areas`, `grid-auto-*`, `grid-column`, `grid-row`, `grid-area` กับ `fr`, `minmax()`, `repeat()`, `auto-fill`, `auto-fit`, `fit-content()` |
| ตำแหน่ง | `position` (static, relative, absolute, fixed, sticky), `top`, `right`, `bottom`, `left`, `inset`, `inset-inline*`, `inset-block*`, `z-index` |
| เงาและความโปร่ง | `box-shadow` (หลายชั้นและ `inset` ได้), `text-shadow`, `opacity` |
| ขยับ | `transform` เฉพาะ `translate`, `translateX`, `translateY`, `scale` และ `rotate` กับ `<svg>` |
| เปลี่ยนอย่างนุ่มนวล | `transition*` กับสี ขนาด ระยะ มุม เงา `opacity` และ `transform` จังหวะ `linear`, `ease*`, `cubic-bezier()`, `steps()` |
| ภาพเคลื่อนไหว | `animation` และแบบแยก: `-name`, `-duration`, `-delay`, `-timing-function`, `-iteration-count`, `-direction`, `-fill-mode`, `-play-state` |
| ขนาด | `width`, `height`, `min-*`, `max-*`, `inline-size`, `block-size`, `min-/max-inline-size`, `min-/max-block-size`, `aspect-ratio`, `box-sizing` |
| ระยะห่าง | `margin*`, `margin-inline*`, `margin-block*`, `padding*`, `padding-inline*`, `padding-block*` |
| ขอบ | `border*`, `border-inline*`, `border-block*` (เส้นทึบ เส้นประ จุดไข่ปลา หรือไม่มี), `border-radius`, `border-start/end-*-radius`, `outline*` |
| สี | `color`, `background`, `background-color`, `background-image` (สีเดียวหรือไล่สี), `accent-color` |
| ตัวอักษร | `font-size`, `font-weight`, `font-family`, `font-style`, `line-height`, `letter-spacing`, `text-align`, `text-transform`, `text-decoration`, `text-overflow`, `white-space` (`normal`, `nowrap`, `pre`, `pre-wrap`, `pre-line`), `overflow-wrap` |
| รูป | `object-fit` |
| อื่น ๆ | `overflow*`, `visibility`, `list-style` (`none`, `disc`, `decimal`), `cursor`, `pointer-events`, `user-select`, `overscroll-behavior`, `app-region` |

ยังไม่มี: `conic-gradient`, `rotate()` กับกล่องที่ไม่ใช่ `<svg>`, `transform-origin`, `background-size`, รูปใน `background`, `filter`, `order`, `subgrid`, การตั้งชื่อเส้นของ grid, `vertical-align`, `::before`

- `transition` ทำงานเมื่อค่าทั้งสองฝั่งเป็นหน่วยเดียวกัน เช่น `0%` ไป `50%` ส่วนจาก `auto` เปลี่ยนทันที
- ถ้าผู้ใช้ปิดภาพเคลื่อนไหวใน Windows `transition` จะเปลี่ยนทันที
- เบราว์เซอร์มีกติกาย่อยของ `position` อีกสามข้อที่ Recur ต่างไป ดู [ต่างจากเบราว์เซอร์ตรงไหน](../LANGUAGE.md#ต่างจากเบราว์เซอร์ตรงไหน)

## ภาพเคลื่อนไหว

```css
@keyframes appear { from { opacity: 0; transform: translateY(12px); } }
@keyframes spin   { to { transform: rotate(360deg); } }

.card    { animation: appear 300ms ease-out; }
svg.busy { animation: spin 800ms linear infinite; }
```

- ขยับได้ทุกอย่างที่ `transition` ทำได้: สี ขนาด ระยะ มุม เงา `opacity` และ `transform`
- ใช้หลายชุดพร้อมกันได้ ช่วงเป็น `from`, `to` หรือ `%` และเวลารอติดลบได้
- แต่ละช่วงใส่ `animation-timing-function` ของตัวเองได้
- เริ่มเมื่อกล่องปรากฏ เริ่มใหม่เมื่อกล่องถูกซ่อนแล้วกลับมา หรือเมื่อ `key` เปลี่ยน
- **ไม่ใช้ CPU เมื่อไม่มีใครเห็น:** กล่องที่เลื่อนพ้นจอ หรือหน้าต่างที่ย่ออยู่ หยุดวาดเอง แล้วกลับมาตรงจังหวะเดิม
- ถ้าผู้ใช้ปิดภาพเคลื่อนไหวใน Windows แอปข้ามไปภาพสุดท้าย หรืออยู่นิ่งถ้าเป็นแบบไม่จบ

**เลือกอย่างไรให้เบา:** `transform`, `opacity` และสี วาดใหม่เฉพาะส่วนที่ขยับ ส่วน `width`, `height`, `margin` และ `top` ทำให้ต้องจัดหน้าใหม่และวาดทั้งหน้าต่างทุกภาพ ตัวเลขอยู่ใน [MEMORY.md](../MEMORY.md)

**ยังไม่ได้:** ขยับสีของการไล่สี, `rotate()` กับกล่องที่ไม่ใช่ `<svg>`, `animation-timeline`, `animation-composition`, จังหวะ `linear(...)`, `display` ใน `@keyframes` และเหตุการณ์ `onAnimationEnd`

ใน `@keyframes` ชุดเดียวกัน ทุกช่วงต้องบอกด้านเดียวกันครบ เช่น ช่วงหนึ่งมี `inset` อีกช่วงมีแค่ `top` ตัวแปลจะแจ้ง error

## ไล่สี

```css
.hero { background: linear-gradient(135deg, #0369a1, #0ea5e9 45%, #fbbf24); }
.glow { background: radial-gradient(circle at 30% 30%, #ffffff, transparent 60%), #1e293b; }
```

- `linear-gradient`, `radial-gradient` และแบบ `repeating-` ซ้อนหลายชั้นได้
- ทิศทางเป็นมุมหรือ `to right`, `to bottom right` และบอกตำแหน่งสีเป็น `%` หรือ `px`
- `radial-gradient` ใช้ `circle`, `ellipse`, `closest-side` ฯลฯ ขนาดเอง และ `at x y`
- **ยังไม่ได้:** `conic-gradient`, `in oklch`, จุดกึ่งกลางที่ไม่มีสี, ไล่สีในตัวอักษร และไล่สีในเส้นขอบ

## ปรับตามขนาดหน้าต่าง

```css
@media (max-width: 700px) { .cards { grid-template-columns: 1fr; } }
@media (min-width: 1200px) and (orientation: landscape) { .side { width: 320px; } }
@media (400px <= width < 900px) { ... }
```

- เงื่อนไข: `width`, `height` (รวม `min-` กับ `max-` และเครื่องหมาย `<` `<=` `>` `>=`), `orientation`, `prefers-reduced-motion`, `prefers-color-scheme`, `hover` / `any-hover`, `pointer` / `any-pointer`
- เปลี่ยนตัวแปรใน `:root` ข้างใน `@media` ได้
- รวมด้วย `and` และจุลภาค ซ้อน `@media` ในกันได้ หน่วย `px`, `rem` และ `em`
- **ยังไม่ได้:** `not`, `or`, `print`, `prefers-contrast` และ `@container`

ค่าเริ่มต้นของแต่ละแท็ก (เช่น margin ของ `h1`) ตั้งตามเบราว์เซอร์
