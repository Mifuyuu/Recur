---
layout: page
sidebar: false
title: Recur
titleTemplate: เขียนแบบ React ได้โปรแกรมเดสก์ท็อป
---

<div class="home vp-doc">
<div class="top blue"><div class="wide">
<div class="words">

# เขียนแบบ React <br>ได้<span class="whole">โปรแกรม</span><span class="whole">เดสก์ท็อป</span><span class="whole">ไฟล์เดียว</span> {#top}

<div>
<div class="lead">

Recur แปลง `.tsx` และ `.css` เป็นโปรแกรมที่เครื่องรันได้เอง ไม่มีเบราว์เซอร์อยู่ข้างใน จึงเปิดเร็วและมีขนาดเล็ก

</div>
<div class="go">

[ทำแอปแรก](start.md) [มาจาก React](from-react.md)

</div>
</div>
</div>
<div class="stage">

![กระดานงานที่เขียนด้วย Recur ในหน้าต่างบน Windows 11](../home/th/board.webp)

![แอปอากาศที่เขียนด้วย Recur](../home/th/weather.webp)

![บันทึกประจำวันที่เขียนด้วย Recur ในโหมดมืด พร้อมแถบหัวหน้าต่างที่วาดเอง](../home/th/journal.webp)

</div>
</div></div>

<div class="part wide">

## จากไฟล์โค้ด ถึงโปรแกรมจริง

<div class="steps">
<div class="step">
<div>

### เขียนหน้าจอ

คอมโพเนนต์ props และ JSX แบบที่เขียนอยู่แล้ว นี่คือฟอร์มทั้งหมด

```tsx
<h1>รายจ่ายวันนี้</h1>
<form className="add">
  <input placeholder="ซื้ออะไร" />
  <input placeholder="กี่บาท" />
  <button>เพิ่ม</button>
</form>
```

</div>

![หน้าต่างที่มีหัวข้อ ช่องกรอกสองช่อง และปุ่มเพิ่ม](../home/th/s1.webp)

</div>
<div class="step">
<div>

### ให้แอปมีความจำ

`useState`, `useEffect` และ `useRef` ทำงานเหมือนใน React ตัวแปลตรวจชนิดทุกบรรทัดก่อนแอปเริ่มทำงาน

```tsx
const [items, setItems] = useState<Item[]>([]);
const [name, setName] = useState("");

<input value={name}
  onChange={(e) => setName(e.target.value)} />

{items.map((item) => (
  <Row key={item.id} item={item}
    onRemove={() => remove(item.id)} />
))}
```

</div>

![หน้าต่างเดิมที่มีสองรายการ รวม 83 บาท และพิมพ์กาแฟค้างไว้](../home/th/s2.webp)

</div>
<div class="step">
<div>

### บันทึก แล้วเงยหน้าดู

`recur dev` แสดงสิ่งที่แก้ราว 40 ms หลังบันทึก ข้อความที่พิมพ์ค้างไว้ยังอยู่

```css
body {
  background: #f3f6fd; /* [!code --] */
  color: #101a33; /* [!code --] */
  background: #10312b; /* [!code ++] */
  color: #eafaf3; /* [!code ++] */
}
.add button {
  background: #1f4bd8; /* [!code --] */
  background: #12a37a; /* [!code ++] */
}
```

</div>

![หน้าต่างเดิมเป็นสีเขียวเข้ม รายการและข้อความที่พิมพ์ไว้ยังอยู่ครบ](../home/th/s3.webp)

</div>
<div class="step">
<div>

### สร้างเป็นไฟล์เดียว

ส่งให้ใครก็เปิดได้เลย ไม่ต้องมีเบราว์เซอร์ ไม่ต้องลงอะไรเพิ่ม และถ้าอยากได้[ตัวติดตั้ง](INSTALLER.md) Recur ก็ทำให้ได้

```sh
recur build expenses
```

</div>
<div class="file">
<p class="size">2.8 MB</p>
<p class="name">expenses.exe</p>
</div>
</div>
</div>
</div>

<div class="part wide">

