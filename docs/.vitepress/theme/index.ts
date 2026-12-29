import DefaultTheme from "vitepress/theme-without-fonts";
import type { Theme } from "vitepress";
import Compare from "./Compare.vue";
import "./style.css";

export default {
  extends: DefaultTheme,
  enhanceApp: ({ app }) => void app.component("Compare", Compare),
} satisfies Theme;
