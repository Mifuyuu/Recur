# ภาษาที่ใช้ได้

หลักสำคัญ: อะไรที่ยังไม่รองรับ ตัวแปลจะบอกเป็น error พร้อมบรรทัดและวิธีแก้ ไม่ข้ามไปเงียบ ๆ
ข้อยกเว้นที่ตัวแปลมองไม่เห็นอยู่[ท้ายหน้านี้](#ต่างจากเบราว์เซอร์ตรงไหน)

เรื่องที่มีหน้าของตัวเอง

- **หน้าจอ:** [CSS](reference/css.md), [Tailwind CSS](guide/tailwind.md), [โหมดมืด](guide/dark-mode.md), [รูปภาพ](guide/images.md), [ไอคอน svg](guide/icons.md), [รายการยาวมาก](guide/long-lists.md), [ช่องกรอก](guide/fields.md), [เมนูคลิกขวา](guide/menus.md), [แถบหัวหน้าต่าง](WINDOW.md), [คอมโพเนนต์พร้อมใช้](components/start.md)
- **โค้ด:** [useRef](guide/ref.md), [async และ await](guide/async.md), [งานหนักด้วย Rust](guide/native.md), [แพ็กเกจ](guide/packages.md)
- **ข้อมูล:** [ไฟล์ของแอป](guide/files.md), [ไฟล์ที่ผู้ใช้เลือก](guide/picked-files.md), [อินเทอร์เน็ต](guide/network.md), [วันที่และเวลา](guide/dates.md), [คลิปบอร์ดและลิงก์เว็บ](guide/clipboard.md)
- **อ้างอิง:** [recur.json](reference/recur-json.md), [รหัส error และเพดาน](reference/errors.md), [recur dev](guide/dev.md), [ระบบที่รองรับ](SUPPORT.md)
- **แจกแอป:** [ตัวติดตั้ง Windows](INSTALLER.md), [อัปเดตตัวเอง](UPDATE.md)

## คอมโพเนนต์

- ฟังก์ชันที่ชื่อขึ้นต้นด้วยตัวใหญ่และ return JSX
- props ต้องบอกชนิด ใส่ `?` กับค่าเริ่มต้นได้ และรับ `children: ReactNode` ได้
- props ที่ใส่ `?` แล้วไม่มีค่าเริ่มต้น เป็น `undefined` เมื่อไม่ได้ส่งมา ดู [ค่าที่อาจไม่มี](#ค่าที่อาจไม่มี-null-และ-undefined)
- `useState` และ `useReducer` ทำงานเหมือน React รวมทั้ง `setX(old => new)`, ตัวตั้งค่าเริ่มต้นแบบฟังก์ชัน และ state ที่ติดกับ `key`
- `useEffect` พร้อมฟังก์ชันเก็บกวาดและรายการ `[ ]` ทำงานตามลำดับเดียวกับ React
- `useMemo` และ `useCallback` เก็บค่าและฟังก์ชันไว้จนกว่ารายการ `[ ]` จะเปลี่ยน
- `useRef` ทั้งแบบเก็บค่าและแบบชี้ไปที่แท็ก และ `useWindow` ที่บอกว่าหน้าต่างเต็มจอหรือกำลังใช้อยู่ไหม
- `createContext` / `useContext` พร้อม `<MyContext.Provider value={...}>` (หรือ `<MyContext value={...}>`) และค่าเริ่มต้น
- Custom hook: ฟังก์ชันระดับบนสุดที่ชื่อขึ้นต้นด้วย `use` ตามด้วยตัวใหญ่ (เช่น `useCounter`) เรียก hook ทุกตัวข้างบนหรือ custom hook อื่นได้
- `{ok && <A />}`, `{ok ? <A /> : <B />}`, `return null`, `<>...</>`, `.map()` กับ `key`
- แยกหลายไฟล์ด้วย `import` / `export` ได้

## แท็ก

- กล่อง: `div p h1 h2 h3 h4 h5 h6 ul ol li hr pre section header footer main nav article aside form`
- ในบรรทัดข้อความ: `span strong b em i small code label br`
- ควบคุม: `button input textarea`
- รูป: `img` และ `svg`

ข้อความกับแท็กอยู่บรรทัดเดียวกันได้ เช่น `<p>สวัสดี <strong>คุณ</strong> ครับ</p>`

## แอตทริบิวต์

| ใช้กับ | มีอะไร |
|---|---|
| ทุกแท็ก | `id`, `className`, `key`, `ref`, `onClick`, `onDoubleClick`, `onContextMenu`, `onMouseDown`, `onMouseUp`, `onMouseMove`, `onMouseEnter`, `onMouseLeave`, `onKeyDown`, `onKeyUp`, `onFocus`, `onBlur`, `onScroll`, `tabIndex`, `style`, `role`, `aria-label`, `aria-live`, `aria-checked`, `aria-pressed`, `aria-selected`, `aria-expanded`, `aria-valuenow`, `aria-valuemin`, `aria-valuemax` |
| `label` | `htmlFor` (เชื่อมไปยัง `id` ของช่องควบคุม) |
| `input` | `type` (text, search, email, url, tel, password, checkbox, radio, range), `value`, `defaultValue`, `onChange`, `placeholder`, `maxLength`, `readOnly`, `disabled`, `autoFocus` |
| กล่องติ๊ก | `checked`, `defaultChecked`, `onChange`, `disabled`, `autoFocus` |
| ปุ่มเลือก (radio) | `name`, `value`, `checked`, `defaultChecked`, `onChange`, `disabled`, `autoFocus` |
| แถบเลื่อน (range) | `min`, `max`, `step`, `value`, `defaultValue`, `onChange`, `disabled`, `autoFocus` |
| `textarea` | เหมือน `input` และมี `rows` |
| `button` | `type` (submit, button), `disabled`, `autoFocus`, `windowButton` ดู [WINDOW.md](WINDOW.md) |
| `form` | `onSubmit` |
| `img` | `src`, `alt`, `width`, `height`, `onLoad`, `onError` |
| `svg` | `viewBox`, `width`, `height`, `fill`, `stroke`, `strokeWidth` และเพื่อน, `preserveAspectRatio`, `aria-hidden` |

- `style={{ ... }}` ใช้กำหนด[ขนาด ตำแหน่ง และสีจากค่าในโค้ด](reference/css.md#ค่าจากโค้ดของคุณ) อย่างอื่นให้ใส่ใน class
- `email`, `url` และ `tel` พิมพ์ได้เหมือน `text` แต่ไม่ตรวจว่าเขียนถูกรูปแบบ
- เหตุการณ์มี `preventDefault()` และ `stopPropagation()`
- เหตุการณ์เมาส์ (`MouseEvent`) มี `clientX`, `clientY`, `button` (0 ซ้าย, 1 กลาง, 2 ขวา), `shiftKey`, `ctrlKey`, `altKey`, `metaKey`
- `onChange` มี `e.target.value` กับ `e.target.checked`
- `onKeyDown` และ `onKeyUp` มี `key`, `shiftKey`, `ctrlKey`, `altKey`, `metaKey`, `repeat`
- `onScroll` (`UIEvent`) มี `e.currentTarget` / `e.target` `scrollTop`, `scrollLeft`, `scrollHeight`, `scrollWidth`, `clientHeight`, `clientWidth`

## โค้ดในปุ่มและฟังก์ชัน

- ชนิด: `number`, `string`, `boolean`, `T[]`, `{ ... }`, ฟังก์ชัน, `"a" | "b"`, `enum` และ `type` / `interface`
- `const`, `let`, `if` / `else`, `switch`, `return`, `? :`, `&&`, `||`, `??`, `?.`, `!`, คำนวณ, เทียบด้วย `===`
- แกะค่า: `{ a, b } = obj` และ `[a, b, ...rest] = xs` (รวมถึงการข้ามช่องและค่าเริ่มต้น)
- วนซ้ำ: `for (const x of xs)`, `for (const k in obj)`, `for (let i = 0; ...)`, `while`, `do ... while`, `break`, `continue`
- เปลี่ยนค่าตัวแปรที่ประกาศด้วย `let`: `=`, `+=`, `++` และเพื่อน
- ข้อความแบบ `` `สวัสดี ${name}` `` และการต่อด้วย `+`
- `[...items, x]`, `{ ...item, done: true }` และ `{ ...item, ...changes }`
- รายการ: `xs[i]`, `map filter reduce some every find findIndex flatMap forEach includes indexOf at concat slice join toSorted toReversed length`
- ออบเจกต์: `Object.keys`, `Object.values` และ `Object.entries` ใน `for...of` เรียงตามลำดับช่องในชนิด ถ้ามีออบเจกต์ที่เขียนไว้คนละลำดับ `recur check` จะแจ้งให้แก้ ส่วนข้อมูลจากไฟล์ อินเทอร์เน็ต และ `props` ก็เรียงตามชนิดเช่นกัน และช่องที่เป็น `undefined` จะไม่ถูกนับ
- คอลเลกชัน: `Set<T>` (`has`, `add`, `delete`, `clear`, `size`, `values`, `forEach`, `for...of`, `[...s]`, `Array.from(s)`), `Map<K, V>` (`get`, `set`, `has`, `delete`, `clear`, `size`, `keys`, `values`, `forEach`)
- JSON: `JSON.stringify(value)` ซึ่งเขียนช่องตามลำดับในชนิด และ `parseJson<T>(text)` จาก `"recur"` ซึ่งได้ `null` ถ้าข้อความเขียนผิดหรือไม่ตรงกับ `T` ส่วน `JSON.parse` ใช้ไม่ได้ เพราะไม่มีอะไรดักข้อผิดพลาดของมันได้
- ข้อความ: `length includes startsWith endsWith indexOf lastIndexOf split replace replaceAll slice substring charAt repeat padStart padEnd trim trimStart trimEnd toUpperCase toLowerCase`
- ตัวเลข: `toFixed`, `String(n)`, `Number(s)`, `parseInt`, `parseFloat`, `isNaN`, `Number.isInteger` และเพื่อน, `Math.floor ceil round trunc abs sign sqrt cbrt hypot min max pow exp log log2 log10 sin cos tan asin acos atan atan2 random PI E`
- เวลา: `setTimeout`, `setInterval`, `clearTimeout`, `clearInterval`, `Date.now()` และ `new Date()` พร้อมเมธอด `get...` กับ `set...` ดู [วันที่และเวลา](guide/dates.md)
- `Array.from({ length: n }, (_, i) => ...)`, `console.log`, `console.warn` และ `console.error`

ยังไม่มี: regular expression, `class`, ชนิดผสมเช่น `number | string`, ฟังก์ชันที่มีตัวแปรชนิด (`<T>`), รายการที่แต่ละช่องคนละชนิดเช่น `[number, string]`, `typeof`, `{...props}` บนแท็ก และแพ็กเกจ npm

**รายการและ `{ ... }` แก้ในที่เดิมไม่ได้** เช่น `xs.push(3)` หรือ `item.done = true` ให้สร้างใหม่ด้วย `[...xs, 3]` และ `{ ...item, done: true }` แบบเดียวกับที่ React ต้องการ

เงื่อนไขใน `if`, `while`, `? :` และ `!` ใช้ข้อความ ตัวเลข หรือค่าที่อาจไม่มีได้เหมือน JavaScript ยกเว้นตัวเลขหน้า `&&` ใน JSX ซึ่ง React จะแสดงเลข 0 ออกมา ให้เขียน `n > 0 && ...`

ค่าใน `"a" | "b"` ใช้เป็น string ธรรมดา Recur ไม่ตรวจว่าสะกดตรงกับตัวเลือกไหม แต่ editor ตรวจให้ ดู [ใช้กับ editor](guide/dev.md#ใช้กับ-editor)

### ค่าที่อาจไม่มี: null และ undefined

```tsx
type Person = { id: number; name: string; nick?: string; boss: string | null };

const [chosen, setChosen] = useState<number | null>(null);
const person = people.find((p) => p.id === chosen);   // Person | undefined

if (!person) return <p>ยังไม่ได้เลือก</p>;
return <p>{person.nick ?? person.name} {person.boss && <b>{person.boss}</b>}</p>;
```

- ใช้ได้ใน state, props, ช่องของ `type`, พารามิเตอร์, `useRef`, ไฟล์, เน็ต และคำสั่ง Rust (ฝั่ง Rust ได้ `Option`)
- **ต้องเช็กก่อนใช้** ด้วย `if`, `? :`, `&&`, `?.` หรือ `??` ถ้าลืม ตัวแปลแจ้ง error ไม่ปล่อยให้แอปล้มตอนใช้จริง
- `find`, `at` และ `xs[i]` อาจได้ `undefined` เสมอ ถ้าแน่ใจว่ามี เขียน `xs[0]!` ได้
- `null` กับ `undefined` ต่างกันเหมือน JavaScript และ `== null` เช็กได้ทั้งคู่

### ต่อชนิดเข้าด้วยกันด้วย `&`

```tsx
type Common = { label: string; disabled?: boolean };
type SliderProps = Common & { value: number };
```

- ทั้งสองข้างต้องเป็นชนิดออบเจกต์ที่รู้ช่องครบแล้ว และมีช่องชื่อเดียวกันทั้งสองข้างไม่ได้

### Utility types และ `Record`

```tsx
type Draft = Partial<Person>;
type RequiredPerson = Required<Person>;
type Summary = Pick<Person, "id" | "name">;
type PublicPerson = Omit<Person, "boss">;
type Labels = Record<"home" | "settings", string>;
type Scores = Record<string, number>;
```

- รองรับ `Partial<T>`, `Required<T>`, `Readonly<T>`, `Pick<T, K>`, `Omit<T, K>`, `NonNullable<T>`, `Record<K, V>` และ `keyof T`
- ต้องใช้กับชนิดที่รู้ช่องครบแล้ว จึงใช้ `Partial<Person>` ข้างในตัว `Person` เองไม่ได้

**`Record` ที่รู้คีย์แล้ว** เช่น `Labels` ข้างบน, string `enum` หรือ `keyof T` คือออบเจกต์ที่มีช่องเท่านั้นพอดี:

- `labels.home` และ `labels["home"]` ได้ข้อความออกมา ถ้าคีย์นั้นไม่มีจะเป็น error
- `labels[tab]` ที่ใช้ตัวแปร ได้ `string | undefined` เพราะตอนแอปทำงาน `tab` เป็นข้อความอะไรก็ได้ ให้เขียน `labels[tab] ?? "..."` หรือ `labels[tab]!` ถ้าแน่ใจว่ามี ใช้ได้กับทุกออบเจกต์ที่ทุกช่องเป็นชนิดเดียวกัน

**`Record<string, V>`** มีคีย์อะไรก็ได้:

```tsx
const [scores, setScores] = useState<Scores>({});

setScores({ ...scores, [name]: (scores[name] ?? 0) + 1 });
for (const [name, score] of Object.entries(scores)) { ... }
return <ul>{Object.keys(scores).map((name) => <li key={name}>{name}: {scores[name]}</li>)}</ul>;
```

- `scores[name]` ได้ `number | undefined` ถ้าอยากรู้ว่ามีคีย์นั้นไหม ให้เทียบกับ `undefined`
- ใช้ `Object.keys`, `Object.values`, `for (const name in scores)`, `JSON.stringify` และ `parseJson` ได้ด้วย ส่วน `Object.entries` ใช้ได้เฉพาะใน `for...of` ทั้งกับออบเจกต์และ Record
- แก้ในที่เดิมไม่ได้เหมือนรายการ ถ้าจะเอาคีย์ออก ให้สร้างใหม่ที่ไม่มีคีย์นั้น:

```tsx
const rest = Object.keys(scores)
  .filter((k) => k !== name)
  .reduce<Scores>((all, k) => ({ ...all, [k]: scores[k]! }), {});
```

- คีย์ที่เป็นจำนวนเต็มมาก่อน เรียงจากน้อยไปมาก เหมือน JavaScript: `{ b: 1, "10": 2, "2": 3 }` ได้ลำดับ `2, 10, b` ถ้าลำดับสำคัญ ให้ใช้รายการหรือ `Map`

**เปลี่ยนบางช่อง** ด้วย `{ ...person, ...changes }` ได้เมื่อ `changes` เป็น `Partial<Person>`: เปลี่ยนเฉพาะช่องที่มีอยู่ในนั้น Recur แยกช่องที่ไม่ได้ใส่กับช่องที่เป็น `undefined` ไม่ออก ตัวแปลจึงแจ้งจุดที่เขียน `undefined` ลงในออบเจกต์แบบนี้ และช่องอย่าง `boss?: string | null` ให้เขียนช่องนั้นตรง ๆ แทน: `{ ...person, boss: newBoss }`

### ชนิดแยกตามแท็ก (Discriminated unions)

```tsx
type LoadState =
  | { status: "idle" }
  | { status: "loading"; progress: number }
  | { status: "ready"; items: string[] };

function describe(s: LoadState): string {
  switch (s.status) {
    case "idle": return "รอเริ่ม";
    case "loading": return `${s.progress}%`;
    case "ready": return s.items.join(", ");
  }
}
```

- union ของ object ที่มีช่องแท็กเป็นค่าคงที่ค่าเดียวในแต่ละแบบ (ข้อความอย่าง `"idle"`, `true` / `false` หรือตัวเลข) ใช้ได้ใน state, props, `useReducer`, ฟังก์ชัน, ชนิดที่อ้างถึงตัวเอง และร่วมกับ `| null` / `| undefined`
- ตัวแปลรู้ชนิดที่แคบลงเมื่อเช็กด้วย `switch (x.tag)`, `if (x.tag === ...)`, `if (x.ok)`, `? :`, `&&`, `||`, `return` ก่อน และ `x?.tag === ...` หลังเช็กแล้วส่งค่านั้นให้ฟังก์ชันหรือคอมโพเนนต์ที่ต้องการแบบนั้นแบบเดียวได้ด้วย
- `switch` ที่เขียนครบทุกแบบไม่ต้องมี `default:`
- ช่องที่ชื่อซ้ำกันข้ามแบบต้องมีชนิดเดียวกัน
- ตอนสร้างค่า ให้เขียนแท็กลงไปตรง ๆ หรือใช้ `const` ที่เก็บแท็กไว้ หรือ `? :` ระหว่างสองค่า แท็กที่รู้ตอนแอปทำงานเท่านั้นใช้ไม่ได้
- ข้อความจากข้างนอก เช่นที่ให้ `parseJson<LoadState>(text)` จะเข้ากับชนิดก็ต่อเมื่อแท็กตรงกับแบบใดแบบหนึ่ง และมีช่องของแบบนั้นครบ
- คำสั่ง native รับ union ได้ แต่ส่ง union กลับมาไม่ได้

## ปุ่ม Tab และโปรแกรมอ่านหน้าจอ

- Tab กับ Shift+Tab เลื่อนไปตามลำดับในโค้ด ข้ามปุ่มที่ปิดอยู่ และมีเส้นบอกว่าอยู่ที่ไหน
- Enter และ Space กดปุ่มหรือกล่องติ๊กได้
- โปรแกรมอ่านหน้าจอเห็นหัวข้อ ปุ่ม ช่องกรอก กล่องติ๊ก รูปที่มี `alt` และข้อความใน `aria-live`
- ของที่ทำเอง ให้บอกด้วย `role` และ `aria-*` ว่าคืออะไร เช่น `role="switch"` กับ `aria-checked` และเมื่อ `role="dialog"` ปิด แป้นพิมพ์จะกลับไปที่เดิม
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
- **เลือกข้อความด้วยคีย์บอร์ด** บนหน้ายังไม่ได้ นอกจาก Ctrl+A (บน macOS คือ Cmd+A) ใช้เมาส์แทน
- **ปุ่มและช่องกรอกใช้ฟอนต์ของแอป** ไม่ใช่ฟอนต์ระบบ
- **ฟอนต์** มี Sarabun ตัวปกติและตัวหนามาให้ ตัวเอียงได้จากการเอนตัวปกติ ตัวอักษรที่ Sarabun ไม่มี เช่น จีน ญี่ปุ่น และ emoji ใช้ฟอนต์ของเครื่องผู้ใช้ หน้าตาจึงต่างกันได้ในแต่ละเครื่อง
- **ภาษาที่เขียนจากขวาไปซ้าย** ยังไม่รองรับ
- **รูป** ยังไม่มี gif, ภาพเคลื่อนไหวใน WebP, HEIC, AVIF, `srcSet`, `loading="lazy"`, `data:` และการส่งรูปขึ้นเซิร์ฟเวอร์ รูปที่ `import` ใช้ได้เฉพาะ PNG กับ JPEG
- **ตัววาด GPU** ยังวาดรูปภาพ svg ไล่สี เงา และ `opacity` ไม่ได้ ถ้าแอปใช้ ตัวแปลจะไม่ยอม build แบบ `--painter gpu`
- **`localStorage` และ `fetch`** ไม่มี ใช้ `saveData` กับ `fetchJson` แทน ยังไม่มี WebSocket, การรับทีละส่วน และ cookie
- **ไฟล์ของผู้ใช้** ไฟล์ข้อความเปิดได้ทีละไฟล์ หลายไฟล์พร้อมกัน หรือจากทั้งโฟลเดอร์ ([วิธีใช้](guide/picked-files.md)) ส่วน[รูป](guide/images.md)เลือกได้ทีละรูป ไฟล์ชนิดอื่นยังไม่ได้
- **ช่องบรรทัดเดียว** เริ่มช้าเมื่อข้อความยาวเกินราว 10 KB ถ้าต้องการข้อความยาวให้ใช้ `textarea` ซึ่งลองถึง 1 MB แล้วยังเร็ว
