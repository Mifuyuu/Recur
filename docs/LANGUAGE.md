# เขียนอะไรได้บ้างใน v0.9

หลักสำคัญ: อะไรที่ยังไม่รองรับ ตัวแปลจะบอกเป็น error พร้อมบรรทัดและวิธีแก้ ไม่ข้ามไปเงียบ ๆ
ข้อยกเว้นที่ตัวแปลมองไม่เห็นอยู่ท้ายหน้านี้

## คอมโพเนนต์

- ฟังก์ชันที่ชื่อขึ้นต้นด้วยตัวใหญ่และ return JSX
- props ต้องบอกชนิด ใส่ `?` กับค่าเริ่มต้นได้ และรับ `children: ReactNode` ได้
- `useState` ทำงานเหมือน React รวมทั้ง `setX(old => new)` และ state ที่ติดกับ `key`
- `useEffect` พร้อมฟังก์ชันเก็บกวาดและรายการ `[ ]` ทำงานตามลำดับเดียวกับ React
- `useRef` ทั้งแบบเก็บค่าและแบบชี้ไปที่แท็ก และ `useWindow` ที่บอกว่าหน้าต่างเต็มจอหรือกำลังใช้อยู่ไหม
- `{ok && <A />}`, `{ok ? <A /> : <B />}`, `return null`, `<>...</>`, `.map()` กับ `key`
- แยกหลายไฟล์ด้วย `import` / `export` ได้

## แท็ก

- กล่อง: `div p h1 h2 h3 h4 h5 h6 section header footer main nav article aside form`
- ในบรรทัดข้อความ: `span strong b em i small code label br`
- ควบคุม: `button input textarea`
- รูป: `img` และ `svg`

ข้อความกับแท็กอยู่บรรทัดเดียวกันได้ เช่น `<p>สวัสดี <strong>คุณ</strong> ครับ</p>`

## แอตทริบิวต์

| ใช้กับ | มีอะไร |
|---|---|
| ทุกแท็ก | `className`, `key`, `ref`, `onClick`, `onContextMenu`, `onKeyDown`, `onFocus`, `onBlur`, `tabIndex`, `aria-label`, `aria-live` |
| `input` | `type` (text, search, email, url, tel, password, checkbox), `value`, `defaultValue`, `onChange`, `placeholder`, `maxLength`, `disabled`, `autoFocus` |
| กล่องติ๊ก | `checked`, `defaultChecked`, `onChange`, `disabled`, `autoFocus` |
| `textarea` | เหมือน `input` และมี `rows` |
| `button` | `type` (submit, button), `disabled`, `autoFocus`, `windowButton` ดู [WINDOW.md](WINDOW.md) |
| `form` | `onSubmit` |
| `img` | `src`, `alt`, `width`, `height`, `onLoad`, `onError` |
| `svg` | `viewBox`, `width`, `height`, `fill`, `stroke`, `strokeWidth` และเพื่อน, `aria-hidden` |

- `email`, `url`, `tel` พิมพ์ได้เหมือน `text` แต่ไม่ตรวจว่าเขียนถูกรูปแบบ
- เหตุการณ์มี `preventDefault()` และ `stopPropagation()`
- `onChange` มี `e.target.value` กับ `e.target.checked`
- `onKeyDown` มี `key`, `shiftKey`, `ctrlKey`, `altKey`, `metaKey`, `repeat`

## useRef

```tsx
const field = useRef<HTMLInputElement>(null);
const round = useRef(0);

<input ref={field} />
<button onClick={() => { round.current += 1; field.current?.focus(); }}>กรอกใหม่</button>
```

- **เก็บค่า:** `useRef(0)` เปลี่ยน `.current` แล้วหน้าไม่วาดใหม่ เปลี่ยนได้ในปุ่ม ใน `useEffect` และในฟังก์ชัน async เปลี่ยนระหว่างวาดหน้าจอไม่ได้
- **ชี้ไปที่แท็ก:** `useRef<HTMLElement>(null)` ใช้ได้ 4 อย่าง คือ `focus()`, `blur()`, `select()` และ `scrollIntoView()` เขียน `?.` แบบ React ถ้าตอนนั้นแท็กไม่อยู่บนหน้า จะไม่เกิดอะไรขึ้น
- ใน `VirtualList` ref ของแถวจะว่างเมื่อแถวเลื่อนพ้นจอ
- **ยังไม่ได้:** อ่านขนาดหรือค่าจาก ref ของแท็ก และส่ง `ref` ให้คอมโพเนนต์

## async และ await

```tsx
const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

async function open() {
  try {
    const [items, names] = await Promise.all([loadData<Item[]>("items.json"), listFiles()]);
    setItems(items);
  } catch (e) {
    setNote(e.message);
  } finally {
    setBusy(false);
  }
}
useEffect(() => { open(); }, []);
```

- **คำสั่งไฟล์ เน็ต และ native** ที่ไม่ใส่ `onDone` กับ `onError` คืน Promise จึงใช้ `await` ได้ แบบเดิมที่ใส่ `onDone` ยังใช้ได้เหมือนเดิม
- ใช้ `await` ได้ใน `const`, ในการคำนวณ, ใน `if`, ใน `return` และในค่าที่ส่งให้ฟังก์ชัน ลำดับการทำงานตรงกับ JavaScript
- `try` / `catch` / `finally`, `throw new Error("...")`, `new Promise`, `Promise.all` และ `.catch()` ใช้ได้
- `e` ใน `catch` มี `code`, `message` และ `status` ถ้ามาจาก `new Error` ช่อง `code` จะเป็น `"error"`
- ถ้าไม่มีใครรับข้อผิดพลาด ตัวแปลเตือนตอน build และแอปเขียนลง log ตอนใช้จริง
- จอไม่ค้างระหว่างรอ และ state ที่อ่านหลัง `await` เป็นค่าเดิมตอนกด เหมือน React
- **ยังไม่ได้:** `.then()`, `Promise.race`, `await` ใน `? :` กับ `&&`, `await` และ `return` ใน `finally`, และข้อมูลเสริมของคำสั่ง เช่น `info` ของไฟล์ (ใช้ `onDone` แทน) ตัวแปลบอกทุกแบบพร้อมวิธีแก้

## โหมดมืด

```css
:root { color-scheme: light dark; --page: #ffffff; --ink: #1d2533; }
@media (prefers-color-scheme: dark) {
  :root { --page: #15181e; --ink: #e9edf4; }
}
body { background: var(--page); color: var(--ink); }
```

- ตามการตั้งค่าของ Windows และเปลี่ยนเองเมื่อผู้ใช้สลับ บน Linux ดูจาก `gsettings` ตอนเปิดแอปและตอนกลับมาที่หน้าต่าง
- `color-scheme: light dark` ทำให้ช่องกรอก แถบเลื่อน และเมนูคลิกขวาเปลี่ยนตามด้วย ถ้าไม่ใส่ ส่วนนี้คงสีสว่าง
- `setTheme("dark")`, `setTheme("light")` และ `setTheme("system")` จาก `"recur"` ให้ผู้ใช้เลือกเอง แอปต้องจำค่าที่เลือกไว้เองด้วย `saveData`
- แอปที่ไม่ได้เขียนโหมดมืด หน้าตาเหมือนเดิมทุกอย่าง
- รูปและไอคอนไม่เปลี่ยนสีเอง ให้ใช้ `currentColor` ใน `<svg>`

## รายการยาวมาก

