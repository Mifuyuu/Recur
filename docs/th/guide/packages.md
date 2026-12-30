# แพ็กเกจ

แพ็กเกจคือโฟลเดอร์ที่รวมคอมโพเนนต์ สไตล์ และ (ถ้าต้องการ) native command ไว้ให้แอปใช้ร่วมกัน แพ็กเกจเป็นแบบในเครื่องเท่านั้น Recur ไม่ดาวน์โหลดอะไรเลย

```json
{
  "permissions": ["command:greeter.hello"],
  "packages": {
    "ui-kit": "./packages/ui-kit",
    "@demo/greeter": { "path": "./packages/greeter", "version": "1.0.0" }
  }
}
```

ชื่อคือ `name` หรือ `@scope/name` (a-z ตัวเลข `-` `_`) พาธเริ่มจากโฟลเดอร์ที่มี `recur.json` และออกนอกโฟลเดอร์ของแพ็กเกจไม่ได้

## โฟลเดอร์ของแพ็กเกจ

```
packages/ui-kit/
  recur-package.json   (ไม่บังคับ)
  src/index.tsx        (ไฟล์เริ่มต้น)
  src/kit.css
```

`recur-package.json` ใส่ได้ `name`, `version`, `entry`, `css`, `permissions` คีย์อื่นเป็นข้อผิดพลาด

```tsx
import { Badge } from "ui-kit";
import { formatTag } from "ui-kit/format"; // src/format.ts ของแพ็กเกจ
```

- CSS ของแพ็กเกจโหลดก่อน CSS ของแอป แอปจึงเขียนทับได้
- ถ้า `recur.json` ระบุ `version` ต้องตรงกับ `recur-package.json`
- แพ็กเกจที่ขอ `permissions` จะใช้ได้เมื่อแอประบุสิทธิ์ครบทุกตัวด้วย แพ็กเกจให้สิทธิ์ตัวเองไม่ได้
- แพ็กเกจที่มี `native/mod.rs` เพิ่ม native command ได้เหมือน `native/mod.rs` ของแอป
- แพ็กเกจที่ไม่ได้ import จะไม่เพิ่มอะไรให้แอป

TypeScript มองไม่เห็นโฟลเดอร์นอก `src` ให้เพิ่มไฟล์ `declare module "ui-kit" { ... }` ใน `src`
