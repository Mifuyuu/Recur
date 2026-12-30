import { useReducer, useState } from "recur";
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

  const runAsync = async () => {
    const a = await resolveAction({ type: "add", amount: 9 });
    const b = await resolveAction({ type: "reset" });
    setAsyncOut(a + "|" + b);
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