`<VirtualList>` สร้างเฉพาะแถวที่อยู่ใกล้จอ รายการ 100,000 แถวจึงใช้แรมและเวลาใกล้เคียงรายการสั้น

```tsx
import { VirtualList } from "recur";

<VirtualList className="list" items={people}>
  {(p, i) => <Row key={p.id} person={p} />}
</VirtualList>
```

- เขียนข้างในเหมือน `.map()` แต่**ต้องมี `key`**
- แต่ละแถวสูงไม่เท่ากันได้ ไม่ต้องบอกความสูง
- ตัวรายการเลื่อนเองถ้ามี `height` หรือถูกจำกัดความสูงด้วย flex หรือ grid ถ้าไม่จำกัด จะเลื่อนไปกับหน้า
- แถวที่เลื่อนพ้นจอถูกเก็บไป แต่ `useState` ที่เคยเปลี่ยนแล้วยังอยู่ เมื่อเลื่อนกลับมาค่ายังเดิม
- `useEffect` ของแถวจบเมื่อแถวพ้นจอ และเริ่มใหม่เมื่อกลับมา
- ช่องกรอกที่เก็บค่าเอง (`defaultValue`) และมีคนพิมพ์แล้ว จะไม่ถูกเก็บไป
- ปุ่ม Tab, การเลือกและคัดลอกข้อความ ข้ามแถวที่ยังไม่ได้สร้างได้ครบ
- เมื่อเพิ่มหรือลบแถวข้างบน สิ่งที่กำลังดูอยู่ไม่ขยับ
- `<VirtualList>` ที่ซ้อนอยู่ในแถวของอีกอัน สร้างทุกแถวตามปกติ
- รายการที่สูงรวมเกินราว 8 ล้าน px (เช่น 250,000 แถว แถวละ 32 px) ตำแหน่งเริ่มปัดเป็น px เต็ม ตัวหนังสืออาจขยับไม่เกิน 1 px

## เลือกข้อความและเมนูคลิกขวา

- ลากเมาส์เพื่อเลือกข้อความบนหน้า ดับเบิลคลิกเลือกคำ คลิกสามครั้งเลือกย่อหน้า Shift กับคลิกยืดออก
- Ctrl+C คัดลอก และ Ctrl+A เลือกทั้งหน้า ใช้ได้แม้คีย์บอร์ดอยู่ที่ภาษาไทย
- คลิกขวาได้เมนู ตัด คัดลอก วาง เลือกทั้งหมด เป็นภาษาไทยถ้า Windows เป็นภาษาไทย
- กันไม่ให้เลือกด้วย `user-select: none` ส่วนปุ่มเลือกไม่ได้อยู่แล้ว

เมนูของแอปเอง

```tsx
import { showMenu } from "recur";

<div onContextMenu={() => showMenu([
  { label: "แก้ไข", onSelect: () => edit(id) },
  "line",
  { label: "ลบ", onSelect: () => remove(id), disabled: locked },
])}>
```

- ใช้ลูกศร, Enter และ Esc ได้ และโปรแกรมอ่านหน้าจออ่านเมนูได้
- เมนูวาดในหน้าต่างของแอป จึงไม่ยื่นออกนอกหน้าต่าง และยังไม่มีเมนูซ้อนเมนู

## ช่องกรอกข้อความ

| ปุ่ม | ทำอะไร |
|---|---|
| ลูกศร, Home, End | เลื่อนทีละตัวอักษรที่ตาเห็น เช่น `กี่` นับเป็นหนึ่งตัว |
| Ctrl กับลูกศร | ข้ามทีละคำ ตัดคำไทยได้โดยไม่ต้องมีช่องว่าง |
| Shift กับปุ่มเลื่อน หรือลากเมาส์ | เลือกข้อความ |
| ดับเบิลคลิก / คลิกสามครั้ง | เลือกคำ / เลือกทั้งบรรทัด |
| Backspace | ลบทีละชั้น วรรณยุกต์ก่อน แล้วสระ แล้วพยัญชนะ |
| Delete | ลบทั้งตัวรวมสระและวรรณยุกต์ |
| Ctrl กับ A C X V Z Y | เลือกทั้งหมด คัดลอก ตัด วาง ย้อน ทำซ้ำ ใช้ได้แม้คีย์บอร์ดอยู่ที่ภาษาไทย |
| Enter | ส่งฟอร์ม หรือขึ้นบรรทัดใหม่ใน `textarea` |

- รองรับตัวช่วยพิมพ์ของระบบ (IME) ที่ประกอบตัวอักษรก่อนยืนยัน
- ช่องรหัสผ่านคัดลอกออกไม่ได้
- ย้อนได้ 100 ขั้น หรือรวมไม่เกิน 256 KB ต่อช่อง
- เส้นกะพริบหยุดเองเมื่อไม่ได้พิมพ์ราว 10 วินาที เพื่อไม่ให้แอปทำงานเปล่า

## รูปภาพ

```tsx
import photo from "./photo.jpg";

<img src={photo} alt="ทะเลตอนเช้า" width={320} />
```

- ใช้ไฟล์ `.png`, `.jpg` และ `.jpeg` ที่ติดไปในแอปตอน build
- Recur คลี่รูปเท่าขนาดที่แสดงจริง ไม่ใช่เต็มขนาดไฟล์
- รูปทั้งหมดใช้แรมรวมไม่เกินเพดาน ค่าเริ่มต้นคือ 24 MB
- ถ้ารูปบนจอรวมกันเกินเพดาน Recur ลดความละเอียดลงแทนการใช้แรมเพิ่ม
- รูปที่ต้องใช้แรมเกินเพดานตอนเปิด ตัวแปลแจ้งเป็น error

### รูปจากเน็ต และรูปที่ผู้ใช้เลือก

```json
{ "permissions": ["network:https://img.example.com", "dialog:open", "files:read", "files:write"] }
```

```tsx
import { deleteFile, keepImage, openImage } from "recur";

<img src="https://img.example.com/cat.jpg" alt="แมว" onLoad={() => setReady(true)} onError={(e) => setProblem(e.message)} />

openImage({
  onDone: (image) => setPhoto(image.src),        // มี name, width, height ด้วย
  onError: (e) => setProblem(e.message),         // กดยกเลิกได้ code "cancelled"
});

keepImage(image.src, "photos/1", { onDone: (src) => setPhoto(src), onError: (e) => setProblem(e.message) });
deleteFile("photos/1", { onError: (e) => setProblem(e.message) });
```

| `src` | มาจากไหน | สิทธิ์ |
|---|---|---|
| `photo` ที่ `import` มา | ติดไปกับแอป | ไม่ต้อง |
| `https://...` | เซิร์ฟเวอร์ | `network:` ของเซิร์ฟเวอร์นั้น และของที่ที่มันส่งต่อ |
| `image.src` | `openImage` ให้ผู้ใช้เลือกหนึ่งรูป **ใช้ได้จนปิดแอป** | `dialog:open` |
| `app:photos/1` | ไฟล์ในโฟลเดอร์ของแอป | `files:read` |

