# CSS ที่ใช้ได้

ถ้าเขียนสิ่งที่ยังไม่รองรับ ตัวแปลแจ้ง error พร้อมบรรทัด ไม่ข้ามไปเงียบ ๆ

- selector: แท็ก, `.class`, `*`, ช่องว่าง (ลูกหลาน), `>` (ลูกโดยตรง), `+` (พี่น้องถัดไปทันที), `~` (พี่น้องที่ตามมา), จุลภาค
- `input[type="checkbox"]`, `input[type="radio"]` และ `input[type="range"]` ส่วน `[attribute]` แบบอื่นยังไม่รองรับ
- สถานะและตำแหน่งลูก: `:hover`, `:active`, `:disabled`, `:focus`, `:focus-visible`, `:focus-within`, `:checked`, `:first-child`, `:last-child`, `:only-child`, `:empty`, `:nth-child()`, `:nth-last-child()`, `:not()`, `:is()`, `:where()`
- กฎซ้อนในกฎ ขึ้นต้นด้วย `&`: `&:hover { ... }`, `& > p { ... }` และใส่ `@media` กับ `@supports` ในกฎได้ด้วย
- `@layer` รวมถึงแบบซ้อนกัน และ `@supports`
- ตัวแปรใน `:root` (หรือ `:host`) และกำหนดขอบเขตบน selector ใดก็ได้ พร้อม `var(--x)` และค่าสำรอง `@property` บอกค่าเริ่มต้นของตัวแปร และ `inherits: false` ทำให้ลูกไม่ได้รับค่านั้นต่อ
- `@font-face` กับไฟล์ `.ttf` หรือ `.otf`
- สี: hex, ชื่อสี, `rgb()`/`rgba()`, `hsl()`/`hsla()`, `oklch()`, `oklab()`, `lab()` และ `color-mix()`
- หน่วยและการคำนวณ: `px`, `%`, `rem`, `vw`, `vh` และ `calc()` ด้วย `+`, `-`, `*`, `/`, วงเล็บ, `infinity`, `pi` และ `e`
- `@media` และ `@keyframes` ดูข้างล่าง

| กลุ่ม | property |
|---|---|
| จัดหน้า | `display` (block, flex, grid, inline, inline-block, inline-flex, inline-grid, none), `flex*`, `order`, `justify-*`, `align-*`, `place-*`, `gap` |
| ตาราง | `grid-template-columns`, `grid-template-rows`, `grid-template-areas`, `grid-auto-*`, `grid-column`, `grid-row`, `grid-area` กับ `fr`, `minmax()`, `repeat()`, `auto-fill`, `auto-fit`, `fit-content()` |
| ตำแหน่ง | `position` (static, relative, absolute, fixed, sticky), `top`, `right`, `bottom`, `left`, `inset*`, `z-index` |
| เงาและความโปร่ง | `box-shadow` (หลายชั้นและ `inset` ได้), `text-shadow`, `opacity` |
| ขยับ | `transform` เฉพาะ `translate`, `translateX`, `translateY`, `scale` และ `rotate` กับ `<svg>` |
| เปลี่ยนอย่างนุ่มนวล | `transition*` กับสี ขนาด ระยะ มุม เงา `opacity` และ `transform` จังหวะ `linear`, `ease*`, `cubic-bezier()`, `steps()` |
| ภาพเคลื่อนไหว | `animation` และแบบแยก: `-name`, `-duration`, `-delay`, `-timing-function`, `-iteration-count`, `-direction`, `-fill-mode`, `-play-state` |
| ขนาด | `width`, `height`, `inline-size`, `block-size`, `min-*`, `max-*`, `aspect-ratio`, `box-sizing` โดย `width` และ `height` เป็น `fit-content` ได้ |
| ระยะห่าง | `margin*` (รวม `-inline*` และ `-block*`), `padding*` (รวม `-inline*` และ `-block*`) |
| ขอบ | `border*` (เส้นทึบ เส้นประ จุดไข่ปลา หรือไม่มี รวม `-inline*` และ `-block*`), `border-radius`, `outline*` |
| สี | `color`, `background`, `background-color`, `background-image` (สีเดียวหรือไล่สี), `accent-color` |
| ตัวอักษร | `font-size`, `font-weight`, `font-family`, `font-style`, `line-height`, `letter-spacing`, `text-align`, `text-transform`, `text-decoration`, `text-overflow`, `white-space` (`normal`, `nowrap`, `pre`, `pre-wrap`, `pre-line`), `overflow-wrap` |
| รูป | `object-fit` |
| อื่น ๆ | `overflow*`, `visibility`, `list-style` (`none`, `disc`, `decimal`), `cursor`, `pointer-events`, `user-select`, `overscroll-behavior`, `app-region` |

