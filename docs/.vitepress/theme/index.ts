import DefaultTheme from "vitepress/theme-without-fonts";
import { withBase, type Theme } from "vitepress";
import "./style.css";

export default {
  extends: DefaultTheme,
  enhanceApp({ router }) {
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
