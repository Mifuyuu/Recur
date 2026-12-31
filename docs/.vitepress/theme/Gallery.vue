<script setup lang="ts">
import { useData, withBase } from "vitepress";

/** The front page of the components: one sheet with all of them running. */
const { lang, theme } = useData();
const thai = lang.value === "th";
// The menu of these pages, without its first part, as a list of everything there is.
const all = (theme.value.sidebar[thai ? "/th/components/" : "/components/"] as { text: string; items: { text: string; link: string }[] }[]).slice(1);
const page = (name: string) => withBase(`${thai ? "/th" : ""}/components/${name}.html`);
// Example, its page, the width of the example, and the name and columns of its place.
const tiles: [string, string, number | undefined, string, string][] = [
  ["bar-chart", "bar-chart", 460, "Bar chart", "wide tall"],
  ["button", "button", undefined, "Button", "wide"],
  ["checkbox", "checkbox", undefined, "Checkbox", ""],
  ["switch", "switch", undefined, "Switch", ""],
  ["command", "command", 400, "Command", "wide tall"],
  ["pie-chart", "pie-chart", 400, "Pie chart", "wide tall"],
  ["calendar", "calendar", undefined, "Calendar", "wide tall"],
  ["line-chart", "line-chart", 460, "Line chart", "wide tall"],
  ["input-otp", "input-otp", undefined, "Input OTP", "wide"],
  ["dialog", "dialog", undefined, "Dialog", ""],
  ["toast", "toast", undefined, "Toast", ""],
  ["data-table", "data-table", 460, "Data table", "wide tall"],
  ["overview", "start", 340, thai ? "ใช้ร่วมกัน" : "Together", "wide tall"],
  ["accordion", "accordion", 380, "Accordion", "wide"],
  ["alert", "alert", 420, "Alert", "wide tall"],
  ["progress", "progress", 340, "Progress", "wide"],
  ["window", "window", 0, "Window", "wide tall window"],
  ["area-chart", "area-chart", 460, "Area chart", "wide tall"],
];
</script>

<template>
  <main class="gallery">
    <header>
      <h1>Recur UI</h1>
      <p v-if="thai">ปุ่ม เมนู กล่องโต้ตอบ ตาราง และกราฟที่เคลื่อนไหว สำหรับแอปที่ทำด้วย Recur ทั้งโหมดสว่างและมืด มากับ Recur อยู่แล้ว ไม่ต้องติดตั้งอะไร ทุกชิ้นข้างล่างใช้งานได้จริง ลองกดได้เลย</p>
      <p v-else>Buttons, menus, dialogs, tables and moving charts for the apps you make with Recur, in light and dark. They come with Recur, so there is nothing to install. Everything below is running: go ahead and click.</p>
      <div>
        <a class="start" :href="page('start')">{{ thai ? "ใช้ในแอปของคุณ" : "Use it in your app" }}</a>
        <code>import { LineChart } from "recur/ui";</code>
      </div>
    </header>
    <div class="sheet">
      <section v-for="[name, to, width, title, place] in tiles" :key="name" :class="place">
        <a :href="page(to)">{{ title }}</a>
        <Example :name :width :height="name === 'window' ? 270 : 140" />
      </section>
    </div>
    <nav :aria-label="thai ? 'คอมโพเนนต์ทั้งหมด' : 'All components'">
      <section v-for="group in all" :key="group.text">
        <h2>{{ group.text }}</h2>
        <a v-for="c in group.items" :key="c.link" :href="withBase(`${c.link}.html`)">{{ c.text }}</a>
      </section>
    </nav>
  </main>
</template>

<style scoped>
.gallery { max-width: 1240px; margin: 0 auto; padding: 64px 32px 96px; }
header { max-width: 640px; }
h1 { font-size: 48px; font-weight: 600; line-height: 1.15; letter-spacing: -0.02em; }
header p { margin-top: 16px; color: var(--vp-c-text-2); font-size: 17px; line-height: 1.7; text-wrap: pretty; }
header div { display: flex; flex-wrap: wrap; align-items: center; gap: 12px 20px; margin-top: 28px; }
.start { padding: 9px 18px; border-radius: 8px; background: var(--vp-c-text-1); color: var(--vp-c-bg); font-size: 15px; font-weight: 500; transition: opacity 0.15s; }
.start:hover { opacity: 0.85; }
code { color: var(--vp-c-text-2); font-size: 14px; }

/* The lines are the gaps between the places. */
.sheet { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 1px; margin-top: 56px; overflow: hidden; border: 1px solid var(--vp-c-divider); border-radius: 16px; background: var(--vp-c-divider); }
.sheet section { position: relative; display: flex; min-height: 230px; background: var(--vp-c-bg); }
.wide { grid-column: span 2; }
.tall { grid-row: span 2; }
.sheet section > a { position: absolute; z-index: 1; top: 14px; left: 18px; color: var(--vp-c-text-2); font-size: 13px; font-weight: 500; }
.sheet section > a:hover { color: var(--vp-c-text-1); text-decoration: underline; text-underline-offset: 4px; }
section :deep(.example) { display: flex; flex: 1; min-width: 0; margin: 0; border: 0; border-radius: 0; }
nav { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 32px 24px; margin-top: 56px; }
nav section { display: flex; flex-direction: column; align-items: flex-start; gap: 7px; }
nav h2 { margin-bottom: 5px; font-size: 14px; font-weight: 600; }
nav a { color: var(--vp-c-text-2); font-size: 14px; }
nav a:hover { color: var(--vp-c-text-1); text-decoration: underline; text-underline-offset: 4px; }
/* Below the name, which would touch what fills its place. */
.sheet section:not(.window) { padding-top: 24px; }
/* As high as what is in it, or as its place. */
section :deep(.stage) { flex: 1; min-height: 100%; }
.window :deep(.example) { margin: 52px 32px 32px; border: 1px solid var(--vp-c-divider); border-radius: 10px; }

@media (max-width: 860px) {
  .gallery { padding: 40px 24px 64px; }
  h1 { font-size: 38px; }
  .sheet { grid-template-columns: repeat(2, minmax(0, 1fr)); }
}
@media (max-width: 560px) {
  .sheet { grid-template-columns: minmax(0, 1fr); }
  .wide { grid-column: auto; }
  .sheet section { min-height: 190px; }
  .window :deep(.example) { margin: 46px 16px 16px; }
}
</style>
