// node --experimental-strip-types expected.mjs > expected.txt
import { lines } from "./src/lines.ts";
import { more } from "./src/more.ts";
import { odd } from "./src/odd.ts";
for (const l of [...lines(), ...more(), ...odd()]) console.log(l.replace(/\s+/g, " ").trim());
