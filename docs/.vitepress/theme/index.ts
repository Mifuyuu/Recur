import DefaultTheme from "vitepress/theme-without-fonts";
import { withBase, type Theme } from "vitepress";
import Example from "./Example.vue";
import Gallery from "./Gallery.vue";
import "./style.css";
import "./components.css";

export default {
  extends: DefaultTheme,
  enhanceApp({ app, router }) {
    app.component("Example", Example).component("Gallery", Gallery);
    // The home pages are not made by VitePress (see docs/home), so the browser has to load them itself.
    if (import.meta.env.DEV || import.meta.env.SSR) return;
    const homes = [withBase("/"), withBase("/th/")];
    router.onBeforeRouteChange = (to) => {
      if (!homes.includes(new URL(to, location.href).pathname)) return;
      location.assign(to);
      return false;
    };
  },
} satisfies Theme;
