<script setup lang="ts">
import { useData, withBase } from "vitepress";

/** The front page of the components: one sheet with all of them running. */
const thai = useData().lang.value === "th";
const page = (name: string) => withBase(`${thai ? "/th" : ""}/components/${name}.html`);
// Example, its page, the width of the example, and the name and columns of its place.
const tiles: [string, string, number | undefined, string, string][] = [
  ["overview", "start", 340, thai ? "ใช้ร่วมกัน" : "Together", "wide tall"],
  ["button", "button", undefined, "Button", "wide"],
  ["checkbox", "checkbox", undefined, "Checkbox", ""],
  ["radio", "checkbox", undefined, "Radio", ""],
  ["window", "window", 0, "Window", "wide tall window"],
  ["input", "input", 300, "Input", "wide"],
  ["badge", "badge", undefined, "Badge", "wide"],
  ["dialog", "dialog", undefined, "Dialog", "wide"],
  ["card", "card", 380, "Card", "wide"],
];
</script>

<template>
  <main class="gallery">
    <header>
      <h1>Recur UI</h1>
      <p v-if="thai">ปุ่ม ช่องกรอก กล่องโต้ตอบ และแถบหัวหน้าต่าง สำหรับแอปที่ทำด้วย Recur ทั้งโหมดสว่างและมืด มากับ Recur อยู่แล้ว ไม่ต้องติดตั้งอะไร ทุกชิ้นข้างล่างใช้งานได้จริง ลองกดได้เลย</p>
      <p v-else>Buttons, fields, dialogs and a title bar for the apps you make with Recur, in light and dark. They come with Recur, so there is nothing to install. Everything below is running: go ahead and click.</p>
      <div>
        <a class="start" :href="page('start')">{{ thai ? "ใช้ในแอปของคุณ" : "Use it in your app" }}</a>
        <code>import "recur/ui.css";</code>
      </div>
    </header>
    <div class="sheet">
      <section v-for="[name, to, width, title, place] in tiles" :key="name" :class="place">
        <a :href="page(to)">{{ title }}</a>
        <Example :name :width :height="name === 'window' ? 270 : 140" />
      </section>
    </div>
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
section { position: relative; display: flex; min-height: 230px; background: var(--vp-c-bg); }
.wide { grid-column: span 2; }
.tall { grid-row: span 2; }
section > a { position: absolute; z-index: 1; top: 14px; left: 18px; color: var(--vp-c-text-2); font-size: 13px; font-weight: 500; }
section > a:hover { color: var(--vp-c-text-1); text-decoration: underline; text-underline-offset: 4px; }
section :deep(.example) { display: flex; flex: 1; min-width: 0; margin: 0; border: 0; border-radius: 0; }
/* As high as what is in it, or as its place. */
section :deep(.example > *) { min-height: 100%; }
.window :deep(.example) { margin: 52px 32px 32px; border: 1px solid var(--vp-c-divider); border-radius: 10px; }

@media (max-width: 860px) {
  .gallery { padding: 40px 24px 64px; }
  h1 { font-size: 38px; }
  .sheet { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  /* Below the name, which would touch what is as wide as the screen. */
  section:not(.window) { padding-top: 24px; }
}
@media (max-width: 560px) {
  .sheet { grid-template-columns: minmax(0, 1fr); }
  .wide { grid-column: auto; }
  section { min-height: 190px; }
  .window :deep(.example) { margin: 46px 16px 16px; }
}
</style>
