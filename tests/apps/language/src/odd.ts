// The same features in less usual places.
type Tree = { value: number; left: Tree | null; right: Tree | null };
type Shape = { kind: "circle" | "square"; size: number; label?: string };
type Handler = { name: string; run?: (n: number) => string; items?: string[] };
type Pair = { a: string | null; b: string | null };

function insert(t: Tree | null, value: number): Tree {
  if (t === null) return { value, left: null, right: null };
  if (value < t.value) return { ...t, left: insert(t.left, value) };
  return { ...t, right: insert(t.right, value) };
}
function inOrder(t: Tree | null): number[] {
  return t ? [...inOrder(t.left), t.value, ...inOrder(t.right)] : [];
}
function height(t: Tree | null): number {
  if (!t) return 0;
  return 1 + Math.max(height(t.left), height(t.right));
}
function area(s: Shape): number {
  switch (s.kind) {
    case "circle":
      return Math.round(Math.PI * s.size * s.size);
    case "square":
      return s.size ** 2;
    default:
      return 0;
  }
}
function nested(limit: number): string {
  let out = "";
  for (let i = 0; i < limit; i++) {
    for (let j = i; ; j++) {
      if (j > 4) break;
      if ((i + j) % 2) continue;
      let k = j;
      while (k > 0) {
        k = Math.floor(k / 2);
        out += k;
      }
    }
    out += ";";
  }
  return out;
}
function count(words: string[]): string {
  let seen: { word: string; n: number }[] = [];
  for (const { word, n } of words.map((w) => ({ word: w.toLowerCase(), n: 1 }))) {
    const old = seen.find((s) => s.word === word);
    if (old) seen = seen.map((s) => (s.word === word ? { ...s, n: s.n + n } : s));
    else seen = [...seen, { word, n }];
  }
  return seen
    .toSorted((x, y) => y.n - x.n || (x.word < y.word ? -1 : 1))
    .map((s) => `${s.word}=${s.n}`)
    .join(" ");
}
function handle(h: Handler, n: number): string {
  const { name, run, items = ["none"] } = h;
  const r = run ? run(n) : "idle";
  return `${name}:${r}:${h.run?.(n + 1) ?? "-"}:${items.join("+")}:${h.items?.[0] ?? "?"}:${h.items?.length ?? 0}`;
}
function same(p: Pair): string {
  const x = p.a === p.b;
  if (p.a !== null && p.b !== null) return `${x} ${p.a.length + p.b.length}`;
  if (p.a === null) {
    return `${x} ${p.b ?? "both"}`;
  } else {
    return `${x} ${p.a}`;
  }
}
function counter() {
  let n = 0;
  let last: string | null = null;
  const step = (by: number) => {
    n += by;
    last = `s${n}`;
    return n;
  };
  const more = () => step(5) + step(1);
  return `${more()} ${n} ${last ?? "never"} `;
}
function swap(): string {
  let a = 1;
  let b = 2;
  for (let i = 0; i < 5; i++) {
    const t = a;
    a = b;
    b = t + a;
  }
  let on = false;
  on = !on;
  let list = [1];
  list = [...list, 2];
  list = list.concat([3]);
  let o = { x: 1, y: 2 };
  o = { ...o, x: o.y + 5 };
  let f = (n: number) => n + 1;
  const g = f;
  f = (n) => g(n) * 2;
  return `${a} ${b} ${on} ${list.join()} ${o.x} ${f(3)}`;
}
function maybes(xs: (number | undefined)[]): string {
  let sum = 0;
  let missing = 0;
  for (const x of xs) {
    if (x === undefined) {
      missing++;
      continue;
    }
    sum += x;
  }
  const last = xs.at(-1);
  const other = xs[0] ?? xs[1] ?? 100;
  const mixed: number | null = xs[0] ?? null;
  return `${sum} ${missing} ${last === undefined} ${other} ${mixed === null}`;
}
function rec(n: number): { v: number } | null {
  if (n <= 0) return null;
  return { v: n };
}
function chain(n: number): string {
  let found: { v: number } | null = null;
  let tries = 0;
  while (found === null && tries < 5) {
    tries++;
    found = rec(tries - n);
  }
  if (found === null) return "gave up";
  return `after ${tries} ${found.v}`;
}
function ifs(a: number | null, b: string | undefined): string {
  if (a !== null && a > 3) return "big " + a;
  if (!(a === null || b === undefined)) return `${a + b.length}`;
  if (a === null && b) return b.toUpperCase();
  return a === null ? "neither" : a > 0 ? `${a} up` : `${a} down`;
}
function truths(s: string, n: number, t: string | null, m: number | undefined): string {
  const yes = (b: boolean) => (b ? "T" : "F");
  return yes(!s) + yes(!!n) + (t ? String(t.length) : "-") + (m ? String(m + 1) : "-") + yes(s && n ? true : false) + yes(t || m ? true : false);
}
const LIMITS: { low: number | null; high?: number } = { low: null };
const ORDER: { b: string; a: number } = { a: 1, b: "two" };

