import { useEffect, useState } from "recur";

function Child({ id, say }: { id: number; say: (s: string) => void }) {
  useEffect(() => {
    say(`+${id}`);
    return () => say(`-${id}`);
  }, [id]);
  return <p>child {id}</p>;
}

function Clock() {
  const [n, setN] = useState(0);
  const [on, setOn] = useState(true);
  useEffect(() => {
    if (!on) return;
    const t = setInterval(() => setN((n) => n + 1), 100);
    return () => clearInterval(t);
  }, [on]);
  return <button onClick={() => setOn(!on)}>ticks {n}</button>;
}

function Late() {
  const [text, setText] = useState("early");
  useEffect(() => {
    const t = setTimeout(() => setText("late"), 1000);
    return () => clearTimeout(t);
  }, []);
  return <p>{text}</p>;
}

export default function App() {
  const [id, setId] = useState(1);
  const [show, setShow] = useState(true);
  const [log, setLog] = useState("");
  const [count, setCount] = useState(0);
  const [big, setBig] = useState({ a: 1, b: "x" });
  const [runs, setRuns] = useState(0);
  const say = (s: string) => setLog((l) => l + s + " ");

  useEffect(() => {
    say("app");
  }, []);
  useEffect(() => {
    setRuns((r) => r + 1);
  }, [big]);
  useEffect(() => setCount((c) => (c < 3 ? c + 1 : c)), [count]);

  return (
    <div>
      {show && <Child id={id} say={say} />}
      <p>log: {log}</p>
      <p>count {count}</p>
      <p>runs {runs}</p>
      <button onClick={() => setId(id + 1)}>next</button>
      <button onClick={() => setShow(!show)}>toggle</button>
      <button onClick={() => setBig({ ...big, a: 1 })}>same</button>
      <button onClick={() => setBig({ ...big, a: big.a + 1 })}>other</button>
      {show && <Clock />}
      <Late />
    </div>
  );
}
