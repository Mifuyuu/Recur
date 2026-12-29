// node --experimental-strip-types expected.mjs > expected.txt
import { lines } from "./src/lines.ts";
for (const l of lines()) console.log(l.replace(/\s+/g, " ").trim());