function destructuring(): string {
  const [first, , third = 99, ...rest] = [10, 20, 30, 40, 50];
  const [a = "fallback", b = "none"] = ["only"];
  let [x = 1, y = 2] = [7];
  x += y;
  const pairs = [[1, 2], [3, 4]];
  let pairSum = 0;
  for (const [p = 0, q = 0] of pairs) pairSum += p * 10 + q;
  const scores = { math: 9, art: 7, sci: 8 };
  const keys = Object.keys(scores).join(",");
  const vals = Object.values(scores).reduce((s, n) => s + n, 0);
  const opt: { a: number; b?: number } = { a: 4 };
  const optKeys = Object.keys(opt).join(",");
  const numbered = Object.keys({ b: 1, "10": 2, "9": 3, "01": 4 }).join() + Object.values({ z: 1, "3": 2 }).join();
  return `${numbered}|${first ?? 0}:${third}:${rest.join("-")}|${a}:${b}|${x}|${pairSum}|${keys}=${vals}|${optKeys}`;
}

export function odd(): string[] {
  const tree = [5, 2, 8, 1, 9, 3].reduce((t: Tree | null, n) => insert(t, n), null);
  let log = "";
  const note = (s: string) => {
    log += s;
  };
  ["a", "b"].forEach(note);
  [3, 4].forEach((n) => {
    if (n === 3) return;
    note(String(n));
  });
  return [
    inOrder(tree).join() + " " + height(tree) + " " + (tree?.left?.right?.value ?? "none") + " " + (tree?.right?.left?.value ?? "none"),
    ([{ kind: "circle" as const, size: 2 }, { kind: "square", size: 3, label: "s" }] as Shape[]).map((s) => area(s) + (s.label ?? "")).join(),
    nested(3),
    count(["b", "A", "a", "c", "B", "a"]),
    handle({ name: "x" }, 1) + " " + handle({ name: "y", run: (n) => `r${n}`, items: ["p", "q"] }, 2),
    ([{ a: null, b: null }, { a: "a", b: null }, { a: null, b: "b" }, { a: "a", b: "a" }] as Pair[]).map(same).join("|"),
    counter() + swap(),
    maybes([1, undefined, 3]) + "|" + maybes([undefined, undefined]) + "|" + maybes([]),
    chain(1) + " " + chain(9),
    truths("", 0, null, undefined) + " " + truths("a", 0 / 0, "", 0) + " " + truths("a", -1, "bc", 2),
    [ifs(5, "x"), ifs(1, "xx"), ifs(null, "q"), ifs(null, undefined), ifs(2, undefined), ifs(-2, undefined)].join("|"),
    `${LIMITS.low ?? "open"} ${LIMITS.high ?? "open"} ${ORDER.a}${ORDER.b} ${log}`,
    destructuring(),
  ];
}
