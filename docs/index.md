---
layout: page
sidebar: false
title: Recur
titleTemplate: เขียนแบบ React ได้โปรแกรมเดสก์ท็อป
---

<div class="home vp-doc">
<div class="top"><div class="wide">
<div>

# เขียนแบบ React ได้<span class="whole">โปรแกรม</span><span class="whole">เดสก์ท็อป</span>ไฟล์เดียว {#top}

Recur แปลง `.tsx` และ `.css` เป็นโปรแกรมที่เครื่องรันได้เอง ไม่มีเบราว์เซอร์อยู่ข้างใน แอปจึงเปิดเร็วและใช้แรมไม่กี่ MB

<div class="go">

[ทำแอปแรก](start.md) [มาจาก React](from-react.md)

</div>
</div>
<div class="shot">

![แอปอากาศที่เขียนด้วย Recur เปิดอยู่บน Windows 11](./weather.png)

</div>
</div></div>

<div class="part wide">

## โค้ดที่คุ้นเคย กับหน้าต่างจริง

ภาพนี้คือหน้าต่างบน Windows จากโค้ดในบทเรียนตอนที่ 3 แก้แล้วบันทึก หน้าต่างเปลี่ยนตามโดยข้อมูลที่พิมพ์ไว้ยังอยู่

<div class="pair">

```tsx
<h1>รายจ่ายวันนี้ {total} บาท</h1>
<form className="add" onSubmit={(e) => { e.preventDefault(); add(); }}>
  <input placeholder="ซื้ออะไร" value={name}
    onChange={(e) => setName(e.target.value)} autoFocus />
  <input placeholder="กี่บาท" value={price}
    onChange={(e) => setPrice(e.target.value)} />
  <button disabled={!ready}>เพิ่ม</button>
</form>
{items.map((item) => (
  <Row key={item.id} item={item}
    onRemove={() => setItems(items.filter((x) => x.id !== item.id))} />
))}
```

![หน้าต่างแอปรายจ่าย มีสามรายการ รวม 128 บาท](./tutorial/3.png)

</div>
</div>

<div class="part wide">

## เล็กแค่ไหน

แอปเดียวกัน จาก `.tsx` และ `.css` ชุดเดียวกัน เทียบกับ Tauri

| | Recur | Tauri |
|---|---|---|
| แรมของตัวนับเลข | **3.1 MB** | 71.2 MB |
| แรมของรายการ 1,000 แถว | **7.6 MB** | 94.4 MB |
| เห็นภาพแรกของตัวนับเลข | **115 ms** | 666 ms |
| กดแล้วภาพเปลี่ยน | **28 ms** | 33 ms |

วัดด้วย Recur v0.4 บน Windows 11 เครื่องเดียว ใช้ค่ากลางจาก 3 รอบ [วิธีวัด ข้อจำกัด และเรื่องที่ Tauri ทำได้ดีกว่า](https://github.com/Mifuyuu/Recur/blob/main/compare/README.md)

</div>

<div class="part wide">

## เริ่มตรงไหนดี

<div class="ways">
<div>

### อยากลองทำเลย

[บทเรียน 5 ตอน](tutorial/1-screen.md) พาทำแอปรายจ่าย ตั้งแต่หน้าจอแรกจนได้ตัวติดตั้งส่งให้เพื่อน

</div>
<div>

### รู้ React อยู่แล้ว

ดู[อะไรเหมือน อะไรต่าง](from-react.md) และ[ภาษาที่ใช้ได้](LANGUAGE.md) ก่อนย้ายโค้ดมา

</div>
<div>

### กำลังจะใช้จริง

Recur ยังไม่ถึงรุ่น 1.0 ดู[ระบบที่รองรับ](SUPPORT.md) และ[การเซ็นตัวติดตั้ง](INSTALLER.md#เซ็นชื่อโปรแกรม) ก่อนตัดสินใจ

</div>
</div>
</div>
</div>
