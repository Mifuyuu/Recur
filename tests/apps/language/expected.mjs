// node --experimental-strip-types expected.mjs > expected.txt
import { dates } from "./src/dates.ts";
import { lines } from "./src/lines.ts";
import { more } from "./src/more.ts";
import { odd } from "./src/odd.ts";
for (const l of [...lines(), ...more(), ...odd(), ...dates()]) console.log(l.replace(/\s+/g, " ").trim());
