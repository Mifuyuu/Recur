<script setup lang="ts">
import { useData } from "vitepress";
import { onMounted, onUnmounted, ref, watchEffect } from "vue";

/** `examples/<name>.tsx` beside the page, running. Its code goes into the slot. */
const { name, height = 140, width, top, over } = defineProps<{ name: string; height?: number; width?: number; top?: boolean; over?: number }>();
const { isDark, lang } = useData();
const thai = lang.value === "th";
const place = ref<HTMLElement>();
const here = ref(false);
const preview = ref<Awaited<ReturnType<typeof import("./preview").show>>>();
let gone = false;

// Only in the browser, or the frame may have loaded before anybody listens.
// And only when the reader comes near, since a page can have dozens of them.
let near: IntersectionObserver | undefined;
onMounted(() => {
  near = new IntersectionObserver((seen) => {
    if (!seen.some((s) => s.isIntersecting)) return;
    here.value = true;
    near?.disconnect();
  }, { rootMargin: "400px" });
  near.observe(place.value!);
});
async function load(e: Event) {
  const frame = e.target as HTMLIFrameElement;
  const { show } = await import("./preview");
  if (!gone) preview.value = await show(frame, `${thai ? "th/" : ""}components/examples/${name}.tsx`, { height, width, top, over });
}
watchEffect(() => preview.value?.dark(isDark.value));
onUnmounted(() => {
  gone = true;
  near?.disconnect();
  preview.value?.stop();
});
</script>

<template>
  <div ref="place" class="example">
    <div class="stage" :style="{ height: `${height}px` }">
      <iframe v-if="here" :title="`${thai ? 'ตัวอย่าง' : 'Example'}: ${name}`" :class="{ ready: preview }" :style="{ height: over ? `${over}px` : '100%' }" :srcdoc="`<!doctype html><html lang='${lang}'><head></head><body></body></html>`" @load="load" />
    </div>
    <slot />
  </div>
</template>

<style scoped>
.example { margin: 20px 0 32px; border: 1px solid var(--vp-c-divider); border-radius: 12px; }
.stage { position: relative; overflow: hidden; border-radius: 11px 11px 0 0; }
.stage:last-child { border-radius: 11px; }
/* A menu may cover the code below. */
.stage.open { z-index: 10; overflow: visible; }
iframe { position: absolute; top: 0; left: 0; width: 100%; border: 0; opacity: 0; transition: opacity 0.15s; }
iframe.ready { opacity: 1; }
.example :deep(div[class*="language-"]) { margin: 0; border-top: 1px solid var(--vp-c-divider); border-radius: 0 0 11px 11px; }
</style>
