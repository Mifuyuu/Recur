// node web.mjs <app folder> <output folder>
// Bundles the same .tsx and .css files as the Recur app with real React, ready for Tauri.
import * as esbuild from 'esbuild';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const [app, out] = process.argv.slice(2).map((p) => path.resolve(p));
const { title } = JSON.parse(fs.readFileSync(path.join(app, 'recur.json'), 'utf8'));
fs.rmSync(out, { recursive: true, force: true });
fs.mkdirSync(out, { recursive: true });

await esbuild.build({
  stdin: {
    contents: `import { createRoot } from 'react-dom/client';
import App from ${JSON.stringify(path.join(app, 'src/App.tsx'))};
createRoot(document.getElementById('root')).render(<App />);`,
    resolveDir: here,
    loader: 'jsx',
  },
  bundle: true,
  minify: true,
  jsx: 'automatic',
  outfile: path.join(out, 'app.js'),
  alias: { recur: path.join(here, 'recur-react.js') },
  define: { 'process.env.NODE_ENV': '"production"' },
  nodePaths: [path.join(here, 'node_modules')],
  loader: { '.png': 'file', '.jpg': 'file', '.jpeg': 'file' },
});

// The same two fonts that Recur has inside.
for (const f of ['Sarabun-Regular.ttf', 'Sarabun-Bold.ttf']) {
  fs.copyFileSync(path.join(here, '../../crates/recur-runtime/assets', f), path.join(out, f));
}
fs.writeFileSync(
  path.join(out, 'index.html'),
  `<!doctype html>
<html lang="th">
<meta charset="utf-8">
<title>${title}</title>
<style>
@font-face { font-family: Sarabun; src: url(Sarabun-Regular.ttf); font-weight: 400; }
@font-face { font-family: Sarabun; src: url(Sarabun-Bold.ttf); font-weight: 700; }
body { font-family: Sarabun, sans-serif; }
button, input, textarea { font-family: inherit; }
</style>
<link rel="stylesheet" href="app.css">
<body><div id="root"></div><script src="app.js"></script></body>
</html>
`,
);
