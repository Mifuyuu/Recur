import { fileURLToPath } from "node:url";
import { defineConfig } from "vitepress";
import { site, tags } from "../seo";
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

/** English at the front and Thai under /th/, with the same pages: link, name in English and Thai, and what search engines say about it. */
const pages: [string, string, [string, string, string, string, string][]][] = [
  ["Start", "เริ่มต้น", [
    ["/start", "Getting started", "เริ่มใช้งาน",
      "Install Recur on Windows, Linux or macOS, create your first desktop app in React-style TSX and CSS, and see your edits as you save.",
      "ติดตั้ง Recur บน Windows, Linux หรือ macOS สร้างแอปเดสก์ท็อปตัวแรกด้วย TSX และ CSS แบบ React แล้วเห็นผลทันทีที่บันทึก"],
    ["/from-react", "Coming from React", "มาจาก React",
      "What is the same and what is different when you write a desktop app with Recur instead of a website with React.",
      "อะไรเหมือนเดิมและอะไรต่างไป เมื่อเขียนแอปเดสก์ท็อปด้วย Recur แทนเว็บด้วย React"],
  ]],
  ["Tutorial: expense tracker", "บทเรียน: แอปรายจ่าย", [
    ["/tutorial/1-screen", "1. The first screen", "1. หน้าจอแรก",
      "Build a desktop expense tracker with Recur, step by step. Part 1 makes the window, the layout and the styles.",
      "ทำแอปเดสก์ท็อปจดรายจ่ายด้วย Recur ทีละขั้น ตอนที่ 1 ทำหน้าต่าง การจัดวาง และสไตล์"],
    ["/tutorial/2-state", "2. Read what is typed", "2. รับสิ่งที่พิมพ์",
      "Part 2 of the Recur tutorial: read text fields with useState and add to a total when a button is clicked.",
      "บทเรียน Recur ตอนที่ 2 อ่านช่องกรอกด้วย useState และรวมยอดเมื่อกดปุ่ม"],
    ["/tutorial/3-list", "3. Show a list", "3. แสดงเป็นรายการ",
      "Part 3 of the Recur tutorial: keep a list in state, show every item as a row with map and key, and remove items.",
      "บทเรียน Recur ตอนที่ 3 เก็บรายการใน state แสดงเป็นแถวด้วย map และ key แล้วลบได้"],
    ["/tutorial/4-save", "4. Save to a file", "4. บันทึกลงไฟล์",
      "Part 4 of the Recur tutorial: save the app's data to a file on the computer and load it again when the app opens.",
      "บทเรียน Recur ตอนที่ 4 บันทึกข้อมูลของแอปลงไฟล์ในเครื่อง และโหลดกลับมาเมื่อเปิดแอป"],
    ["/tutorial/5-share", "5. Share your app", "5. ส่งให้คนอื่นใช้",
      "Part 5 of the Recur tutorial: build a real program and a Windows installer that people can open without installing anything else.",
      "บทเรียน Recur ตอนที่ 5 สร้างโปรแกรมจริงและตัวติดตั้ง Windows ที่คนอื่นเปิดได้โดยไม่ต้องลงอะไรเพิ่ม"],
  ]],
  ["Screen", "หน้าจอ", [
    ["/guide/dark-mode", "Dark mode", "โหมดมืด",
      "Give a Recur app a dark mode with CSS variables and prefers-color-scheme, and let people switch it themselves.",
      "ทำโหมดมืดให้แอป Recur ด้วยตัวแปร CSS และ prefers-color-scheme แล้วให้ผู้ใช้สลับเองได้"],
    ["/guide/tailwind", "Tailwind CSS", "Tailwind CSS",
      "Use Tailwind CSS 4 in a Recur desktop app: how to set it up, which classes work, and how unused CSS is left out.",
      "ใช้ Tailwind CSS 4 ในแอปเดสก์ท็อป Recur วิธีตั้งค่า class ที่ใช้ได้ และการตัด CSS ที่ไม่ได้ใช้ออก"],
    ["/guide/images", "Images", "รูปภาพ",
      "Show JPEG, PNG and WebP images in a Recur app: from your project, from the internet, or picked by the user.",
      "แสดงรูป JPEG, PNG และ WebP ในแอป Recur จากโปรเจกต์ จากเน็ต หรือจากที่ผู้ใช้เลือก"],
    ["/guide/icons", "svg icons", "ไอคอน svg",
      "Draw svg icons in your .tsx, or import .svg files, and color them with CSS in a Recur desktop app.",
      "วาดไอคอน svg ใน .tsx หรือ import ไฟล์ .svg แล้วใส่สีด้วย CSS ในแอปเดสก์ท็อป Recur"],
    ["/guide/fields", "Text fields", "ช่องกรอกข้อความ",
      "How input and textarea work in a Recur app: selecting, undo, the clipboard, limits, and typing Thai.",
      "input และ textarea ในแอป Recur ทำงานอย่างไร ทั้งการเลือกข้อความ เลิกทำ คลิปบอร์ด เพดาน และการพิมพ์ไทย"],
    ["/guide/long-lists", "Very long lists", "รายการยาวมาก",
      "Scroll 100,000 rows smoothly with VirtualList, which only creates the rows near the screen.",
      "เลื่อนรายการ 100,000 แถวได้ลื่นด้วย VirtualList ที่สร้างเฉพาะแถวใกล้จอ"],
    ["/guide/menus", "Right-click menus", "เมนูคลิกขวา",
      "Let people select and copy text, and add your own right-click menus to a Recur app with showMenu.",
      "ให้ผู้ใช้เลือกและคัดลอกข้อความ และใส่เมนูคลิกขวาของแอปเองด้วย showMenu"],
    ["/WINDOW", "Custom title bars", "แถบหัวหน้าต่าง",
      "Replace the system's title bar with your own in a Recur app: drag areas, window buttons and useWindow.",
      "เปลี่ยนแถบหัวหน้าต่างของระบบเป็นแบบที่แอป Recur วาดเอง ทั้งส่วนที่ลากได้ ปุ่มหน้าต่าง และ useWindow"],
  ]],
  ["Data and background work", "ข้อมูลและงานเบื้องหลัง", [
    ["/guide/async", "async and await", "async และ await",
      "Wait for files, the network and timers with async and await in a Recur app, without freezing the window.",
      "รอไฟล์ เน็ต และเวลาด้วย async และ await ในแอป Recur โดยหน้าต่างไม่ค้าง"],
    ["/guide/ref", "useRef", "useRef",
      "Use useRef in Recur to keep a value between renders, or to focus and scroll an element.",
      "ใช้ useRef ใน Recur เก็บค่าข้ามการวาด หรือสั่งโฟกัสและเลื่อนแท็ก"],
    ["/guide/files", "The app's files", "ไฟล์ของแอป",
      "Save and load an app's own data with saveData, loadData, readText and writeText, and the permissions they need.",
      "บันทึกและโหลดข้อมูลของแอปด้วย saveData, loadData, readText และ writeText พร้อมสิทธิ์ที่ต้องขอ"],
    ["/guide/picked-files", "Files the user picks", "ไฟล์ที่ผู้ใช้เลือก",
      "Open and save the files a user picks in the system's own dialog. The app gets only those files.",
      "เปิดและบันทึกไฟล์ที่ผู้ใช้เลือกในหน้าต่างของระบบ แอปได้เฉพาะไฟล์นั้น"],
    ["/guide/network", "The internet", "อินเทอร์เน็ต",
      "Call web APIs from a Recur app with fetchJson and fetchText. Only the servers declared in recur.json can be reached.",
      "เรียก API จากแอป Recur ด้วย fetchJson และ fetchText ต่อได้เฉพาะเซิร์ฟเวอร์ที่ประกาศใน recur.json"],
    ["/guide/dates", "Dates and times", "วันที่และเวลา",
      "Show, change, compare and save dates and times with Date in a Recur app, in the time zone of the user's computer.",
      "แสดง แก้ เทียบ และบันทึกวันที่และเวลาด้วย Date ในแอป Recur ตามเขตเวลาของเครื่องผู้ใช้"],
    ["/guide/clipboard", "Clipboard and web links", "คลิปบอร์ดและลิงก์เว็บ",
      "Copy and read text with writeClipboard and readClipboard, and open web links in the browser with openUrl.",
      "คัดลอกและอ่านข้อความด้วย writeClipboard และ readClipboard และเปิดลิงก์ในเบราว์เซอร์ด้วย openUrl"],
    ["/guide/native", "Heavy work in Rust", "งานหนักด้วย Rust",
      "Move slow calculations into a Rust command and call it from TypeScript, with progress and cancelling.",
      "ย้ายงานคำนวณหนักไปเป็นคำสั่ง Rust แล้วเรียกจาก TypeScript พร้อมความคืบหน้าและการยกเลิก"],
  ]],
  ["Developing and sharing", "พัฒนาและแจก", [
    ["/guide/dev", "recur dev and editors", "recur dev และ editor",
      "Run recur dev to see code and CSS edits in the open app as you save, without Rust and without a build.",
      "ใช้ recur dev ดูผลการแก้โค้ดและ CSS ในแอปที่เปิดอยู่ทันทีที่บันทึก โดยไม่ต้องมี Rust และไม่ต้อง build"],
    ["/guide/packages", "Packages", "แพ็กเกจ",
      "Share components, CSS and Rust commands between Recur apps with packages: local folders that list the permissions they need.",
      "ใช้คอมโพเนนต์ CSS และคำสั่ง Rust ร่วมกันหลายแอปด้วยแพ็กเกจของ Recur ซึ่งเป็นโฟลเดอร์ในเครื่องที่ระบุสิทธิ์ที่ต้องใช้"],
    ["/INSTALLER", "Windows installer", "ตัวติดตั้ง Windows",
      "Make a single-file Windows installer for a Recur app with recur installer, and sign it if you have a certificate.",
      "ทำตัวติดตั้ง Windows ไฟล์เดียวให้แอป Recur ด้วย recur installer และเซ็นชื่อได้ถ้ามีใบรับรอง"],
    ["/UPDATE", "Self-updating", "อัปเดตตัวเอง",
      "Let an installed Windows app update itself from your own server, with updates signed by your key.",
      "ให้แอปที่ติดตั้งบน Windows อัปเดตตัวเองจากเซิร์ฟเวอร์ของคุณ ด้วยไฟล์อัปเดตที่เซ็นด้วยกุญแจของคุณ"],
  ]],
  ["Reference", "อ้างอิง", [
    ["/LANGUAGE", "Supported language", "ภาษาที่ใช้ได้",
      "Every part of TypeScript, JSX and React that Recur can compile, and what it reports as an error.",
      "TypeScript, JSX และ React ส่วนไหนที่ Recur แปลงได้ และส่วนไหนที่แจ้งเป็น error"],
    ["/reference/css", "Supported CSS", "CSS ที่ใช้ได้",
      "The CSS that works in Recur apps: selectors, flexbox, grid, transitions, media queries and variables.",
      "CSS ที่ใช้ได้ในแอป Recur ทั้ง selector, flexbox, grid, transition, media query และตัวแปร"],
    ["/reference/recur-json", "recur.json", "recur.json",
      "Every setting in recur.json: the window, permissions, limits, the installer and updates.",
      "ค่าทุกตัวใน recur.json ทั้งหน้าต่าง สิทธิ์ เพดาน ตัวติดตั้ง และการอัปเดต"],
    ["/reference/errors", "Error codes and limits", "รหัส error และเพดาน",
      "The error codes a Recur app can get from files, the network and commands, and the limits on size and number.",
      "รหัส error ที่แอป Recur ได้จากไฟล์ เน็ต และคำสั่ง พร้อมเพดานของขนาดและจำนวน"],
    ["/SUPPORT", "Platform support", "ระบบที่รองรับ",
      "Which versions of Windows, Linux and macOS run Recur apps, what was really tested, and what is only expected to work.",
      "Windows, Linux และ macOS รุ่นไหนเปิดแอป Recur ได้ อะไรลองจริงแล้ว และอะไรแค่คาดว่าได้"],
    ["/MEMORY", "Measurements", "ผลวัดแรมและ CPU",
      "Measured memory and CPU use of the Recur example apps on Windows and Linux.",
      "ผลวัดแรมและ CPU ของแอปตัวอย่าง Recur บน Windows และ Linux"],
  ]],
];
/** The components are a part of their own, with their own menu and search. */
const components: typeof pages = [
  ["Recur UI", "Recur UI", [
    ["/components/", "Overview", "ภาพรวม",
      "Ready-made components for Recur desktop apps: buttons, fields, cards, dialogs and a title bar, in light and dark. Try them in the browser and copy the code.",
      "คอมโพเนนต์พร้อมใช้สำหรับแอปเดสก์ท็อป Recur ทั้งปุ่ม ช่องกรอก การ์ด กล่องโต้ตอบ และแถบหัวหน้าต่าง มีทั้งโหมดสว่างและมืด ลองกดและคัดลอกโค้ดได้"],
    ["/components/start", "Start", "เริ่มใช้",
      "Use recur/ui in a desktop app: one import for the look, your own colors, and small helpers for the layout.",
      "ใช้ recur/ui ในแอปเดสก์ท็อป import บรรทัดเดียวได้หน้าตา เปลี่ยนเป็นสีของคุณเอง และตัวช่วยจัดวาง"],
  ]],
  ["Components", "คอมโพเนนต์", [
    ["/components/button", "Button", "Button",
      "Buttons for a Recur desktop app: main, outline, plain and delete, in two sizes, with icons and disabled.",
      "ปุ่มสำหรับแอปเดสก์ท็อป Recur ทั้งปุ่มหลัก ปุ่มมีกรอบ ปุ่มเรียบ และปุ่มลบ มีสองขนาด ใส่ไอคอนและปิดใช้งานได้"],
    ["/components/input", "Input", "Input",
      "Text fields for a Recur desktop app, with labels, help text, several lines and a form.",
      "ช่องกรอกข้อความสำหรับแอปเดสก์ท็อป Recur พร้อมป้ายชื่อ คำอธิบาย หลายบรรทัด และฟอร์ม"],
    ["/components/checkbox", "Checkbox and Radio", "Checkbox และ Radio",
      "Checkboxes and radio buttons for a Recur desktop app, in the colors of your theme.",
      "ช่องติ๊กและปุ่มตัวเลือกสำหรับแอปเดสก์ท็อป Recur ใช้สีตามธีมของแอป"],
    ["/components/card", "Card", "Card",
      "Cards that group what belongs together in a Recur desktop app: a heading, content and buttons.",
      "การ์ดสำหรับจัดกลุ่มเนื้อหาในแอปเดสก์ท็อป Recur มีหัวข้อ เนื้อหา และปุ่ม"],
    ["/components/badge", "Badge", "Badge",
      "Small labels that show a state in a Recur desktop app: neutral, good, warning and bad.",
      "ป้ายเล็กบอกสถานะในแอปเดสก์ท็อป Recur ทั้งแบบทั่วไป ดี เตือน และมีปัญหา"],
    ["/components/dialog", "Dialog", "Dialog",
      "A dialog for a Recur desktop app that keeps the keyboard inside, closes with Esc and stops the page behind it from scrolling.",
      "กล่องโต้ตอบสำหรับแอปเดสก์ท็อป Recur ปุ่ม Tab ไม่หลุดออกไป ปิดด้วย Esc และหน้าด้านหลังเลื่อนไม่ได้"],
    ["/components/window", "Window", "Window",
      "A title bar for a Recur desktop app that follows your theme, with minimize, maximize and close buttons.",
      "แถบหัวหน้าต่างสำหรับแอปเดสก์ท็อป Recur ที่เข้ากับธีม พร้อมปุ่มย่อ ขยาย และปิด"],
  ]],
];
const menu = (list: typeof pages, thai: boolean) =>
  list.map(([en, th, items]) => ({
    text: thai ? th : en,
    items: items.map(([link, en, th]) => ({ text: thai ? th : en, link: thai ? "/th" + link : link })),
  }));