- **เก็บไว้ใช้ครั้งหน้า** ด้วย `keepImage(src, ชื่อ, { })` ทำสำเนาไว้ในโฟลเดอร์ของแอป แล้วได้ `app:ชื่อ` กลับมา ใช้กับรูปจากเน็ตได้ด้วย ต้องมี `files:read` กับ `files:write`
- **ชนิดที่เปิดได้:** JPEG (หมุนตามกล้องให้), PNG และ WebP แบบภาพนิ่ง ดูจากเนื้อไฟล์ ไม่ใช่ชื่อ
- **แอปไม่รู้ที่อยู่ไฟล์ของผู้ใช้** ได้แค่ชื่อไฟล์กับรูป
- **`onLoad`** มาเมื่อได้ไฟล์และรู้ขนาดแล้ว ถ้าไฟล์เสียข้างใน จะรู้ตอนวาดและ `onError` มาทีหลัง
- **ไม่บอก `width` กับ `height`** กล่องจะโตขึ้นเมื่อรูปมา ถ้าไม่อยากให้หน้ากระโดด ให้ตั้งขนาดใน CSS
- **โหลดพร้อมกัน 3 รูป** ที่เหลือรอคิว รูปเดียวกันโหลดครั้งเดียว รูปที่พลาดลองใหม่เมื่อถูกแสดงอีกครั้งหลังผ่านไป 3 วินาที
- **ไม่มีที่เก็บข้ามการเปิดแอป** เปิดแอปใหม่ต้องโหลดใหม่ ถ้าอยากเห็นตอนไม่มีเน็ต ให้ `keepImage`

### แรมและความปลอดภัยของรูปจากข้างนอก

- **ใช้เพดาน `imageMemory` เดียวกัน** กับรูปที่ติดมากับแอป ไฟล์ที่โหลดมาพักในไฟล์ชั่วคราวซึ่งหายเองเมื่อปิดแอป ไม่ค้างในแรม
- **คลี่รูปในโปรแกรมแยกที่ปิดทันที** ไฟล์ที่ทำมาแกล้งจึงทำให้แอปล้มไม่ได้ ตัวช่วยนี้มีเพดานแรม 88 MB และเวลา 10 วินาที ไม่ได้ข้อมูลหรือหน้าต่างของแอป
- บน Linux ตัวช่วยเปิดไฟล์อื่นและต่อเน็ตไม่ได้ **บน Windows กันได้น้อยกว่า** เขียนไฟล์ของผู้ใช้ไม่ได้ แต่ถ้ามีช่องโหว่ในตัวคลี่รูปจริง มันยังอ่านไฟล์หรือต่อเน็ตได้
- เซิร์ฟเวอร์ของรูปเห็น IP ของผู้ใช้ และรู้ว่าดูรูปไหนเมื่อไร เหมือนเปิดเว็บ

## แอปอัปเดตตัวเอง

`appVersion`, `checkUpdate` และ `installUpdate` อยู่ใน [UPDATE.md](UPDATE.md)

## ไอคอน svg

เขียนรูปทรงใน `.tsx` ได้เลย หรือ import ไฟล์ `.svg`

```tsx
import logo from "./logo.svg";

<svg className="icon" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
  <path d="M3 6h18M3 12h18M3 18h18" />
</svg>

<img src={logo} alt="โลโก้ร้าน" width={48} />
```

- รูปทรง: `path circle ellipse rect line polyline polygon` และจัดกลุ่มด้วย `g`
- สีพื้นและเส้น: `fill`, `stroke`, `stroke-width`, `stroke-linecap`, `stroke-linejoin`, `stroke-miterlimit`, `stroke-dasharray`, `stroke-dashoffset`, `fill-rule`, `fill-opacity`, `stroke-opacity`, `opacity`
- `transform` ใน svg: `translate scale rotate matrix skewX skewY`
- ใน `.tsx` เขียนได้ทั้ง `strokeWidth` และ `stroke-width`
- คมทุกขนาดหน้าจอ และไม่กินเพดานแรมของรูป เพราะวาดจากรูปทรงตรง ๆ
- ไอคอนที่ซ้ำกันหลายที่ อยู่ในโปรแกรมชุดเดียว

**เปลี่ยนสี:** เขียน `fill` หรือ `stroke` เป็น `currentColor` แล้วตั้ง `color` ใน CSS ให้ `<svg>` ใช้กับ `:hover` และ `transition` ได้ ส่วน `<img>` เปลี่ยนสีข้างในไม่ได้ เหมือนเบราว์เซอร์

**ให้โปรแกรมอ่านหน้าจออ่าน:** ใส่ `aria-label` หรือ `<title>` ถ้าไม่ใส่ ไอคอนจะถูกข้าม

**ยังไม่ได้** (ตัวแปลแจ้ง error ทุกข้อ)

- `linearGradient`, `url(#...)`, `text`, `image`, `use`, `mask`, `clipPath`, `filter`, `<animate>`
- รูปทรงที่เปลี่ยนตาม state ให้ใช้ `<svg>` คนละรูปแล้วเลือกด้วยเงื่อนไข ส่วน `width` กับ `height` เปลี่ยนได้
- `className` หรือ `onClick` กับรูปทรงข้างใน ให้ใส่ที่ `<svg>`
- `opacity` กับกลุ่มที่มีหลายรูปทรง หรือรูปทรงที่มีทั้งพื้นและเส้น ให้ใช้ `opacity` ใน CSS ของ `<svg>`
- เส้นของรูปทรงที่ถูกยืดด้านเดียว และ `preserveAspectRatio` แบบอื่น
- `width="100%"` ให้ตั้งใน CSS

## เก็บข้อมูลลงไฟล์

แอปอ่านและเขียนได้เฉพาะไฟล์ในโฟลเดอร์ของตัวเอง และต้องขอสิทธิ์ใน `recur.json` ก่อน

```json
{
  "id": "my-notes",
  "permissions": ["files:read", "files:write"]
}
```

```tsx
import { loadData, saveData } from "recur";

type Saved = { notes: string[] };

loadData<Saved>("notes.json", {
  onDone: (data, file) => setNotes(data.notes),
  onError: (e) => (e.code === "not_found" ? setNotes([]) : setProblem(e.message)),
});

saveData("notes.json", { notes }, { onError: (e) => setProblem(e.message) });
```

| ฟังก์ชัน | สิทธิ์ | `onDone` ได้อะไร |
|---|---|---|
| `loadData<ชนิด>(ชื่อ, { })` | `files:read` | ข้อมูลตามชนิด และ `FileInfo` |
| `saveData(ชื่อ, ข้อมูล, { })` | `files:write` | ไม่มี |
| `readText(ชื่อ, { })` | `files:read` | ข้อความ และ `FileInfo` |
| `writeText(ชื่อ, ข้อความ, { })` | `files:write` | ไม่มี |
| `deleteFile(ชื่อ, { })` | `files:write` | ไม่มี |
| `listFiles({ })` | `files:read` | รายชื่อไฟล์ `string[]` |

- เรียกได้ในปุ่มและใน `useEffect` คำตอบมาทีหลังเสมอ หน้าจอจึงไม่ค้างรอดิสก์
- ข้อมูลที่เก็บได้: `number`, `string`, `boolean`, รายการ และ `{ ... }` ของสิ่งเหล่านี้ เก็บเป็น JSON ธรรมดา
- `FileInfo` มี `recovered` (ไฟล์ล่าสุดเสีย นี่คือชุดก่อนหน้า) และ `readOnly` (แอปเดียวกันเปิดอยู่อีกหน้าต่าง หน้าต่างนี้จึงบันทึกไม่ได้)
- บันทึกไฟล์เดิมซ้ำเร็ว ๆ Recur อาจเขียนเฉพาะชุดล่าสุด ทุกคำสั่งยังได้คำตอบครบ
- ถ้าลืม `onError` ตัวแปลเตือน

### ข้อมูลไม่หายง่าย ๆ

