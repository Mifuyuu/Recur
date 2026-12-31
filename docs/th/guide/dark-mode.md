# โหมดมืด

ตั้งสีเป็นตัวแปร แล้วบอกค่าอีกชุดสำหรับโหมดมืด

```css
:root { color-scheme: light dark; --page: #ffffff; --ink: #1d2533; }
@media (prefers-color-scheme: dark) {
  :root { --page: #15181e; --ink: #e9edf4; }
}
body { background: var(--page); color: var(--ink); }
```

- ตามการตั้งค่าของ Windows และ macOS และเปลี่ยนเองเมื่อผู้ใช้สลับ บน Linux ดูจาก `gsettings` ตอนเปิดแอปและตอนกลับมาที่หน้าต่าง
- `color-scheme: light dark` ทำให้ช่องกรอก แถบเลื่อน และเมนูคลิกขวาเปลี่ยนตามด้วย ถ้าไม่ใส่ ส่วนนี้คงสีสว่าง
- `setTheme("dark")`, `setTheme("light")` และ `setTheme("system")` จาก `"recur"` ให้ผู้ใช้เลือกเอง แอปต้องจำค่าที่เลือกไว้เองด้วย `saveData`
- แอปที่ไม่ได้เขียนโหมดมืด หน้าตาเหมือนเดิมทุกอย่าง
- รูปและไอคอนไม่เปลี่ยนสีเอง ให้ใช้ `currentColor` ใน `<svg>`