## แอปเดียวกัน วาดด้วยมาตราส่วนเดียวกัน

<div class="lead">

แต่ละสี่เหลี่ยมคือแรมที่แอปใช้ตอนเปิดไว้เฉย ๆ ทั้งสองโปรแกรมสร้างจาก `.tsx` และ `.css` ชุดเดียวกัน กดเปิดพร้อมกันเพื่อดูเวลาเปิดตามที่วัดได้จริง

</div>

<Compare />

<div class="fine">

วัดด้วย Recur v0.4 บน Windows 11 เครื่องเดียว ใช้ค่ากลางจาก 3 รอบ ส่วนการตอบเมื่อกดเกือบเท่ากัน คือ 28&nbsp;ms กับ 33&nbsp;ms ดู[ตัวเลขทั้งหมด](MEMORY.md#เทียบกับ-tauri-บน-windows-จริง) หรือ[วิธีวัดและเรื่องที่ Tauri ทำได้ดีกว่า](https://github.com/Mifuyuu/Recur/blob/main/compare/README.md)

</div>
</div>

<div class="part wide">

## ครบสำหรับแอปเดสก์ท็อปจริง

<div class="list">
<div>

### แถบหัวหน้าต่างของคุณเอง

[วาดด้วย TSX](WINDOW.md) โดยยังจัดชิดขอบจอ ปรับขนาด และใช้เมนูเลือกผังของ Windows ได้

</div>
<div>

### รายการ 100,000 แถว

[`VirtualList`](guide/long-lists.md) สร้างเฉพาะแถวที่อยู่ใกล้จอ รายการนี้ใช้แรม 22.2 MB บน Windows

</div>
<div>

### สิทธิ์อยู่ในไฟล์เดียว

แอปเข้าถึงได้เฉพาะ[ไฟล์](guide/files.md)และ[เซิร์ฟเวอร์](guide/network.md)ที่เขียนไว้ใน `recur.json` ที่เหลือถูกปฏิเสธ

</div>
<div>

### ข้อมูลไม่หายง่าย

ทุกไฟล์ถูก[เขียนให้เสร็จก่อนแล้วจึงสลับแทน](guide/files.md#ข้อมูลไม่หายง่าย-ๆ) และเก็บชุดก่อนหน้าไว้ให้

</div>
<div>

### โหมดมืด

[ตามระบบ](guide/dark-mode.md)หรือให้ผู้ใช้เลือกเอง ช่องกรอก แถบเลื่อน และเมนูเปลี่ยนตามด้วย

</div>
<div>

### Rust ในจุดที่ต้องแรง

ย้ายงานหนักไปเป็น[คำสั่ง Rust](guide/native.md) แล้วเรียกจาก TypeScript บอกความคืบหน้าและยกเลิกได้

</div>
<div>

### ตัวติดตั้ง

[ไฟล์เดียว](INSTALLER.md) ติดตั้งได้โดยไม่ต้องเป็นผู้ดูแลเครื่อง และถอนได้เรียบร้อย

</div>
<div>

### อัปเดตที่เซ็นแล้ว

แอป[อัปเดตตัวเอง](UPDATE.md)ได้ และไม่รับไฟล์ที่ไม่ได้เซ็นด้วยกุญแจของคุณ

</div>
</div>
</div>

<div class="end blue"><div class="wide">
<div>

## เปิดหน้าต่างแรกของคุณ

<div class="lead">

ต้องมี Rust 1.97 ขึ้นไป Recur ยังไม่ถึงรุ่น 1.0 ลองแล้วบน [Windows 11 และ Ubuntu](SUPPORT.md) ยังใช้บน macOS ไม่ได้ และรองรับ [React กับ CSS บางส่วน](LANGUAGE.md)

</div>
<div class="go">

[อ่านวิธีติดตั้ง](start.md) [ทำตามบทเรียน](tutorial/1-screen.md)

</div>
</div>

```sh
git clone https://github.com/Mifuyuu/Recur.git
cd Recur
cargo install --path crates/recur-cli

recur new my-app
recur dev my-app
```

</div></div>
</div>