- Recur เขียนไฟล์ใหม่ให้เสร็จข้าง ๆ ก่อน แล้วสลับเข้าแทนในขั้นเดียว ถ้าแอปถูกปิดกลางคันหรือดิสก์เต็ม ไฟล์เดิมยังอยู่
- เก็บชุดก่อนหน้าไว้หนึ่งชุด (`.recur-old`) ใช้เองเมื่อไฟล์ล่าสุดเสีย
- ไฟล์ที่เสียถูกเก็บไว้เป็น `.recur-damaged` ไม่ถูกลบทิ้ง
- รู้ว่าไฟล์เสียจากการที่อ่านเป็น JSON ไม่ได้ ถ้าตัวอักษรในข้อความเพี้ยนไปโดยที่ JSON ยังถูกรูปแบบ Recur ไม่รู้

### เมื่อเปลี่ยนชนิดของข้อมูลในแอปรุ่นใหม่

ไฟล์ของรุ่นเก่าจะได้ `mismatch` และไฟล์ไม่ถูกแตะ ให้ลองโหลดด้วยชนิดเก่าแล้วแปลง

```tsx
onError: (e) => {
  if (e.code === "mismatch") loadData<OldSaved>("notes.json", { onDone: (old) => ..., onError: ... });
}
```

### ชื่อไฟล์

ใช้ `/` แบ่งโฟลเดอร์ได้ เช่น `"2026/มกราคม.txt"` กติกาเดียวกันทุกระบบ

ใช้ไม่ได้: `..`, ขึ้นต้นด้วย `/`, ตัวอักษร `\ : * ? " < > |`, ชื่อที่ลงท้ายด้วยจุดหรือช่องว่าง, ชื่ออุปกรณ์ของ Windows เช่น `CON` กับ `NUL.txt` และไฟล์ที่เป็นลิงก์

Windows ถือว่า `A.txt` กับ `a.txt` เป็นไฟล์เดียวกัน แต่ Linux ไม่ใช่ ควรใช้ตัวเล็กทั้งหมด

## เปิดและบันทึกไฟล์ที่ผู้ใช้เลือก

แอปไม่เห็นไฟล์ในเครื่อง ผู้ใช้เลือกในหน้าต่างของระบบเอง แล้วแอปได้**เฉพาะไฟล์นั้น**

```json
{ "permissions": ["dialog:open", "dialog:save"] }
```

```tsx
import { noFile, openFile, saveFile, saveFileAs, type PickedFile } from "recur";

const [file, setFile] = useState<PickedFile>(noFile);

openFile({
  types: [".txt", ".md"],
  onDone: (file, text) => { setFile(file); setText(text); },
  onError: (e) => setProblem(e.message),
});

saveFile(file, text, { onDone: () => setSaved(true), onError: (e) => setProblem(e.message) });

saveFileAs("บันทึก.txt", text, { onDone: (file) => setFile(file), onError: (e) => setProblem(e.message) });
```

| ฟังก์ชัน | สิทธิ์ | ทำอะไร |
|---|---|---|
| `openFile({ types })` | `dialog:open` | ให้เลือกไฟล์ แล้วอ่านข้อความ |
| `saveFileAs(ชื่อที่แนะนำ, ข้อความ, { types })` | `dialog:save` | ให้เลือกที่เก็บ แล้วเขียน |
| `saveFile(file, ข้อความ, { overwrite })` | `dialog:save` | เขียนลงไฟล์ที่เลือกไว้แล้ว ไม่ถามซ้ำ |

- `PickedFile` มีแค่ `name` แอปไม่รู้ว่าไฟล์อยู่โฟลเดอร์ไหน และเก็บไว้ใช้หลังปิดแอปไม่ได้
- แอปที่มีทั้งสองสิทธิ์ เขียนทับไฟล์ที่ผู้ใช้เปิดได้โดยไม่ถามอีก
- ถ้าผู้ใช้กดยกเลิก `onError` ได้ `cancelled`
- ถ้าโปรแกรมอื่นแก้ไฟล์หลังจากเปิด `saveFile` ได้ `changed` และยังไม่เขียน จะเขียนทับต้องใส่ `overwrite: true`
- เปิดได้เฉพาะไฟล์ข้อความ UTF-8 หรือ UTF-16 ไฟล์ไทยเก่าแบบ TIS-620 หรือ Windows-874 ได้ `not_text`
- บันทึกแล้วรูปแบบเดิมของไฟล์คงอยู่ ทั้งวิธีขึ้นบรรทัดของ Windows และรหัสตัวอักษร
- เขียนไฟล์ใหม่ให้เสร็จก่อนแล้วสลับเข้าแทน จึงไม่เหลือไฟล์ครึ่ง ๆ แต่**ไม่มีชุดสำรอง** เหมือนไฟล์ในโฟลเดอร์ของแอป
- หน้าต่างเลือกไฟล์ทำงานเป็นโปรแกรมแยก แรมที่มันใช้จึงคืนทันทีเมื่อปิด
- บน Linux ต้องมี `zenity` หรือ `kdialog`

## ดึงข้อมูลจากอินเทอร์เน็ต

แอปต่อได้เฉพาะเซิร์ฟเวอร์ที่ประกาศไว้ใน `recur.json` ที่เหลือถูกปฏิเสธ ทั้งตอน build และทุกครั้งที่เรียก

```json
{
  "permissions": ["network:https://api.example.com"],
  "networkLimit": 1
}
```

```tsx
import { fetchJson, noTask, useState, type Task } from "recur";

type Rate = { quote: string; rate: number };

const [task, setTask] = useState<Task>(noTask);

setTask(
  fetchJson<Rate[]>("https://api.example.com/rates", {
    timeout: 15000,
    onDone: (rates, reply) => setRates(rates),
    onError: (e, status) => setProblem(e.message),
  }),
);

task.cancel();   // เลิกรอทันที ได้ onError ที่ code เป็น "cancelled"
```

| ฟังก์ชัน | `onDone` ได้อะไร |
|---|---|
| `fetchJson<ชนิด>(ที่อยู่, { })` | ข้อมูลตามชนิด และ `Reply` |
| `fetchText(ที่อยู่, { })` | ข้อความ และ `Reply` |

`Reply` มี `status` และ `url` (ที่อยู่ที่ตอบจริง หลังเซิร์ฟเวอร์ส่งต่อ)

| ตัวเลือก | คืออะไร |
|---|---|
| `method` | `"GET"` (ค่าเริ่มต้น), `"POST"`, `"PUT"`, `"PATCH"`, `"DELETE"` |
| `json` | ข้อมูลที่ส่งไปเป็น JSON |
| `text` | ข้อความที่ส่งไป ใช้พร้อม `json` ไม่ได้ |
| `headers` | เช่น `{ Accept: "text/plain" }` ค่าต้องเป็นตัวอักษรอังกฤษ ตัวเลข และเครื่องหมาย |
| `timeout` | รอได้กี่มิลลิวินาทีทั้งคำขอ ค่าเริ่มต้น 30,000 สูงสุด 600,000 |

ส่วนที่มาจากผู้ใช้ให้ห่อก่อนใส่ในที่อยู่: `` `https://api.example.com/find?q=${encodeURIComponent(word)}` ``

### กติกาความปลอดภัย

