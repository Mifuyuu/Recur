import { createElement, type ComponentType } from "react";
import { createRoot } from "react-dom/client";
import regular from "../../../crates/recur-runtime/assets/IBMPlexSansThai-Regular.ttf?url";
import medium from "../../../crates/recur-runtime/assets/IBMPlexSansThai-Medium.ttf?url";
import semiBold from "../../../crates/recur-runtime/assets/IBMPlexSansThai-SemiBold.ttf?url";
import ui from "../../../crates/recur-compiler/lib/ui.css?raw";
import browser from "./browser.css?raw";

const apps = import.meta.glob<ComponentType>(["../../components/examples/*.tsx", "../../th/components/examples/*.tsx"], { import: "default" });
const fonts = [regular, medium, semiBold];

/** Runs an example inside `frame`, with the same recur/ui that apps get. `width` 0 fills the frame, without a margin. */
export async function show(frame: HTMLIFrameElement, example: string, least: number, width?: number, top?: boolean) {
  const App = await apps[`../../${example}`]();
  const page = frame.contentDocument;
  if (!page) return; // The reader left while this was loading.
  const [style, app] = [page.createElement("style"), page.createElement("div")];
  let font = 0;
  style.textContent = browser + ui.replace(/url\("plex"\)/g, () => `url("${fonts[font++]}")`);
  page.head.append(style);
  app.id = "app";
  if (width !== undefined) app.style.width = width ? `${width}px` : "100%";
  const margin = width === 0 ? 0 : 32;
  app.style.margin = `${margin}px`;
  page.body.classList.toggle("top", !!top);
  page.body.append(app);
  const root = createRoot(app);
  root.render(createElement(App));

  const size = new ResizeObserver(() => (frame.style.height = `${Math.max(least, app.offsetHeight + 2 * margin)}px`));
  size.observe(app);
  // The site has a switch of its own, so what the computer prefers does not count.
  const darkRules = [...style.sheet!.cssRules].map((r) => (r as CSSMediaRule).media).filter((m) => m?.mediaText.includes("color-scheme"));
  return {
    dark(on: boolean) {
      page.documentElement.style.colorScheme = on ? "dark" : "light";
      for (const m of darkRules) m.mediaText = on ? "all" : "not all";
    },
    stop() {
      size.disconnect();
      root.unmount();
    },
  };
}
