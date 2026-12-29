// Values that can be missing, variables that change, loops and `switch`. Node says what must come out.
type Node = { name: string; next?: Node; note: string | null };
type Person = { id: number; nick?: string; age: number | null; boss?: Person };

const CHAIN: Node = { name: "a", note: null, next: { name: "b", note: "second", next: { name: "c", note: "" } } };
const PEOPLE: Person[] = [
  { id: 1, nick: "นก", age: 30 },
  { id: 2, age: null },
  { id: 3, nick: "", age: 0, boss: { id: 1, nick: "นก", age: 30 } },
];

function find(id: number): Person | null {
  for (const p of PEOPLE) {
    if (p.id === id) return p;
  }
  return null;
}
function describe(p: Person | null, unit?: string): string {
  if (!p) return "nobody";
  if (p.age === null) return `${p.id} ageless`;
  return `${p.id} ${p.age + 1}${unit ?? "y"} ${p.nick || "no nick"} ${p.boss?.nick ?? "no boss"} ${p.boss?.boss?.id ?? -1}`;
}
function depth(n: Node | undefined): number {
  return n === undefined ? 0 : 1 + depth(n.next);
}
function walk(start: Node): string {
  let at: Node | undefined = start;
  let out = "";
  while (at) {
    out += at.name + (at.note ?? "-") + (at.next !== undefined ? ">" : ".");
    at = at.next;
  }
  return out;
}
function day(n: number): string {
  switch (n) {
    case 0:
    case 6:
      return "weekend";
    case 5: {
      const near = "almost";
      return near;
    }
    default:
      return "work";
  }
}
function word(s: string): number {
  let r = 1;
  switch (s) {
    default:
      r = 9;
      break;
    case "a":
      r = 2;
      break;
    case "b":
      if (r === 1) break;
      r = 100;
      break;
    case "none":
  }
  return r;
}
function primes(max: number): number[] {
  let found: number[] = [];
  for (let n = 2; n <= max; n++) {
    let ok = true;
    for (let d = 2; d * d <= n; d++) {
      if (n % d === 0) {
        ok = false;
        break;
      }
    }
    if (!ok) continue;
    found = [...found, n];
  }
  return found;
}
function closures(): string {
  let fs: (() => number)[] = [];
  for (let i = 0; i < 3; i++) {
    fs = [...fs, () => i * 10];
    if (i === 1) i += 0;
  }
  let shared = 0;
  const add = (n: number) => {
    shared += n;
  };
  [1, 2, 3].forEach((n) => add(n));
  let last = 0;
  [4, 5].forEach((n, i) => {
    last = n * 10 + i;
  });
  return fs.map((f) => f()).join() + " " + shared + " " + last;
}
function loops(): string {
  let out = "";
  let n = 0;
  do {
    n++;
    if (n === 2) continue;
    out += n;
  } while (n < 4);
  while (true) {
    n -= 1;
    if (n < 0) break;
    out += "," + n;
  }
  for (;;) {
    n += 3;
    if (n > 7) break;
  }
  out += "|" + n;
  for (const c of "aก😀") out += "<" + c + ">";
  for (const [i, x] of ["p", "q"].entries()) out += i + x;
  for (let i = 0, j = 10; i < j; i += 3, j -= 2) out += ` ${i}:${j}`;
  let k = 10;
  k *= 3;
  k /= 4;
  k %= 4;
  k -= 0.5;
  for (const x of [1, 2, 3, 4]) {
    switch (x) {
      case 2:
        continue;
      case 4:
        break;
      default:
        out += "s" + x;
    }
    out += "e" + x;
  }
  return out + " " + k;
}
function endless(limit: number): number {
  let n = 1;
  while (true) {
    if (n > limit) return n;
    n *= 2;
  }
}
function late(n: number): string {
  let label: string;
  if (n > 1) {
    label = "big";
  } else {
    label = "small";
  }
  let maybe: string | undefined;
  if (n > 5) maybe = "huge";
  return label + (maybe ?? "?");
}
function narrow(a: string | null, b: number | undefined): string {
  let x = a;
  if (x === null) x = "was null";
  const l = x.length;
  const both = a !== null && b !== undefined ? a + b : "missing";
  const some = a === null || a.length > 2;
  if (a == null || b == null) return `${both} ${some} ${l}`;
  return `${a.length + b} ${both} ${some} ${l}`;
}
function first({ nick = "anon", age }: Person): string {
  return nick + (age ?? "none");
}
function call(f: ((n: number) => number) | null, n?: number): string {
  return `${f?.(n ?? 1) ?? "no f"}`;
}
const maybeYes = (b: boolean | undefined) => (b ? "yes" : "no") + (b === false) + (b === undefined);