- **ประกาศทีละเซิร์ฟเวอร์** ไม่มี `*` และไม่ต้องใส่ `/` ข้างท้าย ถ้าไม่ใช่พอร์ตปกติให้ใส่พอร์ตด้วย เช่น `network:https://api.example.com:8443`
- **`https` เท่านั้น** ยกเว้น `http://localhost` และ `http://127.0.0.1` ในเครื่องเดียวกัน
- **ตรวจใบรับรองเสมอ** ด้วยรายชื่อที่ระบบของผู้ใช้เชื่อถือ ไม่มีตัวเลือกให้ปิด
- **เซิร์ฟเวอร์ส่งต่อไปที่อื่น** ตามได้ไม่เกิน 5 ครั้ง และเฉพาะที่ที่ประกาศไว้ ถ้าไปเซิร์ฟเวอร์อื่น `headers` ของแอปไม่ถูกส่งตามไป
- **ไม่มี cookie** และไม่ส่งรหัสของ Windows ให้ใคร
- **ไม่จดที่อยู่ ชื่อเซิร์ฟเวอร์ หรือเนื้อหาลง log** จดแค่ว่าพลาดเพราะอะไร

รหัสหรือ API key ที่เขียนไว้ในโค้ด คนที่ได้แอปไปแกะออกมาอ่านได้ จึงไม่ควรใส่

### จอไม่ค้าง

- คำขอทำงานนอกส่วนที่วาดหน้าจอ พร้อมกันได้ 4 ที่เหลือรอคิว
- ถ้าเรียกใน `useEffect` ให้คืน `() => task.cancel()` เพื่อเลิกเมื่อหน้านั้นหายไป
- ปิดหน้าต่างแล้วคำขอที่ค้างถูกทิ้ง ไม่รอคำตอบ
- ใช้เว็บช้าหรือเน็ตหลุดได้ ถ้าเก็บคำตอบล่าสุดด้วย `saveData` แล้วแสดงก่อน ดูตัวอย่างใน `examples/money`

### ชนิดของ JSON

- ช่องที่ประกาศไว้ต้องมีครบ ถ้าขาดหรือชนิดไม่ตรงได้ `mismatch` ช่องที่เกินมาไม่เป็นไร
- `null` ในช่องตัวเลขได้ `NaN` ส่วน `null` ในช่องข้อความได้ `mismatch` ถ้าเซิร์ฟเวอร์ส่งแบบนั้น ให้รับด้วย `fetchText`
- ชื่อช่องที่มีเครื่องหมาย เช่น `"first-name"` ยังรับไม่ได้
- อ่านได้เฉพาะ UTF-8

## คำสั่ง native: งานนานที่ไม่ทำให้จอค้าง

เขียนตัวงานด้วย Rust ในไฟล์ `native/mod.rs` ข้าง ๆ `src` แล้วประกาศชนิดใน TypeScript

```ts
import { command } from "recur";

// ข้อมูลเข้า, ผล, event (ไม่มีก็ได้)
export const countWords = command<{ text: string }, { words: number }, number>("words.count");
```

```rust
use super::commands::*;

pub fn words_count(input: WordsCountInput, job: &Job<WordsCountEvent>) -> Result<WordsCountOutput, Failure> {
    let mut words = 0;
    for (i, _) in input.text.split_whitespace().enumerate() {
        job.check()?;             // หยุดถ้าถูกยกเลิก
        job.latest(i as f64)?;    // บอกความคืบหน้า
        words += 1;
    }
    Ok(WordsCountOutput { words: words as f64 })
}
```

```tsx
const task = startTask(countWords, { text }, {
  onEvent: (n) => setProgress(n),
  onDone: (r) => setWords(r.words),
  onError: (e) => setProblem(e.message),
});
task.cancel();
```

- สิทธิ์ใน `recur.json` คือ `"command:words.count"` ต้องเขียนชื่อเต็ม ไม่มี `*`
- Recur สร้างชนิดฝั่ง Rust จากชนิดใน TypeScript ถ้าสองฝั่งไม่ตรงกัน build ไม่ผ่าน
- เก็บงานไว้ใน state ได้ด้วย `useState<Task>(noTask)`
- ทุกงานจบด้วย `onDone` หรือ `onError` อย่างใดอย่างหนึ่ง ครั้งเดียว
- หลัง `cancel()` จะไม่มี event หรือ `onDone` อีก และ `onError` ได้ `cancelled` เมื่องานหยุดจริง
- งานหยุดได้เมื่อเรียก `job.check()`, `job.send()` หรือ `job.latest()` งานที่ไม่เรียกเลยจะทำต่อจนจบ แต่ผลถูกทิ้ง
- `job.send(x)` ส่งครบทุกตัวตามลำดับ `job.latest(x)` ส่งเฉพาะตัวล่าสุด เหมาะกับแถบความคืบหน้า
- ถ้าโค้ด Rust panic งานนั้นได้ `crashed` แอปไม่ปิด
- `native/mod.rs` ใช้ได้เฉพาะไลบรารีมาตรฐานของ Rust ยังเพิ่ม crate อื่นไม่ได้

**สิทธิ์คุมว่าหน้าจอเรียกคำสั่งไหนได้ ไม่ได้คุมว่าโค้ด Rust ของคุณทำอะไร** โค้ดใน `native/` ทำได้ทุกอย่างที่โปรแกรมทั่วไปทำได้ จึงควรตรวจข้อมูลเข้าเองเสมอ

## รหัส error

`onError` ได้ `CommandError` ที่มี `code` ไว้ให้โค้ดเช็ก และ `message` ภาษาไทยไว้แสดง

| `code` | แปลว่า |
|---|---|
| `denied` | ไม่ได้ขอสิทธิ์นี้ไว้ |
| `not_found` | ไม่มีไฟล์นี้ |
| `bad_name` | ชื่อไฟล์ใช้ไม่ได้ |
| `damaged` | ไฟล์เสีย และไม่มีชุดก่อนหน้าที่ใช้ได้ |
| `mismatch` | ข้อมูลไม่ตรงกับชนิดที่บอก |
| `too_large`, `too_deep` | ใหญ่หรือซ้อนลึกเกินเพดาน |
| `disk_full` | พื้นที่เต็ม |
| `in_use` | แอปเปิดอยู่อีกหน้าต่าง |
| `busy` | คิวเต็ม |
| `cancelled` | ถูกยกเลิก |
| `crashed` | โค้ดของคำสั่ง panic |
| `closing` | แอปกำลังปิด |
| `changed` | โปรแกรมอื่นแก้ไฟล์ที่เลือกไว้ หรือไฟล์ถูกเปลี่ยนเป็นอย่างอื่น |
| `not_text`, `not_file` | สิ่งที่เลือกไม่ใช่ข้อความ หรือไม่ใช่ไฟล์ธรรมดา |
| `no_file` | ยังไม่ได้เลือกไฟล์ |
| `read_only`, `no_access` | ไฟล์อ่านได้อย่างเดียว หรือระบบไม่ให้เข้าถึง |
| `dialog_open`, `no_dialog` | หน้าต่างเลือกไฟล์เปิดอยู่แล้ว หรือเปิดไม่ได้ |
| `unavailable`, `io` | เปิดโฟลเดอร์ หรืออ่านเขียนไม่ได้ |
| `no_connection` | ต่อเน็ตไม่ได้ หาเซิร์ฟเวอร์ไม่พบ หรือสายหลุดกลางคัน |
| `timeout` | ไม่ได้คำตอบในเวลาที่ตั้ง |
| `http` | เซิร์ฟเวอร์ตอบว่าทำให้ไม่ได้ ดูเลขที่ `status` เช่น 404 |
| `certificate` | ยืนยันตัวตนของเซิร์ฟเวอร์ไม่ได้ |
| `redirected` | เซิร์ฟเวอร์ส่งต่อไปที่ที่ไม่ได้ประกาศ หรือส่งต่อหลายครั้งเกินไป |
| `bad_answer` | อ่านคำตอบไม่ได้ |
| `bad_address`, `bad_header` | ที่อยู่หรือ `headers` ใช้ไม่ได้ |
| `not_image` | ไม่ใช่รูป JPEG, PNG หรือ WebP หรือไฟล์เสีย |
| `bad_signature`, `bad_update` | ไฟล์อัปเดตไม่ได้มาจากผู้ทำแอป หรือเสีย หรือเป็นของแอปอื่น |
| `no_update` | ไม่มีรุ่นที่ใหม่กว่า |
| `not_installed` | แอปไม่ได้ลงด้วยตัวติดตั้ง จึงอัปเดตเองไม่ได้ |
| `blocked`, `install_failed` | Windows ไม่ยอมให้ตัวติดตั้งทำงาน หรือติดตั้งไม่สำเร็จ แอปเดิมยังอยู่ |
| `not_in_dev` | คำสั่ง Rust ใน `native/` ใช้ใน `recur dev` ไม่ได้ ใช้ `recur run` แทน |