ยังไม่มี: `!important`, `em`, `min()`, `max()`, `clamp()`, `border-radius` แบบ `%`, `font` แบบย่อ, กฎซ้อนที่ไม่ขึ้นต้นด้วย `&`, `::before` และทุกตัวที่ใช้ `::`, `rotate()` กับกล่องที่ไม่ใช่ `<svg>`, `transform-origin`, `background-size`, รูปใน `background`, `filter`, `subgrid`, การตั้งชื่อเส้นของ grid, `vertical-align`

- `transition` ทำงานเมื่อค่าทั้งสองฝั่งเป็นหน่วยเดียวกัน เช่น `0%` ไป `50%` ส่วนจาก `auto` เปลี่ยนทันที
- ถ้าผู้ใช้ปิดภาพเคลื่อนไหวใน Windows หรือ macOS `transition` จะเปลี่ยนทันที ส่วนบน Linux ยังไม่ได้อ่านค่านี้
- เบราว์เซอร์มีกติกาย่อยของ `position` อีกสามข้อที่ Recur ต่างไป ดู [ต่างจากเบราว์เซอร์ตรงไหน](../LANGUAGE.md#ต่างจากเบราว์เซอร์ตรงไหน)

## ค่าจากโค้ดของคุณ

class ไม่รู้ว่าดาวน์โหลดไปถึงไหนแล้ว ตรงนั้นให้ใส่ `style` ที่แท็ก

```tsx
<div className="bar"><div className="done" style={{ width: `${percent}%` }} /></div>
<div className="mark" style={{ left: x, top: y, backgroundColor: color }} />
```

- ขนาดและตำแหน่ง: `width`, `height`, `minWidth`, `minHeight`, `maxWidth`, `maxHeight`, `top`, `right`, `bottom`, `left` ตัวเลขคือพิกเซล ข้อความใช้ `px`, `%`, `vw`, `vh` หรือ `auto` ได้
- นอกจากนั้นมี `opacity`, `flexGrow`, `aspectRatio` กับ `color` และ `backgroundColor` ที่เป็นสี hex
- `undefined` ปล่อยให้ class กำหนดค่านั้น นอกนั้น `style` ชนะ class เหมือนในเบราว์เซอร์
- อย่างอื่นให้ใส่ใน class ในไฟล์ `.css` ซึ่งตัวแปลตรวจให้ได้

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
- ถ้าผู้ใช้ปิดภาพเคลื่อนไหวใน Windows หรือ macOS แอปข้ามไปภาพสุดท้าย หรืออยู่นิ่งถ้าเป็นแบบไม่จบ

**เลือกอย่างไรให้เบา:** `transform`, `opacity` และสี วาดใหม่เฉพาะส่วนที่ขยับ ส่วน `width`, `height`, `margin` และ `top` ทำให้ต้องจัดหน้าใหม่และวาดทั้งหน้าต่างทุกภาพ ตัวเลขอยู่ใน [MEMORY.md](../MEMORY.md)

**ยังไม่ได้:** ขยับสีของการไล่สี, `rotate()` กับกล่องที่ไม่ใช่ `<svg>`, `animation-timeline`, `animation-composition`, จังหวะ `linear(...)`, `display` ใน `@keyframes` และเหตุการณ์ `onAnimationEnd`

ใน `@keyframes` ชุดเดียวกัน ทุกช่วงต้องบอกด้านเดียวกันครบ เช่น ช่วงหนึ่งมี `inset` อีกช่วงมีแค่ `top` ตัวแปลจะแจ้ง error

ตัวแปรใน `@keyframes` ใช้ค่าจาก `:root` เสมอ ตัวแปลจะเตือนถ้ามีกฎอื่นหรือ `@media` เปลี่ยนค่านั้น

## ไล่สี

```css
.hero  { background: linear-gradient(135deg, #0369a1, #0ea5e9 45%, #fbbf24); }
.glow  { background: radial-gradient(circle at 30% 30%, #ffffff, transparent 60%), #1e293b; }
.wheel { background: conic-gradient(from 90deg at 50% 50%, #ef4444, #3b82f6, #ef4444); }
```

- `linear-gradient`, `radial-gradient`, `conic-gradient` และแบบ `repeating-` ซ้อนหลายชั้นได้
- ทิศทางเป็นมุมหรือ `to right`, `to bottom right` และบอกตำแหน่งสีเป็น `%` หรือ `px` (หรือมุม / `%` สำหรับ `conic-gradient`)
- `radial-gradient` ใช้ `circle`, `ellipse`, `closest-side` ฯลฯ ขนาดเอง และ `at x y`
- `conic-gradient` ใช้ `from <angle>` และ `at x y`
- ใส่ `in oklab` หลังทิศทาง สีจะผสมกันแบบที่ตาคนเห็น: `linear-gradient(to right in oklab, #0ea5e9, #ec4899)` สีที่จัดเกิน sRGB จะถูกตัดให้อยู่ใน sRGB ก่อน ใกล้สีนั้นจึงอาจต่างจากเบราว์เซอร์เล็กน้อย
- **ยังไม่ได้:** `in oklch`, จุดกึ่งกลางที่ไม่มีสี, ไล่สีในตัวอักษร และไล่สีในเส้นขอบ

## ปรับตามขนาดหน้าต่าง

```css
@media (max-width: 700px) { .cards { grid-template-columns: 1fr; } }
@media (min-width: 1200px) and (orientation: landscape) { .side { width: 320px; } }
@media (400px <= width < 900px) { ... }
```

- เงื่อนไข: `width`, `height` (รวม `min-` กับ `max-` และเครื่องหมาย `<` `<=` `>` `>=`), `orientation`, `prefers-reduced-motion`, `prefers-color-scheme`, `hover`, `pointer`, `any-hover`, `any-pointer` โปรแกรมมีเมาส์เสมอ `(hover: hover)` และ `(pointer: fine)` จึงเป็นจริงเสมอ
- เปลี่ยนตัวแปรใน `:root` หรือบน selector ใดก็ได้ (เช่น `.dark { --bg: #111; }`) รวมถึงข้างใน `@media` ได้
- ตัวแปรอ้างตัวแปรอื่นได้เหมือนในเบราว์เซอร์ ถ้าตัวแปรไม่มีค่าตรงนั้นและไม่มีค่าสำรอง บรรทัดนั้นจะถูกข้าม จึงควรใส่ค่าสำรอง: `var(--x, red)` ถ้าตัวแปรในบรรทัดเดียวรวมกันแล้วเป็นค่าต่างกันได้เกินราว 2,000 แบบ ตัวแปลจะแจ้ง error
- รวมด้วย `and` และจุลภาค ซ้อน `@media` ในกันได้ หน่วย `px`, `rem` และ `em`
- **ยังไม่ได้:** `not`, `or`, `print`, `prefers-contrast` และ `@container`

ค่าเริ่มต้นของแต่ละแท็ก (เช่น margin ของ `h1`) ตั้งตามเบราว์เซอร์

## CSS ที่ไม่ได้ใช้

กฎของ class ที่ไม่มี element ไหนใช้จะไม่อยู่ในโปรแกรม แต่ตัดเฉพาะเมื่อโค้ดบอกได้ว่า `className` ทุกตัวเป็นอะไรได้บ้าง ถ้าบอกไม่ได้ กฎทั้งหมดจะอยู่ครบ อ่านต่อใน [Tailwind CSS](../guide/tailwind.md#css-ที่ไม่ได้ใช้)

ข้อผิดพลาดในกฎที่ถูกตัดออกเป็นแค่คำเตือน
