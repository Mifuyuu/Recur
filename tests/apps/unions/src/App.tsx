import { parseJson, useReducer, useState } from "recur";
import "./app.css";

// 1. String-tagged union for useReducer + exhaustive switch (no default)
type Action =
  | { type: "add"; amount: number }
  | { type: "label"; text: string }
  | { type: "reset" };

type Counter = { total: number; note: string };

function reduce(state: Counter, action: Action): Counter {
  switch (action.type) {
    case "add":
      return { ...state, total: state.total + action.amount };
    case "label":
      return { ...state, note: action.text };
    case "reset":
      return { total: 0, note: "clean" };
  }
}

// 2. Boolean-tagged union (if (r.ok), ternary, early return, JSX &&)
type Result =
  | { ok: true; data: string; hint?: string }
  | { ok: false; error: string };

function formatResult(r: Result): string {
  if (!r.ok) return "ERR:" + r.error;
  return r.hint ? "OK:" + r.data + "(" + r.hint + ")" : "OK:" + r.data;
}

// 3. Named interfaces + shared field + 3-way sequential early returns + OR narrowing
interface Idle {
  id: number;
  status: "idle";
}
interface Loading {
  id: number;
  status: "loading";
  progress: number;
}
interface Ready {
  id: number;
  status: "ready";
  items: string[];
}
type LoadState = Idle | Loading | Ready;

function describeState(s: LoadState): string {
  // Shared non-optional field `id` accessible without narrowing
  const prefix = "#" + String(s.id) + ":";
  if (s.status === "idle") return prefix + "idle";
  if (s.status === "loading") return prefix + "loading(" + String(s.progress) + ")";
  // Both idle and loading ruled out -> Ready narrowed automatically!
  return prefix + "ready[" + s.items.join(",") + "]";
}

function groupedTag(s: LoadState): string {
  switch (s.status) {
    case "idle":
    case "loading":
      return "busy-or-idle:" + String(s.id);
    case "ready":
      return "done:" + String(s.items.length);
  }
}

// 4. Numeric-tagged union (including negative tag)
type Reply =
  | { code: 0; body: string }
  | { code: 1; reason: string }
  | { code: -1; retryAfter: number };

function describeReply(r: Reply): string {
  if (r.code === 0) return "ok:" + r.body;
  if (r.code === -1) return "retry:" + String(r.retryAfter);
  return "fail:" + r.reason;
}

// 5. Recursive discriminated union
type Expr =
  | { kind: "num"; value: number }
  | { kind: "add"; left: Expr; right: Expr }
  | { kind: "neg"; inner: Expr };

function evalExpr(e: Expr): number {
  switch (e.kind) {
    case "num":
      return e.value;
    case "add":
      return evalExpr(e.left) + evalExpr(e.right);
    case "neg":
      return -evalExpr(e.inner);
  }
}

async function echoTag(s: string): Promise<string> {
  return s;
}

// 6. Async function with exhaustive switch on union
async function resolveAction(a: Action): Promise<string> {
  const tag = await echoTag(a.type);
  switch (a.type) {
    case "add":
      return tag + ":" + String(a.amount);
    case "label":
      return tag + ":" + a.text;
    case "reset":
      return tag + ":0";
  }
}

// 7. `null` is a value of its own, and the fields of another variant are not there
interface Circle { kind: "circle"; r: number; name: string | null }
interface Square { kind: "square"; w: number }
type Shape = Circle | Square;

const SQUARE = "square";
const makeShape = (n: number): Shape => (n > 0 ? { kind: "circle", r: n, name: null } : { kind: SQUARE, w: -n });
const nameOf = (s: Shape): string => (s.kind === "square" ? "none" : s.name === null ? "null" : s.name);
const area = (c: Circle): number => c.r * c.r;
const grown = (c: Circle): Shape => ({ ...c, r: c.r + 1 });
const CircleView = ({ shape }: { shape: Circle }) => <span>circle {shape.r}</span>;

// 8. A switch that covers every variant of a local
function sizeOf(n: number): string {
  const s = makeShape(n);
  switch (s.kind) {
    case "circle":
      return "r" + String(s.r);
    case SQUARE:
      return "w" + String(s.w);
  }
}

// 9. Text from outside must fit one of the variants
const read = (text: string): string => {
  const s = parseJson<Shape>(text);
  return s === null ? "no" : JSON.stringify(s);
};

// 10. The tag by a condition, and another tag for what was there
type Level = { id: number; at: "low" } | { id: number; at: "high" } | { id: number; at: "exact"; value: number };
const level = (high: boolean): Level => ({ id: 1, at: high ? "high" : "low" });
const exact = (l: Level): Level => ({ ...l, at: "exact", value: 3 });

// 11. A function in between puts another variant there
function swapped(): string {
  let s = makeShape(2);
  const swap = (): void => {
    s = makeShape(-4);
  };
  if (s.kind === "circle") {
    const r = s.r;
    swap();
    return String(r) + (s.kind === "circle" ? "circle" : "square");
  }
  return "-";
}

// 12. A tag that is not true
type Step = { n: 0; wait: string } | { n: 1; go: string };
const stepOf = (s: Step): string => (s.n ? s.go : s.wait);

