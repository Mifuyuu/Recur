type Item = { id: number; name: string; tags: string[]; on: boolean };
type Tree = { name: string; kids: Tree[] };

const ITEMS: Item[] = [
  { id: 1, name: "หนึ่ง", tags: ["a", "b"], on: true },
  { id: 2, name: "two", tags: [], on: false },
  { id: 3, name: "สาม", tags: ["c"], on: true },
];
const TREE: Tree = { name: "root", kids: [{ name: "x", kids: [] }, { name: "y", kids: [{ name: "z", kids: [] }] }] };
const RATE = 0.07;
const twice = (n: number) => n * 2;

function fact(n: number): number {
  return n <= 1 ? 1 : n * fact(n - 1);
}
function names(t: Tree): string {
  return [t.name, ...t.kids.map((k) => names(k))].join("/");
}
function grade(n: number) {
  if (n >= 80) {
    return "A";
  } else if (n >= 50) return "B";
  return "C";
}
function add(a: number, b: number = 10) {
  return a + b;
}
function apply(f: (n: number) => number, n: number) {
  return f(f(n));
}
function pair({ id, name }: Item) {
  const label = `${id}:${name}`;
  return label;
}

export function lines(): string[] {
  const n = 7;
  const s = "Hello โลก";
  const nums = [3, 1, 2];
  const on = ITEMS.filter((i) => i.on);
  const inner = (k: number) => {
    const m = k + n;
    return m * 2;
  };
  return [
    String(1 / 3),
    String(0.1 + 0.2),
    String(1e21) + " " + 1e-7 + " " + 123456789012,
    String(-7 % 3) + " " + (7 % -3) + " " + 5.5 % 2,
    String(2 ** 10) + " " + 2 ** 0.5,
    `${1 / 0} ${-1 / 0} ${0 / 0}`,
    `${Math.round(2.5)} ${Math.round(-2.5)} ${Math.round(0.49999999999999994)} ${Math.floor(-1.5)} ${Math.ceil(1.2)} ${Math.trunc(-1.7)}`,
    `${Math.min(3, 1, 2)} ${Math.max(3, 9, 2)} ${Math.abs(-4)} ${Math.sqrt(2)} ${Math.pow(3, 3)} ${Math.PI}`,
    (1234.5678).toFixed(2) + " " + (0.000001).toFixed(7) + " " + (2.5).toFixed(0) + " " + (1.45).toFixed(1) + " " + (-1.5).toFixed(0) + " " + (8.345).toFixed(2),
    (100 * RATE).toFixed(1),
    s.length + " " + "😀".length + " " + s.toUpperCase() + " " + s.toLowerCase(),
    String(s.includes("โลก")) + " " + s.startsWith("He") + " " + s.endsWith("x") + " " + "  a b ".trim() + "|",
    "a" + 1 + 2 + " " + (1 + 2) + "b" + true,
    String(1 < 2 && 2 < 3) + " " + (1 > 2 || !(3 >= 3)) + " " + (n !== 7) + " " + ("a" === "a"),
    grade(80) + grade(79) + grade(12),
    String(fact(10)) + " " + fact(20) + " " + fact(25),
    names(TREE),
    `${add(1)} ${add(1, 2)} ${apply(twice, 3)} ${apply((x) => x + 1, 3)} ${inner(1)}`,
    ITEMS.map(pair).join(", "),
    ITEMS.map((i) => i.tags.length).join("+") + "=" + ITEMS.reduce((sum, i) => sum + i.tags.length, 0),
    on.map((i) => i.name).join(" ") + " " + on.length,
    String(ITEMS.some((i) => i.id === 2)) + ITEMS.every((i) => i.on) + ITEMS.findIndex((i) => i.name === "สาม") + ITEMS.findIndex((i) => i.id > 9),
    [...nums, 4].join(",") === "x" ? "never" : [0, ...nums, ...nums.map(twice)].join("-"),
    `${nums.includes(2)} ${nums.includes(5)} ${nums.indexOf(2)} ${nums.indexOf(9)} ${["ก", "ข"].includes("ข")}`,
    nums.slice(1).join(",") + "|" + nums.slice(-2).join(",") + "|" + nums.slice(0, 1).join(",") + "|" + nums.slice(2, 1).join(",") + "|" + nums.concat([8, 9]).join(","),
    Array.from({ length: 5 }, (_, i) => i * i).join(","),
    ITEMS.map((i) => ({ ...i, name: i.name + "!" }))
      .map((i) => i.name + i.id)
      .join(" "),
    nums.map((x, i) => `${i}${x}`).join(" ") + " " + (nums.length > 2 ? "many" : "few"),
    ((n: number) => n * n)(5) + "",
    "tab\there \"quoted\" \\ back`tick` ${not}",
    `line ${"nested " + `${n + 1}`} end`,
  ];
}
