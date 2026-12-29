import { defineConfig } from "vitepress";

const repo = "https://github.com/Mifuyuu/Recur";

export default defineConfig({
  lang: "th",
  title: "Recur",
  description: "เขียนแบบ React ได้โปรแกรมเดสก์ท็อปไฟล์เดียว ไม่มีเบราว์เซอร์อยู่ข้างใน",
  base: "/Recur/",
  // The plan is for whoever works on Recur itself.
  srcExclude: ["PLAN.md"],
  head: [["link", { rel: "icon", type: "image/svg+xml", href: "/Recur/icon.svg" }]],
  // The font of the apps lies outside of this folder.
  vite: { server: { fs: { allow: [".."] } } },
  markdown: {
    config(md) {
      // `{{ }}` in code is code, not something for Vue to fill in.
      const inline = md.renderer.rules.code_inline!;
      md.renderer.rules.code_inline = (tokens, i, ...rest) => {
        tokens[i].attrSet("v-pre", "");
        return inline(tokens, i, ...rest);
      };
    },
  },
  themeConfig: {
    logo: { light: "/logo-light.svg", dark: "/logo-dark.svg", alt: "Recur" },
    siteTitle: false,
    nav: [
      { text: "เริ่มใช้งาน", link: "/start" },
      { text: "บทเรียน", link: "/tutorial/1-screen" },
      { text: "ภาษาที่ใช้ได้", link: "/LANGUAGE" },
    ],
    sidebar: [
      { text: "เริ่มต้น", items: [{ text: "เริ่มใช้งาน", link: "/start" }, { text: "มาจาก React", link: "/from-react" }] },
      {
        text: "บทเรียน: แอปรายจ่าย",
        items: [
          { text: "1. หน้าจอแรก", link: "/tutorial/1-screen" },
          { text: "2. รับสิ่งที่พิมพ์", link: "/tutorial/2-state" },
          { text: "3. แสดงเป็นรายการ", link: "/tutorial/3-list" },
          { text: "4. บันทึกลงไฟล์", link: "/tutorial/4-save" },
          { text: "5. ส่งให้คนอื่นใช้", link: "/tutorial/5-share" },
        ],
      },
      {
        text: "หน้าจอ",
        items: [
          { text: "โหมดมืด", link: "/guide/dark-mode" },
          { text: "รูปภาพ", link: "/guide/images" },
          { text: "ไอคอน svg", link: "/guide/icons" },
          { text: "ช่องกรอกข้อความ", link: "/guide/fields" },
          { text: "รายการยาวมาก", link: "/guide/long-lists" },
          { text: "เมนูคลิกขวา", link: "/guide/menus" },
          { text: "แถบหัวหน้าต่าง", link: "/WINDOW" },
        ],
      },
      {
        text: "ข้อมูลและงานเบื้องหลัง",
        items: [
          { text: "async และ await", link: "/guide/async" },
          { text: "useRef", link: "/guide/ref" },
          { text: "ไฟล์ของแอป", link: "/guide/files" },
          { text: "ไฟล์ที่ผู้ใช้เลือก", link: "/guide/picked-files" },
          { text: "อินเทอร์เน็ต", link: "/guide/network" },
          { text: "งานหนักด้วย Rust", link: "/guide/native" },
        ],
      },
      {
        text: "พัฒนาและแจก",
        items: [
          { text: "recur dev และ editor", link: "/guide/dev" },
          { text: "ตัวติดตั้ง Windows", link: "/INSTALLER" },
          { text: "อัปเดตตัวเอง", link: "/UPDATE" },
        ],
      },
      {
        text: "อ้างอิง",
        items: [
          { text: "ภาษาที่ใช้ได้", link: "/LANGUAGE" },
          { text: "CSS ที่ใช้ได้", link: "/reference/css" },
          { text: "recur.json", link: "/reference/recur-json" },
          { text: "รหัส error และเพดาน", link: "/reference/errors" },
          { text: "ระบบที่รองรับ", link: "/SUPPORT" },
          { text: "ผลวัดแรมและ CPU", link: "/MEMORY" },
        ],
      },
    ],
    socialLinks: [{ icon: "github", link: repo }],
    editLink: { pattern: `${repo}/edit/main/docs/:path`, text: "แก้หน้านี้บน GitHub" },
    outline: { level: [2, 3], label: "ในหน้านี้" },
    docFooter: { prev: "ก่อนหน้า", next: "ถัดไป" },
    darkModeSwitchLabel: "โหมดมืด",
    lightModeSwitchTitle: "เปลี่ยนเป็นโหมดสว่าง",
    darkModeSwitchTitle: "เปลี่ยนเป็นโหมดมืด",
    sidebarMenuLabel: "เมนู",
    returnToTopLabel: "กลับขึ้นบน",
    skipToContentLabel: "ข้ามไปที่เนื้อหา",
    notFound: { title: "ไม่พบหน้านี้", quote: "ที่อยู่อาจพิมพ์ผิด หรือหน้านี้ถูกย้ายไปแล้ว", linkText: "กลับหน้าแรก", linkLabel: "กลับหน้าแรก" },
    search: {
      provider: "local",
      options: {
        translations: {
          button: { buttonText: "ค้นหา", buttonAriaLabel: "ค้นหา" },
          modal: {
            displayDetails: "แสดงรายละเอียด",
            resetButtonTitle: "ล้างคำค้น",
            backButtonTitle: "ปิด",
            noResultsText: "ไม่พบ",
            footer: { selectText: "เปิด", navigateText: "เลื่อน", closeText: "ปิด" },
          },
        },
        miniSearch: {
          options: {
            // Thai has no spaces between words. This runs in the browser too, so it may not use anything from outside.
            tokenize: (text: string) =>
              Array.from(new Intl.Segmenter("th", { granularity: "word" }).segment(text)).filter((s) => s.isWordLike).map((s) => s.segment),
          },
          // Every word has to be there, or half of all pages match.
          searchOptions: { combineWith: "AND", fuzzy: false },
        },
      },
    },
  },
});
