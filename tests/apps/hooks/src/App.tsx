import { useCallback, useEffect, useMemo, useReducer, useRef, useState } from "recur";

type CounterAction = { kind: "inc" | "reset"; by?: number };

function counterReducer(state: number, action: CounterAction): number {
  if (action.kind === "inc") return state + (action.by ?? 1);
  return 0;
}

type Box = { total: number; label: string };

function initBox(seed: number): Box {
  return { total: seed * 10, label: `seed-${seed}` };
}

function boxReducer(state: Box, delta: number): Box {
  return { total: state.total + delta, label: state.label };
}

function Child({ onRun, onStep }: { onRun: () => number; onStep: (a: CounterAction) => void }) {
  const [seen, setSeen] = useState(0);
  useEffect(() => {
    setSeen((n) => n + 1);
  }, [onRun]);
  return (
    <div>
      <p>cb effects {seen}</p>
      <p>cb result {onRun()}</p>
      <button onClick={() => onStep({ kind: "inc", by: 5 })}>child +5</button>
    </div>
  );
}

export default function App() {
  const [a, setA] = useState(2);
  const [other, setOther] = useState(0);
  const [memoRuns, setMemoRuns] = useState(0);
  const [dispatchRuns, setDispatchRuns] = useState(0);

  const memoList = useMemo(() => [a * 2], [a]);
  const { doubled, tag } = useMemo(() => ({ doubled: a * 2, tag: `v${a}` }), [a]);
  const empty = useMemo<string[]>(() => [], []);

  useEffect(() => {
    setMemoRuns((r) => r + 1);
  }, [memoList]);

  const readA = useCallback(() => a * 10, [a]);

  const [count, dispatch] = useReducer(counterReducer, 1);

  const [box, dispatchBox] = useReducer(boxReducer, 3, (seed) => initBox(seed));

  // Inline reducer referencing outer state `a` to verify dispatch always uses the latest reducer.
  const [scaled, dispatchScaled] = useReducer((s, n: number) => s + n * a, 0);
  const staleDispatchRef = useRef<(n: number) => void>(dispatchScaled);

  useEffect(() => {
    setDispatchRuns((r) => r + 1);
  }, [dispatch]);

  return (
    <div>
      <p>memo {doubled} {tag} runs {memoRuns} empty {empty.length}</p>
      <p>other {other}</p>
      <p>count {count}</p>
      <p>box {box.total} {box.label}</p>
      <p>scaled {scaled}</p>
      <p>dispatch effects {dispatchRuns}</p>
      <Child onRun={readA} onStep={dispatch} />
      <button onClick={() => setOther(other + 1)}>bump other</button>
      <button onClick={() => setA(a + 1)}>bump a</button>
      <button
        onClick={() => {
          dispatch({ kind: "inc", by: 1 });
          dispatch({ kind: "inc", by: 2 });
        }}
      >
        add 3
      </button>
      <button onClick={() => dispatch({ kind: "reset" })}>reset count</button>
      <button onClick={() => dispatchBox(7)}>box +7</button>
      <button onClick={() => staleDispatchRef.current(1)}>scale via ref</button>
    </div>
  );
}