export function more(): string[] {
  const list = [5, 3, 11, 3];
  const words = ["pear", "Apple", "fig", "กล้วย", "apple"];
  const none: number[] = [];
  const text = "one two  two";
  const holes: (string | null)[] = ["a", null, "b"];
  const p = find(3);
  return [
    describe(find(1)) + "|" + describe(find(2), "z") + "|" + describe(p, "z") + "|" + describe(find(9)),
    `${depth(CHAIN)} ${depth(undefined)} ${walk(CHAIN)}`,
    (CHAIN.next?.next?.name ?? "?") + " " + CHAIN.next!.note!.length + " " + (CHAIN.next?.next?.next?.name ?? "end"),
    [0, 3, 5, 6].map(day).join() + " " + ["a", "b", "c", "none"].map(word).join(),
    primes(40).join(" "),
    closures(),
    loops(),
    `${endless(100)} ${late(0)} ${late(3)} ${late(9)}`,
    narrow(null, 1) + "|" + narrow("ab", undefined) + "|" + narrow("abc", 4),
    PEOPLE.map(first).join(),
    call(null) + " " + call((n) => n * 2) + " " + call((n) => n * 2, 5),
    maybeYes(true) + maybeYes(false) + maybeYes(undefined),
    `${list[0]!} ${list[9] ?? "none"} ${list[-1] ?? "none"} ${list[0.5] ?? "none"} ${list.at(-1)!} ${list.at(-9) ?? "none"} ${list.at(1.7)!} ${none[0] === undefined}`,
    `${list.find((n) => n > 4)!} ${list.find((n) => n > 40) ?? "none"} ${PEOPLE.find((x) => x.age === null)!.id} ${PEOPLE.find((x) => x.nick === "")!.id}`,
    `${holes[1] == null} ${holes[0] === "a"} ${holes.map((h) => h ?? "_").join("")} ${holes.filter((h) => h !== null).length} ${holes.find((h) => h === null) == null}`,
    list.toSorted((a, b) => a - b).join() + " " + [...list].sort((a, b) => b - a).join() + " " + list.join(),
    words.toSorted().join() + " " + [...words].reverse().join() + " " + words.toReversed().length,
    PEOPLE.toSorted((a, b) => (a.age ?? -1) - (b.age ?? -1)).map((x) => x.id).join(""),
    list.flatMap((n) => (n > 3 ? [n, n] : [])).join(),
    text.split(" ").join("/") + " " + "ab😀".split("b").length + " " + text.split("x").length + " " + "a,b,".split(",").length + " " + "".split(",").length,
    text.replace("two", "2") + "|" + text.replaceAll("two", "[$&$$]") + "|" + "abc".replace("b", "$`$'") + "|" + "ab".replaceAll("", "-") + "|" + "a".replace("a", "$x$"),
    text.slice(4) + "|" + text.slice(-3) + "|" + text.slice(0, -4) + "|" + text.substring(7, 4) + "|" + text.substring(-5, 3) + "|" + "กขค".slice(1, 2) + "|" + text.slice(5, 2),
    `${text.indexOf("two")} ${text.lastIndexOf("two")} ${text.indexOf("x")} ${"😀a".indexOf("a")} ${"aaa".lastIndexOf("")} ${text.charAt(1)}${text.charAt(99)}${text.charAt(-1)}`,
    "5".padStart(3, "0") + "5".padEnd(3) + "|" + "abc".padStart(2) + "x".padStart(6, "ab") + "7".padEnd(4, "") + " " + "ab".repeat(3) + "x".repeat(0) + "|" + " a ".trimStart() + "|" + " a ".trimEnd() + "|",
    `${"a" < "b"} ${"B" < "a"} ${"a" >= "a"} ${"ab" > "abc"} ${"ก" > "z"} ${"\uffff" > "😀"} ${"10" < "9"}`,
    `${parseInt("42px")} ${parseInt("  -7.9")} ${parseInt("0x1F")} ${parseInt("ff", 16)} ${parseInt("12", 2)} ${parseInt("z")} ${parseInt("")} ${parseInt("9007199254740993")} ${parseInt("1", 1)} ${parseInt("-0b1")}`,
    `${parseFloat("3.14abc")} ${parseFloat(".5")} ${parseFloat("-.5e1x")} ${parseFloat("1e")} ${parseFloat("1.")} ${parseFloat(".")} ${parseFloat("-Infinityx")} ${parseFloat("+2")} ${parseFloat("e5")} ${parseFloat("กข")}`,
    `${Number.isInteger(5)} ${Number.isInteger(5.5)} ${Number.isInteger(0 / 0)} ${Number.isNaN(0 / 0)} ${Number.isFinite(1 / 0)}`,
    `${Math.sign(-3)} ${Math.sign(0)} ${Math.hypot(3, 4)} ${Math.log2(8)} ${Math.log10(1000)} ${Math.atan2(0, -1).toFixed(4)} ${Math.sin(0)} ${Math.cos(0)} ${Math.exp(0)} ${Math.log(1)}`,
    `${Math.random() < 1} ${Math.random() >= 0}`,
    (text.slice(99) || "empty") + (none.length || 7) + (text.slice(0, 1) || "y") + (find(2)?.nick || "nick"),
    `${find(9) === null} ${find(1) !== null} ${find(9)?.nick === undefined} ${find(1)?.age === 30}`,
  ];
}