คำสั่งของแอปเองใส่รหัสอื่นได้ด้วย `Failure::new("code", "ข้อความ")`

## เพดาน

| อะไร | เพดาน | เกินแล้ว |
|---|---|---|
| ไฟล์หนึ่งไฟล์ หรือข้อมูลเข้าออกหนึ่งคำสั่ง | 4 MB (ตั้งด้วย `fileLimit`) | `too_large` |
| ข้อมูลซ้อนกัน | 64 ชั้น | `too_deep` |
| คำสั่ง native ที่ค้างอยู่ | 64 ทำพร้อมกัน 2 | `busy` |
| คำสั่งไฟล์ที่ค้างอยู่ | 256 หรือรวม 32 MB ทำทีละคำสั่งตามลำดับ | `busy` |
| event ที่หน้าจอยังไม่รับ | 64 ต่องาน | `job.send` รอ |
| รายชื่อไฟล์ | 1,000 ชื่อ | `too_large` |
| คำตอบจากเน็ตหนึ่งครั้ง หลังคลายการบีบอัด | 4 MB (ตั้งด้วย `networkLimit` สูงสุด 64) | `too_large` |
| คำขอเน็ตที่ค้างอยู่ | 64 ทำพร้อมกัน 4 | `busy` |
| เวลาของหนึ่งคำขอ | 30 วินาที (ตั้งด้วย `timeout` สูงสุด 10 นาที) เริ่มต่อสายไม่เกิน 10 วินาที | `timeout` |

| รูปจากข้างนอกหนึ่งไฟล์ | 32 MB, ด้านละ 30,000 จุด, รวม 120 ล้านจุด | `too_large` |
| แรมตอนคลี่รูปหนึ่งรูป (ในโปรแกรมแยก) | 64 MB WebP ต้องคลี่ทั้งรูป ลองแล้ว 12 ล้านจุดได้ 20 ล้านจุดไม่ได้ ส่วน JPEG ลองถึง 81 ล้านจุด | `not_image` |
| ตัวติดตั้งที่ใช้อัปเดต | 512 MB | `bad_update` |

จำนวนไฟล์และพื้นที่รวมของแอปยังไม่มีเพดาน

## ตอนปิดแอป

1. ถ้ากำลังบันทึกอยู่ หน้าต่างรอให้เสร็จก่อน ไม่เกิน 5 วินาที
2. ถ้าบันทึกพลาดระหว่างนั้น หรือเพิ่งพลาดไปไม่ถึง 1.5 วินาที หน้าต่างยังอยู่ให้เห็นข้อความ กดปิดอีกครั้งคือปิดเลย
3. ฟังก์ชันเก็บกวาดของ `useEffect` ทำงาน และสั่งบันทึกครั้งสุดท้ายได้ (ต่างจากเบราว์เซอร์)
4. งาน native ถูกสั่งหยุด รอไม่เกิน 2 วินาที แล้วโปรแกรมจบ

## log

- อยู่ที่โฟลเดอร์ `logs` ของแอป ไม่เกินราว 512 KB และมีเฉพาะแอปที่มี `id`
- จดการปฏิเสธสิทธิ์ การอ่านเขียนที่พลาด และ `console.log`, `warn`, `error`
- ไม่จดชื่อไฟล์ เนื้อหา หรือที่อยู่ของโฟลเดอร์
- ใน `console.log` คำที่เขียนไว้ในโค้ดแสดงตามจริง ข้อความอื่นกลายเป็น `[ซ่อน 10 ตัวอักษร]` และตัวเลขตั้งแต่หนึ่งล้านถูกซ่อน เพราะอาจเป็นเบอร์โทรหรือเลขบัตร
- ในหน้าต่างคำสั่งตอนพัฒนา เห็นข้อความเต็ม
- โค้ด Rust ใน `native/` ที่เขียน log เอง Recur ไม่ได้กรองให้

## แก้แล้วเห็นผลทันที: `recur dev`

```sh
recur dev my-app
```

เปิดแอปค้างไว้ แล้วแก้ไฟล์ `.tsx`, `.css`, รูป หรือ `recur.json` พอบันทึก หน้าต่างเปลี่ยนตามเอง **ไม่ต้องมี Rust ในเครื่อง** และไม่ต้อง build

| แก้อะไร | สิ่งที่อยู่ในแอปตอนนั้น |
|---|---|
| CSS หรือรูป | อยู่ครบ |
| โค้ดใน `.tsx` | `useState`, ข้อความที่พิมพ์ค้าง, ช่องที่เลือกอยู่ และตำแหน่งเลื่อน อยู่ครบ |
| ชื่อหรือชนิดของ state ตัวหนึ่ง | เฉพาะตัวนั้นเริ่มใหม่ |
| ค่าเริ่มต้นของ state | ยังใช้ค่าเดิมที่เปิดอยู่ กด Ctrl+Shift+R เพื่อเห็นค่าใหม่ |
| โค้ดใน `useEffect` | effect ตัวที่แก้ (หรือที่ใช้ฟังก์ชันที่แก้) เก็บกวาดแล้วทำงานใหม่ ตัวอื่นไม่ทำซ้ำ |
| `recur.json` | แอปเริ่มใหม่ทั้งหมดในหน้าต่างเดิม |

- **Ctrl+Shift+R** ในหน้าต่างของแอปคือเริ่มแอปใหม่
- **เขียนผิด** แอปยังเป็นแบบก่อนแก้ มีแถบแดงข้างล่างบอกบรรทัด และหายเองเมื่อแก้ถูก
- **ข้อมูลของแอป** ตอนพัฒนาเก็บแยกในโฟลเดอร์ `<id>.dev` จึงไม่ปนกับของที่ใช้จริง
- **ยังทำไม่ได้:** คำสั่ง Rust ใน `native/` (ได้ `not_in_dev`) แอปที่ใช้ส่วนนี้ให้ลองด้วย `recur run`
- **ช้ากว่าแอปจริง** เพราะอ่านโค้ดไปทำไป จึงไม่ควรวัดแรมหรือความเร็วจากตรงนี้ แรมจะเพิ่มราว 50 KB ทุกครั้งที่บันทึก และคืนเมื่อปิด
- แอปที่ได้จาก `recur build` ไม่มีส่วนนี้ติดไป และ `recur dev` ไม่ได้เปิดพอร์ต

## recur.json