const sidebar = (thai: boolean) => {
  const front = thai ? "/th/" : "/";
  return { [front]: menu(pages, thai), [`${front}components/`]: menu(components, thai) };
};

const about = new Map([...pages, ...components].flatMap(([, , items]) => items.flatMap(([link, , , en, th]) => {
  const file = link.replace(/\/$/, "/index") + ".md";
  return [[file.slice(1), en], ["th" + file, th]] as [string, string][];
})));

const edit = `${repo}/edit/main/docs/:path`;

export default defineConfig({
  title: "Recur",
  base,
  // Only on the computer of whoever works on Recur itself.
  srcExclude: ["PLAN.md"],
  head: [["link", { rel: "icon", type: "image/svg+xml", href: `${base}icon.svg` }]],
  transformPageData: (page) => ({ description: about.get(page.relativePath) ?? page.description }),
  transformHead: ({ pageData: { relativePath: path }, title, description, assets }) => [
    // Asked for at once, or the text jumps when the font comes.
    ...assets.filter((a) => a.endsWith(".ttf")).map((href) => ["link", { rel: "preload", as: "font", type: "font/ttf", crossorigin: "", href }] as [string, Record<string, string>]),
    ...(about.has(path) ? tags(path.replace(/^th\//, "").replace(/index\.md$|md$/, (end) => (end === "md" ? "html" : "")), path.startsWith("th/"), title, description) : []),
  ],
  sitemap: {
    hostname: site,
    // The home page is not one of these pages.
    transformItems: (pages) => [...["", "th/"].map((url) => ({ url, links: [{ lang: "en", url: "" }, { lang: "th", url: "th/" }] })), ...pages],
  },
  vite: {
    // The fonts of the apps and recur/ui lie outside of this folder.
    server: { fs: { allow: [".."] } },
    // The examples of the components run in the page, with React in the place of Recur. preview.ts adds the CSS.
    esbuild: { jsx: "automatic" },
    resolve: {
      dedupe: ["react"],
      alias: [
        { find: /^recur(\/ui\.css)?$/, replacement: fileURLToPath(new URL("theme/recur.ts", import.meta.url)) },
        { find: /^recur\/ui$/, replacement: fileURLToPath(new URL("../../crates/recur-compiler/lib/ui.tsx", import.meta.url)) },
      ],
    },
  },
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
          { text: "Docs", link: "/start", activeMatch: "^/(?!components/)" },
          { text: "Components", link: "/components/", activeMatch: "^/components/" },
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
          { text: "คู่มือ", link: "/th/start", activeMatch: "^/th/(?!components/)" },
          { text: "คอมโพเนนต์", link: "/th/components/", activeMatch: "^/th/components/" },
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
          searchOptions: {
            // Every word has to be there, or half of all pages match.
            combineWith: "AND",
            fuzzy: false,
            // The docs and the components are searched apart, from wherever one is.
            filter: ({ id }: { id: string }) => id.includes("/components/") === location.pathname.includes("/components/"),
          },
        },
      },
    },
  },
});
