import { defineConfig } from "vitepress";
import { version } from "../version";

// Render serves the site from the root, GitHub Pages from /Recur/. home/vite.config.ts has the same line.
const base = process.env.RENDER ? "/" : "/Recur/";
const repo = "https://github.com/Mifuyuu/Recur";

const searchWords = {
  button: { buttonText: "ค้นหา", buttonAriaLabel: "ค้นหา" },
  modal: {
    displayDetails: "แสดงรายละเอียด",
    resetButtonTitle: "ล้างคำค้น",
    backButtonTitle: "ปิด",
    noResultsText: "ไม่พบ",
    footer: { selectText: "เปิด", navigateText: "เลื่อน", closeText: "ปิด" },
  },
};

/** English at the front and Thai under /th/, with the same pages: link, English, Thai. */
const pages: [string, string, [string, string, string][]][] = [
  ["Start", "เริ่มต้น", [
    ["/start", "Getting started", "เริ่มใช้งาน"],
    ["/from-react", "Coming from React", "มาจาก React"],
  ]],
  ["Tutorial: expense tracker", "บทเรียน: แอปรายจ่าย", [
    ["/tutorial/1-screen", "1. The first screen", "1. หน้าจอแรก"],
    ["/tutorial/2-state", "2. Read what is typed", "2. รับสิ่งที่พิมพ์"],
    ["/tutorial/3-list", "3. Show a list", "3. แสดงเป็นรายการ"],
    ["/tutorial/4-save", "4. Save to a file", "4. บันทึกลงไฟล์"],
    ["/tutorial/5-share", "5. Share your app", "5. ส่งให้คนอื่นใช้"],
  ]],
  ["Screen", "หน้าจอ", [
    ["/guide/dark-mode", "Dark mode", "โหมดมืด"],
    ["/guide/images", "Images", "รูปภาพ"],
    ["/guide/icons", "svg icons", "ไอคอน svg"],
    ["/guide/fields", "Text fields", "ช่องกรอกข้อความ"],
    ["/guide/long-lists", "Very long lists", "รายการยาวมาก"],
    ["/guide/menus", "Right-click menus", "เมนูคลิกขวา"],
    ["/WINDOW", "Custom title bars", "แถบหัวหน้าต่าง"],
  ]],
  ["Data and background work", "ข้อมูลและงานเบื้องหลัง", [
    ["/guide/async", "async and await", "async และ await"],
    ["/guide/ref", "useRef", "useRef"],
    ["/guide/files", "The app's files", "ไฟล์ของแอป"],
    ["/guide/picked-files", "Files the user picks", "ไฟล์ที่ผู้ใช้เลือก"],
    ["/guide/network", "The internet", "อินเทอร์เน็ต"],
    ["/guide/native", "Heavy work in Rust", "งานหนักด้วย Rust"],
  ]],
  ["Developing and sharing", "พัฒนาและแจก", [
    ["/guide/dev", "recur dev and editors", "recur dev และ editor"],
    ["/INSTALLER", "Windows installer", "ตัวติดตั้ง Windows"],
    ["/UPDATE", "Self-updating", "อัปเดตตัวเอง"],
  ]],
  ["Reference", "อ้างอิง", [
    ["/LANGUAGE", "Supported language", "ภาษาที่ใช้ได้"],
    ["/reference/css", "Supported CSS", "CSS ที่ใช้ได้"],
    ["/reference/recur-json", "recur.json", "recur.json"],
    ["/reference/errors", "Error codes and limits", "รหัส error และเพดาน"],
    ["/SUPPORT", "Platform support", "ระบบที่รองรับ"],
    ["/MEMORY", "Measurements", "ผลวัดแรมและ CPU"],
  ]],
];
const sidebar = (thai: boolean) =>
  pages.map(([en, th, items]) => ({
    text: thai ? th : en,
    items: items.map(([link, en, th]) => ({ text: thai ? th : en, link: thai ? "/th" + link : link })),
  }));

const edit = `${repo}/edit/main/docs/:path`;

export default defineConfig({
  title: "Recur",
  base,
  // The plan is for whoever works on Recur itself.
  srcExclude: ["PLAN.md"],
  head: [["link", { rel: "icon", type: "image/svg+xml", href: `${base}icon.svg` }]],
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
  locales: {
    root: {
      label: "EN",
      lang: "en",
      description: "Write it like React, ship a single desktop program. No browser inside.",
      themeConfig: {
        nav: [
          { text: "Get started", link: "/start" },
          { text: "Tutorial", link: "/tutorial/1-screen" },
          { text: "Supported language", link: "/LANGUAGE" },
        ],
        sidebar: sidebar(false),
        editLink: { pattern: edit, text: "Edit this page on GitHub" },
        outline: { level: [2, 3], label: "On this page" },
      },
    },
    th: {
      label: "TH",
      lang: "th",
      description: "เขียนแบบ React ได้โปรแกรมเดสก์ท็อปไฟล์เดียว ไม่มีเบราว์เซอร์อยู่ข้างใน",
      themeConfig: {
        nav: [
          { text: "เริ่มใช้งาน", link: "/th/start" },
          { text: "บทเรียน", link: "/th/tutorial/1-screen" },
          { text: "ภาษาที่ใช้ได้", link: "/th/LANGUAGE" },
        ],
        sidebar: sidebar(true),
        editLink: { pattern: edit, text: "แก้หน้านี้บน GitHub" },
        outline: { level: [2, 3], label: "ในหน้านี้" },
        docFooter: { prev: "ก่อนหน้า", next: "ถัดไป" },
        darkModeSwitchLabel: "โหมดมืด",
        lightModeSwitchTitle: "เปลี่ยนเป็นโหมดสว่าง",
        darkModeSwitchTitle: "เปลี่ยนเป็นโหมดมืด",
        sidebarMenuLabel: "เมนู",
        returnToTopLabel: "กลับขึ้นบน",
        skipToContentLabel: "ข้ามไปที่เนื้อหา",
        langMenuLabel: "เปลี่ยนภาษา",
      },
    },
  },
  themeConfig: {
    logo: { light: "/logo-light.svg", dark: "/logo-dark.svg", alt: "Recur" },
    siteTitle: version,
    socialLinks: [{ icon: "github", link: repo }],
    search: {
      provider: "local",
      options: {
        locales: { th: { translations: searchWords } },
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
