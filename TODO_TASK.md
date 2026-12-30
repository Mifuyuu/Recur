# To do later

Not started. In the order they should be done.

## Plugins and mods

Today there is no plugin system. An app can only use its own files, `recur`, `recur/ui`, [packages](docs/guide/packages.md) from folders on the same computer, and Rust code in `native/mod.rs` with the standard library.

- [ ] **1. Rust crates in `native/`.** Let an app add crates, so that it can use a database, sound, PDF and so on without Recur having to make each of them.
  - ใช้ library Rust จากข้างนอกใน `native/` ได้
- [ ] **2. Packages from GitHub.** Packages from a folder work: components, CSS and Rust code, with permissions that the app has to list too. Getting them from GitHub is still missing.
  - import แพ็กเกจจากโฟลเดอร์ได้แล้ว ยังเหลือจาก GitHub
  - To decide: how versions are fixed.
- [ ] **3. Mods for the people who use an app.** Load code into a finished program. Last, because that code must not be able to harm the computer, and it makes every app that allows it larger.
  - ให้ผู้ใช้เพิ่ม mod เข้าไปในแอปที่ build เสร็จแล้ว
  - Until then, an app can read JSON files that people edit themselves: texts, levels, lists.

## Tailwind CSS

Tailwind writes plain CSS, so an app could use it. Its version 4 output does not pass yet, because Recur does not know some of the CSS in it.

- [ ] **1. The CSS that is missing:** `@layer`, `@property`, `oklch()`, `padding-inline` and the like, `@media (hover)`. Then try the output of a real app again, because more may turn up.
  - เพิ่ม CSS ที่ Tailwind ใช้แต่ Recur ยังไม่รู้จัก
- [ ] **2. Leave out CSS that no app code uses,** so that programs stay small. This also helps `recur/ui`.
  - ตัด CSS ที่ไม่ได้ใช้ออกตอน build
- [ ] **3. A guide** that shows how to set it up, alone and together with `recur/ui`.
  - หน้าสอนตั้งค่า

Not planned: using shadcn/ui as it is. It needs npm packages made for browsers, such as Radix. `recur/ui` keeps names close to it instead, so that people find their way.
