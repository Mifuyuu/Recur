<script setup lang="ts">
import { useData, withBase } from "vitepress";

/** Goes away by itself with the version that has recur/ui. */
const { theme, lang } = useData();
const soon = theme.value.siteTitle.startsWith("v0.11.");
</script>

<template>
  <div v-if="soon" class="warning custom-block">
    <p v-if="lang === 'th'">
      <code>recur/ui</code> ยังไม่มีในตัวดาวน์โหลด {{ theme.siteTitle }} จะมาพร้อมรุ่นถัดไป ถ้าอยากใช้ก่อน ให้<a :href="withBase('/th/start.html#ติดตั้ง')">ติดตั้งจากซอร์สโค้ด</a>
    </p>
    <p v-else>
      <code>recur/ui</code> is not in the {{ theme.siteTitle }} download yet. It comes with the next version. To use it today, <a :href="withBase('/start.html#install')">install from the source code</a>.
    </p>
  </div>
</template>
