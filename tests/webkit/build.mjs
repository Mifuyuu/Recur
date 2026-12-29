import * as esbuild from 'esbuild'; import fs from 'fs'; import path from 'path';
const [dir,out]=process.argv.slice(2); fs.mkdirSync(out,{recursive:true});
fs.writeFileSync(out+'/entry.jsx',`import React from "react"; import {createRoot} from "react-dom/client"; import {flushSync} from "react-dom"; import App from ${JSON.stringify(path.resolve(dir,'src/App.tsx'))}; const r=createRoot(document.body); flushSync(()=>r.render(<App/>)); window.flushSync=flushSync;`);
await esbuild.build({entryPoints:[out+'/entry.jsx'],bundle:true,minify:true,outfile:out+'/app.js',jsx:'automatic',alias:{recur:path.resolve('recur-shim.js')},define:{'process.env.NODE_ENV':'"production"'},nodePaths:[path.resolve('node_modules')],loader:{'.ttf':'dataurl','.png':'file','.jpg':'file','.svg':'file'}});
fs.writeFileSync(out+'/index.html',`<!doctype html><meta charset=utf-8><style>body{font-family:Sarabun}button{font-family:inherit}</style><link rel=stylesheet href=app.css><body><script src=app.js></script>`);
