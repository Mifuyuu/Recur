import { useState } from "recur";
import "./app.css";

const kinds = ["plain", "slide", "fade", "run", "corner", "none"];

/** The worst an animation can do: everything in the window moves. For tests/cpu.sh. */
export default function App() {
  const [kind, setKind] = useState("none");
  return (
    <main className={"page " + kind}>
      <div className="row">{kinds.map((k) => <button key={k} onClick={() => setKind(k)}>{k}</button>)}</div>
      <div className="cards">
        {Array.from({ length: 60 }, (_, i) => (
          <div key={i} className="card">
            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2"><circle cx="12" cy="12" r="9" /><path d="M12 7v5l3 3" /></svg>
            <p>การ์ดที่ {i + 1} มีข้อความหนึ่งบรรทัด</p>
          </div>
        ))}
      </div>
      <svg className="spot" width="64" height="64" viewBox="0 0 24 24"><path d="M12 3a9 9 0 1 0 9 9" fill="none" stroke="#dc2626" strokeWidth="3" /></svg>
    </main>
  );
}