// 13. Props that are a union, with a function that only one variant has
type RowProps = { kind: "text"; text: string } | { kind: "pick"; name: string; onPick: (name: string) => void };
function Row(p: RowProps) {
  if (p.kind === "text") return <p>row={p.text}</p>;
  return <button onClick={() => p.onPick(p.name)}>{p.name}</button>;
}

// 14. A wait in between puts another variant there
async function putAgain(): Promise<string> {
  let s = makeShape(2);
  if (s.kind !== "circle") return "-";
  if ((await echoTag("x")) === "x") {
    s = makeShape(Number(await echoTag("-4")));
  }
  let out = "";
  switch (s.kind) {
    case "circle":
      out = "circle" + String(s.r);
      break;
  }
  return out + s.kind;
}

export default function App() {
  const [counter, dispatch] = useReducer(reduce, { total: 10, note: "init" });
  const [res, setRes] = useState<Result>({ ok: true, data: "hello", hint: "v1" });
  const [load, setLoad] = useState<LoadState>({ id: 1, status: "idle" });
  const [maybe, setMaybe] = useState<LoadState | null>(null);
  const [asyncOut, setAsyncOut] = useState("pending");

  const tree: Expr = {
    kind: "add",
    left: { kind: "num", value: 20 },
    right: { kind: "neg", inner: { kind: "num", value: 7 } },
  };

  const r0: Reply = { code: 0, body: "yes" };
  const r1: Reply = { code: 1, reason: "no" };
  const r2: Reply = { code: -1, retryAfter: 5 };

  // Union | null narrowing via `maybe && maybe.status === "ready"` and `maybe?.status === "ready"`
  const maybeText = maybe?.status === "ready" ? "maybe-ready:" + maybe.items.join("+") : "maybe-other";
  const maybeAnd = maybe && maybe.status === "loading" ? "maybe-load:" + String(maybe.progress) : "maybe-not-load";

  const ternaryRes = res.ok ? "T:" + res.data : "F:" + res.error;

  const [shape, setShape] = useState<Shape>({ kind: "circle", r: 3, name: null });

  const runAsync = async () => {
    const a = await resolveAction({ type: "add", amount: 9 });
    const b = await resolveAction({ type: "reset" });
    const c = await putAgain();
    setAsyncOut(a + "|" + b + "|" + c);
  };

  return (
    <div>
      <p>counter={counter.total}:{counter.note}</p>
      <p>res={formatResult(res)}|{ternaryRes}</p>
      {res.ok && <p>jsx-ok={res.data}</p>}
      <p>load={describeState(load)}|{groupedTag(load)}</p>
      <p>replies={describeReply(r0)}|{describeReply(r1)}|{describeReply(r2)}</p>
      <p>expr={evalExpr(tree)}</p>
      <p>nullish={maybeText}|{maybeAnd}</p>
      <p>async={asyncOut}</p>
      <p>null={nameOf(makeShape(1))}|{nameOf(makeShape(0))}|{nameOf({ kind: "circle", r: 1, name: "n" })}|{JSON.stringify(makeShape(1))}</p>
      <p>local={sizeOf(2)}|{sizeOf(-5)}</p>
      <p>grown={shape.kind === "circle" ? JSON.stringify(grown(shape)) : ""}</p>
      <Row kind="text" text={asyncOut} />
      <Row kind="pick" name="Pick" onPick={setAsyncOut} />
      <p>given={shape.kind === "circle" ? area(shape) : 0}|{shape.kind === "circle" && <CircleView shape={shape} />}</p>
      <p>fits={read('{"kind":"square","w":2}')}|{read('{"kind":"circle","r":2,"name":null}')}</p>
      <p>unfit={read('{"kind":"circle","name":null}')}|{read('{"kind":"zzz","w":1}')}|{read('{"w":1}')}|{read('{"kind":"square","w":null}')}</p>
      <p>tags={JSON.stringify([level(true), level(false), exact(level(true))])}</p>
      <p>swapped={swapped()}</p>
      <p>steps={stepOf({ n: 0, wait: "wait" })}|{stepOf({ n: 1, go: "go" })}</p>
      <button onClick={() => setShape({ kind: "square", w: 1 })}>Square</button>
      <button onClick={() => dispatch({ type: "add", amount: 5 })}>Add5</button>
      <button onClick={() => dispatch({ type: "label", text: "hi" })}>Label</button>
      <button onClick={() => dispatch({ type: "reset" })}>Reset</button>
      <button onClick={() => setRes({ ok: false, error: "bad" })}>FailRes</button>
      <button onClick={() => setLoad({ ...load, status: "loading", progress: 50 })}>ToLoad</button>
      <button onClick={() => setLoad({ id: 2, status: "ready", items: ["a", "b"] })}>ToReady</button>
      <button onClick={() => setMaybe({ id: 3, status: "ready", items: ["x", "y"] })}>SetMaybeReady</button>
      <button onClick={() => setMaybe({ id: 4, status: "loading", progress: 80 })}>SetMaybeLoad</button>
      <button onClick={runAsync}>RunAsync</button>
    </div>
  );
}
