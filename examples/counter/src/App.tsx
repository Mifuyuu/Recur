import { useState } from "recur";
import RoundButton from "./RoundButton";
import "./app.css";

const STEPS = [1, 5, 10];

function message(count: number) {
  if (count === 0) return "กดปุ่มเพื่อเริ่มนับ";
  if (count < 0) return "ติดลบแล้วนะ";
  return count % 2 === 0 ? "เป็นเลขคู่" : "เป็นเลขคี่";
}

export default function App() {
  const [count, setCount] = useState(0);
  const [step, setStep] = useState(1);

  return (
    <div className="app">
      <div className="card">
        <h1 className="title">ตัวนับเลข</h1>
        <div className={count < 0 ? "number negative" : "number"}>{count}</div>
        <p className="note">{message(count)}</p>

        <div className="row">
          <RoundButton label="−" onPress={() => setCount((c) => c - step)} />
          <button className="reset" disabled={count === 0} onClick={() => setCount(0)}>
            เริ่มใหม่
          </button>
          <RoundButton label="+" onPress={() => setCount((c) => c + step)} />
        </div>

        <div className="row steps">
          <span>ทีละ</span>
          {STEPS.map((n) => (
            <button key={n} className={n === step ? "step selected" : "step"} onClick={() => setStep(n)}>
              {n}
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}
