import { useState, type ChangeEvent, type KeyboardEvent, type FormEvent } from "recur";
import "./app.css";

export default function App() {
  const [name, setName] = useState("");
  const [upper, setUpper] = useState("");
  const [digits, setDigits] = useState("");
  const [note, setNote] = useState("one\ntwo");
  const [ok, setOk] = useState(false);
  const [sent, setSent] = useState<string[]>([]);
  const [log, setLog] = useState("");
  const [extra, setExtra] = useState(false);

  function typeName(e: ChangeEvent<HTMLInputElement>) {
    setName(e.target.value);
  }
  function keys(e: KeyboardEvent<HTMLInputElement>) {
    if (e.key === "Escape") setName("");
    if (e.key === "Enter" && e.shiftKey) {
      e.preventDefault();
      setLog("shift enter");
    }
    if (e.key === "q") e.preventDefault();
  }
  const send = (e: FormEvent) => {
    e.preventDefault();
    if (name.trim() === "") return;
    setSent([...sent, name]);
    setName("");
  };

  return (
    <div className="page">
      <form onSubmit={send}>
        <input className="name" value={name} onChange={typeName} onKeyDown={keys} placeholder="name" autoFocus />
        <button type="button" onClick={() => setLog("plain")}>
          plain
        </button>
        <button disabled={name === "block"}>send</button>
      </form>
      <p>name={name}</p>
      <p>sent={sent.join("|")}</p>
      <input value={upper} onChange={(e) => setUpper(e.target.value.toUpperCase())} placeholder="upper" />
      <input
        value={digits}
        onChange={(e) => {
          const { value } = e.target;
          if (!isNaN(Number(value))) setDigits(value);
        }}
        placeholder="digits"
        maxLength={5}
      />
      <p>sum={Number(digits) + 1}</p>
      <input defaultValue="own" placeholder="free" onFocus={() => setLog((l) => l + "F")} onBlur={(e) => setLog((l) => l + "B:" + e.target.value)} />
      <input type="password" placeholder="secret" />
      <input disabled placeholder="off" />
      <textarea className="note" value={note} onChange={(e) => setNote(e.target.value)} rows={3} aria-label="note" />
      <p>lines={note.length}</p>
      <label className="check">
        <input type="checkbox" checked={ok} onChange={(e) => setOk(e.target.checked)} aria-label="agree" /> I agree
      </label>
      <p>{ok ? "yes" : "no"}</p>
      <input type="checkbox" defaultChecked aria-label="own check" />
      <p>log={log}</p>
      <button onClick={() => setExtra(!extra)}>more</button>
      {extra && (
        <div className="box">
          <input defaultValue="กี่" autoFocus aria-label="late" />
          <button onClick={() => setExtra(false)}>close</button>
        </div>
      )}
      <div className="stop" tabIndex={0} onClick={() => setLog("div")}>
        stop
      </div>
    </div>
  );
}
