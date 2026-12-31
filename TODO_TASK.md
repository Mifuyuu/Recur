# To do later

Not started. In the order they should be done.

## Plugins and mods

Today there is no plugin system. An app can only use its own files, `recur`, `recur/ui`, [packages](docs/guide/packages.md) from folders on the same computer, and Rust code in `native/`, with [crates](docs/guide/native.md#crates).

- [ ] **1. Packages from GitHub.** Packages from a folder work: components, CSS and Rust code, with permissions that the app has to list too. Getting them from GitHub is still missing.
  - import แพ็กเกจจากโฟลเดอร์ได้แล้ว ยังเหลือจาก GitHub
  - To decide: how versions are fixed.
- [ ] **2. Mods for the people who use an app.** Load code into a finished program. Last, because that code must not be able to harm the computer, and it makes every app that allows it larger.
  - ให้ผู้ใช้เพิ่ม mod เข้าไปในแอปที่ build เสร็จแล้ว
  - Until then, an app can read JSON files that people edit themselves: texts, levels, lists.

## Tailwind CSS

How to use it is in [the guide](docs/guide/tailwind.md), with the classes that do not work yet.

- [ ] **The most used of those classes:** `translate-*`, `scale-*` and `rotate-*`, `before:` and `after:`, `line-clamp-*`, `tabular-nums`, `sr-only`, `data-*:`.
  - เพิ่ม class ของ Tailwind ที่คนใช้บ่อยแต่ยังใช้ไม่ได้

Not planned: using shadcn/ui as it is. It needs npm packages made for browsers, such as Radix. `recur/ui` keeps names close to it instead, so that people find their way.

## Components

`recur/ui` has everything shadcn/ui has, and charts. Smaller things that are still missing:

- [ ] **Calendar:** choosing a range of days, and years of the Buddhist era.
  - เลือกเป็นช่วงวัน และปีพุทธศักราช
- [ ] **Menus inside menus.**
  - เมนูซ้อนในเมนู
- [ ] **What screen readers say** on the small buttons, such as "Close" and "Next month", in other languages than English.
  - ให้เปลี่ยนภาษาของชื่อปุ่มเล็ก ๆ ที่โปรแกรมอ่านหน้าจออ่านได้

## Encrypted files

`encryptFiles` works on Windows. How it behaves is in [the guide](docs/guide/files.md#encrypting-the-files).

- [ ] **macOS and Linux**, with the Keychain and the Secret Service. Has to be tried on a real Mac: an app without a paid signature may ask for permission after every new version.
  - เข้ารหัสไฟล์ของแอปบน macOS และ Linux
- [ ] **Pictures** kept with `keepImage`.
  - เข้ารหัสรูปที่แอปเก็บไว้ด้วย
