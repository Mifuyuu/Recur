import { useEffect, useRef, useState } from "react";
import Beams from "./Beams";
import type { Words } from "./App";

// Only as much of each language as the lines on this page have.
const TOKENS = /(?<string>"[^"]*")|(?<word>\b(?:const|let|if|else)\b)|(?<number>#[0-9a-f]{6}\b|\b\d[\w.]*)|(?<type><\/?div\b|\b(?:[A-Z]\w*|f64)\b)|(?<name>[\w-]+(?=\(|::<|=["{]|: ))|(?<sign>[{}()[\]<>;:,=?|&.]+)/g;

export function Code({ children }: { children: string }) {
  const parts = [];
  let end = 0;
  for (const m of children.matchAll(TOKENS)) {
    const kind = Object.keys(m.groups!).find((k) => m.groups![k])!;
    parts.push(children.slice(end, m.index), <span className={`is-${kind}`} key={m.index}>{m[0]}</span>);
    end = m.index + m[0].length;
  }
  return <>{parts}{children.slice(end)}</>;
}

/** Does `next` again and again until the returned function is called, which is when someone takes over. */
function useUntilTouched(next: () => void, ms: number) {
  const [touched, setTouched] = useState(false);
  const latest = useRef(next);
  latest.current = next;
  useEffect(() => {
    if (touched || matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const timer = setInterval(() => latest.current(), ms);
    return () => clearInterval(timer);
  }, [touched, ms]);
  return () => setTouched(true);
}

// Lines of examples/counter/src/App.tsx, and what `recur build` makes of each.
const LINES = [
  ["const [count, setCount] = useState(0);", "let (v1_count, v2_setCount) = cx.use_state::<f64>(0, |st| 0.0f64);"],
  ["const [step, setStep] = useState(1);", "let (v3_step, v4_setStep) = cx.use_state::<f64>(1, |st| 1.0f64);"],
  ['<div className={count < 0 ? "number negative" : "number"}>', '{ let c = (if (v1_count < 0.0f64) { Str::Static("number negative") } else { Str::Static("number") }); cx.open_dynamic(Tag::Div, 9, &c); }'],
  ["  {count}", "{ let t = Str::from(num(v1_count)); cx.text(10, t); }"],
  ["</div>", "cx.close();"],
];
// From the code section of the counter.exe that came out.
const BYTES =
  "89 c0 e8 6e 14 1b 00 0f 0b 48 83 ec 28 41 0f b6 c1 0f b6 0c 01 48 83 f9 57 75 09 48 8d 05 66 01 1c 00 eb 0d 49 39 c8 76 1e 48 8d 04 89 48 8d 04 c2 80 38 0a 48 8b 50 18 75 06 48 8b 40 10 eb 02 31 c0 48 83 c4 28 c3 48 8d 05 ca 01 1c 00 4c 89 c2 49 89 c0 e8 1c 14 1b 00 0f 0b 48 83 ec 28 80 f9 57 75 09 48 8d 05 1d 01 1c 00 eb 10 0f b6 c9 49 39 c8 76 1a 48 8d 04 89 48 8d 04 c2 80 38 1a 75 06 48 8b 40 08 eb 02 31 c0 48 83 c4 28 c3 48 8d 05 82 01 1c 00 4c 89 c2 49 89 c0 e8 d4 13 1b 00 0f 0b 48 83 ec 28 41 0f b6 c1 0f b6 0c 01 48 83 f9 57 75 09 48 8d 0d cc 00 1c 00 eb 0d 49 39 c8 76 21 48 8d 04 89 48 8d 0c c2 31 d2 80 39 09 48 0f 44 51 18 b8 01 00 00 00 48 0f 44 41 10 48 83 c4 28 c3 48 8d 05 2d 01 1c 00 4c 89 c2 49 89 c0 e8 7f 13 1b 00 0f 0b 48 83 ec 28 41 0f b6 c1 0f b6 0c 01 48 83 f9 57 75 09 48 8d 0d 77 00 1c 00 eb 0d 49 39 c8 76 1a 48 8d 04 89 48 8d 0c c2 31 c0 80 39 05 0f 94 c0 f3 0f 10 41 04 48 83 c4 28 c3 48 8d 05 df 00 1c 00 4c 89 c2 49 89 c0 e8 31 13 1b 00 0f 0b 48 83 ec 28 41 0f b6 c1 0f b6 0c 01 48 83 f9 57 75 09 48 8d 0d 29 00 1c 00 eb 0d 49 39 c8 76 1a 48 8d 04 89 48 8d 0c c2 31 c0 80 39 04 0f 94 c0 f2 0f 10 41 08 48 83 c4 28 c3 48 8d 05 91 00 1c 00 4c 89 c2 49 89 c0 e8 e3 12";

/** A bar of light turns TSX into Rust, and Rust into the bytes of the program. */
export default function Compiled({ t }: { t: Words }) {
  const [{ at, moved }, set] = useState({ at: 0, moved: "" });
  // `moved` is which of the two edges moves: into Rust, or into bytes.
  const go = (to: number) => set((was) => ({ at: to, moved: to === was.at ? was.moved : to === 2 || was.at === 2 ? "two" : "one" }));
  const touch = useUntilTouched(() => go((at + 1) % 3), 4200);
  return (
    <div className="show lit">
      <Beams />
      <div className="tabs" role="group" aria-label={t("What to show", "เลือกสิ่งที่แสดง")}>
        {["TSX", "Rust", t("Program", "โปรแกรม")].map((name, i) => (
          <button type="button" key={i} aria-pressed={i === at} onClick={() => (touch(), go(i))}>
            {name}
          </button>
        ))}
      </div>
      <div className={`panel code at-${at}`} translate="no">
        {LINES.map(([tsx, rust]) => (
          <div className="line" key={tsx}>
            <code className="tsx" aria-hidden={at !== 0}><Code>{tsx}</Code></code>
            <code className="rust" aria-hidden={at !== 1}><Code>{rust}</Code></code>
          </div>
        ))}
        <code className="bytes" aria-hidden="true">{BYTES}</code>
        <i className={`head ${moved}`} key={at} />
      </div>
    </div>
  );
}
