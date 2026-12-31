import { createServer, defineConfig } from "vite";
import { site, tags } from "../seo";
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
          const thai = path.includes("/th/");
          const [, title, description] = html.match(/<title>(.+)<\/title>[^]+?name="description" content="(.+?)"/)!;
          const app = {
            "@context": "https://schema.org", "@type": "SoftwareApplication", name: "Recur", description, url: thai ? `${site}th/` : site, image: `${site}social.png`,
            applicationCategory: "DeveloperApplication", operatingSystem: "Windows, Linux, macOS", softwareVersion: version.slice(1),
            downloadUrl: "https://github.com/Mifuyuu/Recur/releases/latest", offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
          };
          return {
            html: html.replace("<!--page-->", render(thai)),
            tags: [
              ...tags("", thai, title, description).map(([tag, attrs]) => ({ tag, attrs, injectTo: "head" as const })),
              { tag: "script", attrs: { type: "application/ld+json" }, children: JSON.stringify(app), injectTo: "head" as const },
            ],
          };
        } finally {
          await vite.close();
        }
      },
    },
  ],
});
