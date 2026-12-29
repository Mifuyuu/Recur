import { noTask, startTask, useState, type FormEvent, type Task } from "recur";
import { countPrimes } from "./commands";
import "./app.css";

export default function App() {
  const [upTo, setUpTo] = useState("20000000");
  const [task, setTask] = useState<Task>(noTask);
  const [state, setState] = useState<"idle" | "working" | "stopping">("idle");
  const [percent, setPercent] = useState(0);
  const [result, setResult] = useState("ยังไม่ได้นับ");
  const [taps, setTaps] = useState(0);

  function start(e: FormEvent) {
    e.preventDefault();
    if (state !== "idle") return;
    setState("working");
    setPercent(0);
    setResult("กำลังนับ");
    const started = startTask(countPrimes, { upTo: Number(upTo) }, {
      onEvent: (p) => {
        setPercent(p.percent);
        setResult(`เจอแล้ว ${p.found} ตัว`);
      },
      onDone: (r) => {
        setState("idle");
        setPercent(100);
        setResult(`มี ${r.found} ตัว ใช้เวลา ${r.seconds.toFixed(1)} วินาที`);
      },
      onError: (e) => {
        setState("idle");
        setPercent(0);
        setResult(e.code === "cancelled" ? "ยกเลิกแล้ว" : e.message);
      },
    });
    setTask(started);
  }

  function stop() {
    setState("stopping");
    task.cancel();
  }

  return (
    <div className="app">
      <h1 className="title">นับจำนวนเฉพาะ</h1>

      <form className="ask" onSubmit={start}>
        <label className="label">
          นับถึง <input className="field" value={upTo} onChange={(e) => setUpTo(e.target.value)} />
        </label>
        <button className="main" disabled={state !== "idle"}>
          เริ่มนับ
        </button>
        <button className="plain" type="button" disabled={state !== "working"} onClick={stop}>
          ยกเลิก
        </button>
      </form>

      <Bar percent={percent} />
      <p className="result" aria-live="polite">
        {result}
      </p>

      <div className="try">
        <p className="hint">ลองกดปุ่มนี้ระหว่างที่นับอยู่ หน้าจอต้องไม่ค้าง</p>
        <button className="tap" onClick={() => setTaps(taps + 1)}>
          กดแล้ว {taps} ครั้ง
        </button>
      </div>
    </div>
  );
}

function Bar({ percent }: { percent: number }) {
  // แถบ 40 ช่อง เพราะ style ที่เปลี่ยนตามค่ายังไม่มี
  const cells = Array.from({ length: 40 }, (_, i) => ({ id: i, on: percent >= (i + 1) * 2.5 }));
  return (
    <div className="bar" aria-label={`ทำไปแล้ว ${Math.floor(percent)}%`}>
      {cells.map((c) => (
        <div key={c.id} className={c.on ? "cell on" : "cell"}></div>
      ))}
    </div>
  );
}