| ชื่อ | คืออะไร |
|---|---|
| `title`, `width`, `height` | ชื่อและขนาดหน้าต่าง |
| `entry` | ไฟล์หลัก ค่าเริ่มต้นคือ `src/App.tsx` |
| `titleBar` | `"system"` (ค่าเริ่มต้น) หรือ `"custom"` คือแอปวาดแถบหัวหน้าต่างเอง ดู [WINDOW.md](WINDOW.md) |
| `imageMemory` | เพดานแรมของรูป หน่วย MB ค่าเริ่มต้น 24 |
| `id` | ชื่อของแอปที่ไม่เปลี่ยน ใช้เป็นชื่อโฟลเดอร์เก็บข้อมูล ถ้าเปลี่ยน แอปจะไม่เห็นข้อมูลเดิม |
| `permissions` | สิ่งที่แอปทำได้ ไม่เขียนคือทำไม่ได้ |
| `update` | ที่อยู่และกุญแจสำหรับอัปเดตตัวเอง ดู [UPDATE.md](UPDATE.md) |
| `fileLimit` | เพดานของไฟล์หนึ่งไฟล์ หน่วย MB ค่าเริ่มต้น 4 สูงสุด 64 |
| `networkLimit` | เพดานของคำตอบจากเน็ตหนึ่งครั้ง หน่วย MB ค่าเริ่มต้น 4 สูงสุด 64 |
| `version` | เลขรุ่น เช่น `"1.2.0"` เลข 1 ถึง 4 ตัว ต้องมีเมื่อทำตัวติดตั้ง |
| `publisher` | ชื่อผู้พัฒนาที่ผู้ใช้เห็นตอนติดตั้ง |
| `icon` | รูป PNG สี่เหลี่ยมจัตุรัส ด้านละ 256 จุดขึ้นไป ใช้กับไฟล์โปรแกรม หน้าต่าง และเมนู Start บน Windows |
| `screenReader` | `false` คือตัดส่วนต่อกับโปรแกรมอ่านหน้าจอออก ไฟล์เล็กลง แต่คนที่ต้องฟังแทนการมองจะใช้แอปไม่ได้ |

ตัวติดตั้งและการเซ็นชื่ออยู่ใน [INSTALLER.md](INSTALLER.md)

## โค้ดในปุ่มและฟังก์ชัน

- ชนิด: `number`, `string`, `boolean`, `T[]`, `{ ... }`, ฟังก์ชัน, `"a" | "b"` และ `type` / `interface`
- `const`, `if` / `else`, `return`, `? :`, `&&`, `||`, `!`, คำนวณ, เทียบด้วย `===`
- ข้อความแบบ `` `สวัสดี ${name}` `` และการต่อด้วย `+`
- `[...items, x]` และ `{ ...item, done: true }`
- รายการ: `map filter reduce some every findIndex includes indexOf concat slice join length`
- ข้อความ: `length includes startsWith endsWith trim toUpperCase toLowerCase`
- ตัวเลข: `toFixed`, `String(n)`, `Number(s)`, `isNaN`, `Math.floor ceil round trunc abs sqrt min max pow PI`
- เวลา: `setTimeout`, `setInterval`, `clearTimeout`, `clearInterval`, `Date.now()`
- `Array.from({ length: n }, (_, i) => ...)` และ `console.log`

ยังไม่มี: `null` / `undefined` (นอกจากใน `useRef<HTMLElement>(null)`), เปลี่ยนค่าตัวแปร, `for` / `while`, `switch`, `class`, `useMemo` และแพ็กเกจ npm

เงื่อนไขต้องเป็น boolean จริง ๆ เขียน `n > 0 && ...` ไม่ใช่ `n && ...`

ค่าใน `"a" | "b"` ใช้เป็น string ธรรมดา Recur ไม่ตรวจว่าสะกดตรงกับตัวเลือกไหม

## CSS

- selector: แท็ก, `.class`, `*`, ช่องว่าง (ลูกหลาน), `>` (ลูกโดยตรง), จุลภาค
- สถานะ: `:hover`, `:active`, `:disabled`, `:focus`, `:focus-visible`, `:focus-within`, `:checked`
- ตัวแปรใน `:root` กับ `var(--x)`
- `@font-face` กับไฟล์ `.ttf` หรือ `.otf`
- หน่วย: `px`, `%`, `rem`, `vw`, `vh`
- `@media` และ `@keyframes` ดูหัวข้อถัดไป

| กลุ่ม | property |
|---|---|
| จัดหน้า | `display` (block, flex, grid, inline, inline-block, inline-flex, inline-grid, none), `flex*`, `justify-*`, `align-*`, `place-*`, `gap` |
| ตาราง | `grid-template-columns`, `grid-template-rows`, `grid-template-areas`, `grid-auto-*`, `grid-column`, `grid-row`, `grid-area` กับ `fr`, `minmax()`, `repeat()`, `auto-fill`, `auto-fit`, `fit-content()` |
| ตำแหน่ง | `position` (static, relative, absolute, fixed, sticky), `top`, `right`, `bottom`, `left`, `inset`, `z-index` |
| เงาและความโปร่ง | `box-shadow` (หลายชั้นและ `inset` ได้), `opacity` |
| ขยับ | `transform` เฉพาะ `translate`, `translateX`, `translateY`, `scale` และ `rotate` กับ `<svg>` |
| เปลี่ยนอย่างนุ่มนวล | `transition*` กับสี ขนาด ระยะ มุม เงา `opacity` และ `transform` จังหวะ `linear`, `ease*`, `cubic-bezier()`, `steps()` |
| ภาพเคลื่อนไหว | `animation` และแบบแยก: `-name`, `-duration`, `-delay`, `-timing-function`, `-iteration-count`, `-direction`, `-fill-mode`, `-play-state` |
| ขนาด | `width`, `height`, `min-*`, `max-*`, `box-sizing` |
| ระยะห่าง | `margin*`, `padding*` |
| ขอบ | `border*` (เส้นทึบ), `border-radius`, `outline*` |
| สี | `color`, `background`, `background-color`, `background-image` (สีเดียวหรือไล่สี), `accent-color` |
| ตัวอักษร | `font-size`, `font-weight`, `font-family`, `font-style`, `line-height`, `letter-spacing`, `text-align`, `text-decoration`, `white-space`, `overflow-wrap` |
| รูป | `object-fit` |
| อื่น ๆ | `overflow*`, `cursor`, `pointer-events`, `user-select`, `app-region` |

ยังไม่มี: `conic-gradient`, `rotate()` กับกล่องที่ไม่ใช่ `<svg>`, `transform-origin`, `background-size`, รูปใน `background`, `filter`, `text-shadow`, `order`, `subgrid`, การตั้งชื่อเส้นของ grid, `vertical-align`, `::before`

- `transition` ทำงานเมื่อค่าทั้งสองฝั่งเป็นหน่วยเดียวกัน เช่น `0%` ไป `50%` ส่วนจาก `auto` เปลี่ยนทันที
- ถ้าผู้ใช้ปิดภาพเคลื่อนไหวใน Windows `transition` จะเปลี่ยนทันที
- เบราว์เซอร์มีกติกาย่อยของ `position` อีกสามข้อที่ Recur ต่างไป ดูท้ายหน้านี้

### ภาพเคลื่อนไหว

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

**เลือกอย่างไรให้เบา:** `transform`, `opacity` และสี วาดใหม่เฉพาะส่วนที่ขยับ ส่วน `width`, `height`, `margin` และ `top` ทำให้ต้องจัดหน้าใหม่และวาดทั้งหน้าต่างทุกภาพ ตัวเลขอยู่ใน [MEMORY.md](MEMORY.md)

