import { useState } from "recur";
import "./app.css";

const all = ["a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8", "a9", "a10", "a11", "a12", "a13", "a14"];

export default function App() {
  const [stop, setStop] = useState(false);
  const [gone, setGone] = useState(false);
  const [n, setN] = useState(0);
  return (
    <main className={stop ? "page stop" : "page"}>
      {all.map((a) => <div key={a} className="lane"><div className={"box " + a} /></div>)}
      <div className="row">
        <svg className="turn" width="48" height="48" viewBox="0 0 48 48"><rect x="8" y="8" width="32" height="32" fill="#0ea5e9" /></svg>
        <svg className="turn back" width="48" height="48" viewBox="0 0 48 48"><path d="M24 4L44 44H4z" fill="#f97316" /></svg>
        <div className="grow" />
        <div className="after" />
        <div className={gone ? "gone" : "shown"} />
        <div key={n} className="again" />
      </div>
      <div className="row">
        <button onClick={() => setStop(!stop)}>Stop</button>
        <button onClick={() => setGone(!gone)}>Hide</button>
        <button onClick={() => setN(n + 1)}>Again</button>
      </div>
      <div className="frame">
        <div className="beat">
          <svg className="turn" width="40" height="40" viewBox="0 0 40 40"><path d="M20 2l18 18-18 18L2 20z" fill="#e11d48" /></svg>
        </div>
        <div className="long"><div className="bead" /></div>
      </div>
    </main>
  );
}
