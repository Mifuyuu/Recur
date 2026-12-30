# To do later

Not started. In the order they should be done.

## Plugins and mods

Today there is no plugin system. An app can only use its own files, `recur`, `recur/ui`, and Rust code in `native/mod.rs` with the standard library.

- [ ] **1. Rust crates in `native/`.** Let an app add crates, so that it can use a database, sound, PDF and so on without Recur having to make each of them.
  - ใช้ library Rust จากข้างนอกใน `native/` ได้
- [ ] **2. Packages for developers.** Import a set of components, CSS and Rust code from a folder or from GitHub, the way `recur/ui` is imported now.
  - import ชุดเสริมที่รวม component, CSS และ Rust จากโฟลเดอร์หรือ GitHub
  - To decide: how versions are fixed, and how an app agrees to the permissions a package asks for.
- [ ] **3. Mods for the people who use an app.** Load code into a finished program. Last, because that code must not be able to harm the computer, and it makes every app that allows it larger.
  - ให้ผู้ใช้เพิ่ม mod เข้าไปในแอปที่ build เสร็จแล้ว
  - Until then, an app can read JSON files that people edit themselves: texts, levels, lists.

## Tailwind CSS

How to use it is in [the guide](docs/guide/tailwind.md), with the classes that do not work yet.

- [ ] **The most used of those classes:** `translate-*`, `scale-*` and `rotate-*`, `before:` and `after:`, `line-clamp-*`, `tabular-nums`, `sr-only`, `data-*:`.
  - เพิ่ม class ของ Tailwind ที่คนใช้บ่อยแต่ยังใช้ไม่ได้

Not planned: using shadcn/ui as it is. It needs npm packages made for browsers, such as Radix. `recur/ui` keeps names close to it instead, so that people find their way.
