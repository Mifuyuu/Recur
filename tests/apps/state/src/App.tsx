import { useState, type ReactNode } from "recur";
import "./app.css";

type Box = { id: number; label: string };

function Cell({ label, onDrop }: { label: string; onDrop: () => void }) {
  const [n, setN] = useState(0);
  return (
    <div className="cell">
      <button onClick={() => setN(n + 1)}>{`${label}=${n}`}</button>
      <button onClick={onDrop}>{`drop ${label}`}</button>
    </div>
  );
}

function Panel({ title, children, note = "no note" }: { title: string; children: ReactNode; note?: string }) {
  const [open, setOpen] = useState(true);
  return (
    <section>
      <h2 onClick={() => setOpen(!open)}>{title}</h2>
      {open ? children : <p>closed</p>}
      <p>{note}</p>
    </section>
  );
}

const Maybe = ({ show }: { show: boolean }) => {
  const [seen, setSeen] = useState(1);
  if (!show) return null;
  return <button onClick={() => setSeen((s) => s * 2)}>seen {seen}</button>;
};

function Countdown({ from }: { from: number }) {
  return (
    <>
      <p>t{from}</p>
      {from > 0 && <Countdown from={from - 1} />}
    </>
  );
}

export default function App() {
  const [boxes, setBoxes] = useState<Box[]>([
    { id: 1, label: "A" },
    { id: 2, label: "B" },
    { id: 3, label: "C" },
  ]);
  const [count, setCount] = useState(0);
  const [log, setLog] = useState("");
  const [show, setShow] = useState(true);

  const flipped = boxes.map((_, i) => boxes.slice(boxes.length - 1 - i, boxes.length - i)).reduce((all, one) => [...all, ...one], boxes.slice(0, 0));
  const badge = <span>badge {count}</span>;

  return (
    <div className="root">
      <p>count {count}</p>
      <button
        onClick={() => {
          setCount(count + 1);
          setCount(count + 1);
        }}
      >
        stale twice
      </button>
      <button
        onClick={() => {
          setCount((c) => c + 1);
          setCount((c) => c + 1);
        }}
      >
        fresh twice
      </button>

      <div className="cells">
        {boxes.map((b) => (
          <Cell key={b.id} label={b.label} onDrop={() => setBoxes(boxes.filter((x) => x.id !== b.id))} />
        ))}
      </div>
      <button onClick={() => setBoxes(flipped)}>flip</button>
      <button onClick={() => setBoxes([...boxes, { id: 9, label: "Z" }])}>grow</button>

      <div onClick={() => setLog((l) => l + "outer ")}>
        <div onClick={() => setLog((l) => l + "middle ")}>
          <button onClick={() => setLog((l) => l + "inner ")}>bubble</button>
        </div>
      </div>
      <div onClick={() => setLog((l) => l + "outer ")}>
        <button
          onClick={(e) => {
            e.stopPropagation();
            setLog("alone ");
          }}
        >
          stop
        </button>
      </div>
      <button disabled={count === 0} onClick={() => setLog("not zero")}>
        only when counted
      </button>
      <p>log: {log}</p>

      <Panel title="first">
        <p>inside {count}</p>
        {badge}
      </Panel>
      <Panel title="second" note="has a note">
        text only
      </Panel>

      <Maybe show={show} />
      <button onClick={() => setShow((s) => !s)}>toggle</button>
      <Countdown from={3} />
    </div>
  );
}
