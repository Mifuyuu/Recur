import { createElement, type ComponentType } from "react";
import { createRoot } from "react-dom/client";
import regular from "../../../crates/recur-runtime/assets/IBMPlexSansThai-Regular.ttf?url";
import medium from "../../../crates/recur-runtime/assets/IBMPlexSansThai-Medium.ttf?url";
import semiBold from "../../../crates/recur-runtime/assets/IBMPlexSansThai-SemiBold.ttf?url";
import ui from "../../../crates/recur-compiler/lib/ui.css?raw";
import browser from "./browser.css?raw";

const apps = import.meta.glob<ComponentType>(["../../components/examples/*.tsx", "../../th/components/examples/*.tsx"], { import: "default" });
const fonts = [regular, medium, semiBold];

type Size = { height: number; width?: number; top?: boolean; over?: number };

/**
 * Runs an example inside `frame`, with the same recur/ui that apps get. `width` 0 fills the frame, without a margin.
 * With `over` the frame is that high, but only its stage can be seen until something opens on top of the page.
 */
export async function show(frame: HTMLIFrameElement, example: string, { height: least, width, top, over }: Size) {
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
  page.body.classList.toggle("top", !!top || !!over);
  if (over) page.body.style.background = "transparent";
  page.body.append(app);
  const root = createRoot(app);
  root.render(createElement(App));

  const slide = () => page.querySelectorAll<HTMLInputElement>("input[type=range]").forEach((r) => {
    const part = (Number(r.value) - Number(r.min)) / (Number(r.max) - Number(r.min));
    r.style.setProperty("--at", `calc(7px + (100% - 14px) * ${part})`);
  });
  page.addEventListener("input", slide);
  const stage = frame.parentElement!;
  const size = new ResizeObserver(() => {
    const high = Math.max(least, app.offsetHeight + 2 * margin);
    stage.style.height = `${high}px`;
    if (over) app.style.marginTop = `${(high - app.offsetHeight) / 2}px`;
    slide();
  });
  size.observe(app);
  const open = new MutationObserver(() => stage.classList.toggle("open", !!page.querySelector(".ui-pop-back, .ui-tooltip-back")));
  if (over) open.observe(app, { childList: true, subtree: true });
  // The site has a switch of its own, so what the computer prefers does not count.
  const darkRules = [...style.sheet!.cssRules].map((r) => (r as CSSMediaRule).media).filter((m) => m?.mediaText.includes("color-scheme"));
  return {
    dark(on: boolean) {
      page.documentElement.style.colorScheme = on ? "dark" : "light";
      for (const m of darkRules) m.mediaText = on ? "all" : "not all";
    },
    stop() {
      size.disconnect();
      open.disconnect();
      root.unmount();
    },
  };
}
