import { createServer, defineConfig } from "vite";
import { version } from "../version";

const base = process.env.RENDER ? "/" : "/Recur/";
const define = { VERSION: JSON.stringify(version) };

// The home page. It is built into the same folder as the docs, which are built first.
export default defineConfig({
  root: import.meta.dirname,
  base,
  define,
  publicDir: "../public",
  esbuild: { jsx: "automatic" },
  server: { fs: { allow: ["../.."] } },
  build: {
    outDir: "../.vitepress/dist",
    emptyOutDir: false,
    rollupOptions: { input: ["index.html", "th/index.html"].map((p) => `${import.meta.dirname}/${p}`) },
  },
  plugins: [
    {
      name: "write-the-page-into-the-html",
      // So that it can be read before, or without, JavaScript.
      async transformIndexHtml(html, { path }) {
        const vite = await createServer({ configFile: false, root: import.meta.dirname, base, define, esbuild: { jsx: "automatic" }, server: { middlewareMode: true, ws: false }, appType: "custom" });
        try {
          const { render } = await vite.ssrLoadModule("/render.tsx");
          return html.replace("<!--page-->", render(path.includes("/th/")));
        } finally {
          await vite.close();
        }
      },
    },
  ],
});