**ยังไม่ได้:** ขยับสีของการไล่สี, `rotate()` กับกล่องที่ไม่ใช่ `<svg>`, `animation-timeline`, `animation-composition`, จังหวะ `linear(...)`, `display` ใน `@keyframes` และเหตุการณ์ `onAnimationEnd`

ใน `@keyframes` ชุดเดียวกัน ทุกช่วงต้องบอกด้านเดียวกันครบ เช่น ช่วงหนึ่งมี `inset` อีกช่วงมีแค่ `top` ตัวแปลจะแจ้ง error

### ไล่สี

```css
.hero { background: linear-gradient(135deg, #0369a1, #0ea5e9 45%, #fbbf24); }
.glow { background: radial-gradient(circle at 30% 30%, #ffffff, transparent 60%), #1e293b; }
```

- `linear-gradient`, `radial-gradient` และแบบ `repeating-` ซ้อนหลายชั้นได้
- ทิศทางเป็นมุมหรือ `to right`, `to bottom right` และบอกตำแหน่งสีเป็น `%` หรือ `px`
- `radial-gradient` ใช้ `circle`, `ellipse`, `closest-side` ฯลฯ ขนาดเอง และ `at x y`
- **ยังไม่ได้:** `conic-gradient`, `in oklch`, จุดกึ่งกลางที่ไม่มีสี, ไล่สีในตัวอักษร และไล่สีในเส้นขอบ

### ปรับตามขนาดหน้าต่าง

```css
@media (max-width: 700px) { .cards { grid-template-columns: 1fr; } }
@media (min-width: 1200px) and (orientation: landscape) { .side { width: 320px; } }
@media (400px <= width < 900px) { ... }
```

- เงื่อนไข: `width`, `height` (รวม `min-` กับ `max-` และเครื่องหมาย `<` `<=` `>` `>=`), `orientation`, `prefers-reduced-motion`, `prefers-color-scheme`
- เปลี่ยนตัวแปรใน `:root` ข้างใน `@media` ได้
- รวมด้วย `and` และจุลภาค ซ้อน `@media` ในกันได้ หน่วย `px`, `rem` และ `em`
- **ยังไม่ได้:** `not`, `or`, `print`, `hover`, `prefers-contrast`, เปลี่ยนตัวแปรในที่อื่นนอกจาก `:root` และ `@container`

ค่าเริ่มต้นของแต่ละแท็ก (เช่น margin ของ `h1`) ตั้งตามเบราว์เซอร์

## ปุ่ม Tab และโปรแกรมอ่านหน้าจอ

- Tab กับ Shift+Tab เลื่อนไปตามลำดับในโค้ด ข้ามปุ่มที่ปิดอยู่ และมีเส้นบอกว่าอยู่ที่ไหน
- Enter และ Space กดปุ่มหรือกล่องติ๊กได้
- โปรแกรมอ่านหน้าจอเห็นหัวข้อ ปุ่ม ช่องกรอก กล่องติ๊ก รูปที่มี `alt` และข้อความใน `aria-live`
- รายการที่เลื่อนได้และสร้างด้วย `.map()` ถูกบอกเป็นรายการ พร้อมจำนวนแถวและลำดับของแต่ละแถว
- โปรแกรมอ่านหน้าจอเห็นเฉพาะส่วนที่อยู่ใกล้จอ เพื่อประหยัดแรม แถวไกลจะเห็นเมื่อเลื่อนไปถึง แต่สิ่งที่ Tab เลือกอยู่เห็นเสมอ
- `tabIndex` ใช้เพิ่มหรือตัดออกจากลำดับ ตัวเลขมากกว่า 0 ไม่ได้จัดลำดับใหม่

## ต่างจากเบราว์เซอร์ตรงไหน

- **กล่องที่ขยับด้วย `transform`** หยุดที่จุดเต็มของจอ การขยับช้ามากจึงเห็นเป็นก้าวละ 1 จุด ส่วนรูปใน `<svg>` ขยับได้ละเอียดกว่านั้น
- **`rotate()`** หมุนเฉพาะรูปใน `<svg>` ถ้าใส่พื้นหลัง ขอบ หรือเงาให้ `<svg>` ส่วนนั้นไม่หมุน
- **การหมุนและย่อขยาย** ใช้กลางกล่องเป็นจุดหมุนเสมอ
- **ไล่สีของ `body`** คลุมทั้งหน้าต่างผืนเดียว ส่วนเบราว์เซอร์วาดซ้ำเมื่อเนื้อหาสั้นกว่าหน้าต่าง
- **`transition` ตอนปรับขนาดหน้าต่าง** ค่าที่เปลี่ยนเพราะ `@media` เปลี่ยนทันที
- **`position: fixed` ในกล่องที่มี `transform`** ยึดกับหน้าต่าง ส่วนเบราว์เซอร์ยึดกับกล่องนั้น
- **`position: absolute` ที่เป็นลูกของ grid** ยึดกับทั้งกล่อง ไม่ใช่ช่องที่ระบุด้วย `grid-column` หรือ `grid-row`
- **`position: absolute` ที่ไม่บอก `top` หรือ `left` และอยู่กลางประโยค** เริ่มที่ต้นบรรทัด ไม่ใช่ต่อท้ายคำ
- **เลือกข้อความด้วยคีย์บอร์ด** บนหน้ายังไม่ได้ นอกจาก Ctrl+A ใช้เมาส์แทน
- **ปุ่มและช่องกรอกใช้ฟอนต์ของแอป** ไม่ใช่ฟอนต์ระบบ
- **ฟอนต์** มี Sarabun ตัวปกติและตัวหนามาให้ ตัวเอียงได้จากการเอนตัวปกติ ตัวอักษรที่ Sarabun ไม่มี เช่น จีน ญี่ปุ่น และ emoji ใช้ฟอนต์ของเครื่องผู้ใช้ หน้าตาจึงต่างกันได้ในแต่ละเครื่อง
- **ภาษาที่เขียนจากขวาไปซ้าย** ยังไม่รองรับ
- **รูป** ยังไม่มี gif, ภาพเคลื่อนไหวใน WebP, HEIC, AVIF, `srcSet`, `loading="lazy"`, `data:` และการส่งรูปขึ้นเซิร์ฟเวอร์ รูปที่ `import` ใช้ได้เฉพาะ PNG กับ JPEG
- **ตัววาด GPU** ยังวาดรูป svg ไล่สี เงา และ `opacity` ไม่ได้ ถ้าแอปใช้ ตัวแปลจะไม่ยอม build แบบ `--painter gpu`
- **`localStorage` และ `fetch`** ไม่มี ใช้ `saveData` กับ `fetchJson` แทน ยังไม่มี WebSocket, การรับทีละส่วน, cookie และการอ่านเนื้อหาของคำตอบที่เป็น error
- **ไฟล์ของผู้ใช้** เปิดได้ทีละไฟล์ เฉพาะข้อความและรูป ยังเลือกหลายไฟล์ ทั้งโฟลเดอร์ หรือไฟล์ชนิดอื่นไม่ได้
- **ช่องบรรทัดเดียว** เริ่มช้าเมื่อข้อความยาวเกินราว 10 KB ถ้าต้องการข้อความยาวให้ใช้ `textarea` ซึ่งลองถึง 1 MB แล้วยังเร็ว
- **`<label>`** ต้องครอบช่องไว้ข้างใน ยังใช้ `htmlFor` ไม่ได้
