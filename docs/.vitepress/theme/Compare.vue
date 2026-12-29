<script setup lang="ts">
// Memory as areas on one scale, and the measured opening times played back as they were.
import { computed, onUnmounted, ref } from "vue";
import { useData } from "vitepress";

const { lang } = useData();
const thai = computed(() => lang.value === "th");
const t = (en: string, th: string) => (thai.value ? th : en);

// Recur v0.4 and Tauri on one Windows 11 computer, median of 3 rounds: docs/MEMORY.md
const apps = [
  { en: "Counter", th: "ตัวนับเลข", mb: [3.1, 71.2], ms: [115, 666] },
  { en: "List of 1,000 rows", th: "รายการ 1,000 แถว", mb: [7.6, 94.4], ms: [197, 681] },
  { en: "Task board", th: "กระดานงาน", mb: [4.9, 72.6], ms: [134, 680] },
];
const LARGEST = 94.4;
const at = ref(0);
const app = computed(() => apps[at.value]);
const open = ref([true, true]);
const side = (mb: number) => `${Math.sqrt(mb / LARGEST) * 100}%`;

let timers: ReturnType<typeof setTimeout>[] = [];
const stop = () => timers.forEach(clearTimeout);
function play() {
  stop();
  open.value = [false, false];
  // A moment of nothing first, so that the eye is ready.
  timers = app.value.ms.map((ms, i) => setTimeout(() => (open.value[i] = true), 500 + ms));
}
function choose(i: number) {
  stop();
  open.value = [true, true];
  at.value = i;
}
onUnmounted(stop);
</script>

<template>
  <div class="compare">
    <div class="controls">
      <div class="apps" role="group" :aria-label="t('App', 'แอป')">
        <button v-for="(a, i) in apps" :key="a.en" type="button" :aria-pressed="i === at" @click="choose(i)">{{ thai ? a.th : a.en }}</button>
      </div>
      <button type="button" class="play" @click="play">{{ t("Open both", "เปิดพร้อมกัน") }}</button>
    </div>
    <div class="squares">
      <div v-for="(name, i) in ['Recur', 'Tauri']" :key="name" :class="['program', name.toLowerCase()]">
        <div class="area"><div :class="['square', { open: open[i] }]" :style="{ width: side(app.mb[i]) }"></div></div>
        <p class="name">{{ name }}</p>
        <p class="mb">{{ app.mb[i] }} MB</p>
        <p>{{ t(`First picture after ${app.ms[i]} ms`, `เห็นภาพแรกใน ${app.ms[i]} ms`) }}</p>
      </div>
    </div>
  </div>
</template>

<style scoped>
.controls { display: flex; flex-wrap: wrap; gap: 12px; align-items: center; justify-content: space-between; }
.apps { display: flex; flex-wrap: wrap; gap: 4px 24px; }
.apps button { padding: 8px 0; border-bottom: 2px solid transparent; color: var(--vp-c-text-2); font-size: 17px; }
.apps button:hover { color: var(--vp-c-text-1); }
.apps button[aria-pressed="true"] { border-color: var(--vp-c-brand-1); color: var(--vp-c-text-1); font-weight: 700; }
.play { padding: 8px 20px; border-radius: 6px; background: var(--vp-c-brand-3); color: white; font-weight: 700; }
.play:hover { background: var(--vp-c-brand-2); }
button:focus-visible { outline: 2px solid var(--vp-c-brand-1); outline-offset: 3px; }

.squares { display: grid; grid-template-columns: 1fr 1fr; gap: 24px; margin-top: 40px; }
.program { min-width: 0; }
/* Both areas are as large as the largest number, so one MB is the same size everywhere. */
.area { display: flex; align-items: flex-end; max-width: 460px; aspect-ratio: 1; }
.square { aspect-ratio: 1; border-radius: 4px; visibility: hidden; transition: width 300ms ease-out; }
.square.open { visibility: visible; }
.recur .square { background: var(--vp-c-brand-3); }
.tauri .square { background: var(--recur-quiet); }
.program p { margin: 0; line-height: 1.6; color: var(--vp-c-text-2); }
.program .name { margin-top: 20px; color: var(--vp-c-text-1); font-size: 18px; font-weight: 700; }
.program .mb { color: var(--vp-c-text-1); font-size: clamp(32px, 5vw, 60px); font-weight: 700; line-height: 1.2; }
@media (prefers-reduced-motion: reduce) { .square { transition: none; } }
</style>
