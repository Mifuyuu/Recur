# ไอคอน svg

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

**รูปทรงจากข้อมูล:** `d` ของ `<path>` เป็นค่าจากโค้ดได้ เช่น `<path d={line} />` [กราฟ](../components/line-chart.md)วาดด้วยวิธีนี้ ถ้าใส่ `preserveAspectRatio="none"` รูปจะเต็มกล่อง และ `vectorEffect="non-scaling-stroke"` ทำให้เส้นบางเท่าเดิม

**ให้โปรแกรมอ่านหน้าจออ่าน:** ใส่ `aria-label` หรือ `<title>` ถ้าไม่ใส่ ไอคอนจะถูกข้าม

**ยังไม่ได้** (ตัวแปลแจ้ง error ทุกข้อ)

- `linearGradient`, `url(#...)`, `text`, `image`, `use`, `mask`, `clipPath`, `filter`, `<animate>`
- รูปทรงที่เปลี่ยนตาม state ยกเว้น `d` ของ `<path>` ให้ใช้ `<svg>` คนละรูปแล้วเลือกด้วยเงื่อนไข ส่วน `width` กับ `height` เปลี่ยนได้
- `className` หรือ `onClick` กับรูปทรงข้างใน ให้ใส่ที่ `<svg>`
- `opacity` กับกลุ่มที่มีหลายรูปทรง หรือรูปทรงที่มีทั้งพื้นและเส้น ให้ใช้ `opacity` ใน CSS ของ `<svg>`
- เส้นของรูปทรงที่ถูกยืดด้านเดียว ถ้าไม่ใส่ `vectorEffect="non-scaling-stroke"` และ `preserveAspectRatio` ที่ไม่ใช่ `none` หรือแบบปกติ
- `width="100%"` ให้ตั้งใน CSS
