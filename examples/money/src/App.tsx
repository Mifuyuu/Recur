import { fetchJson, loadData, noTask, saveData, useEffect, useState, type Task } from "recur";
import { ADDRESS, FILE, NAMES, dayOf, money, nameOf, perEuro, type Rate, type Saved } from "./rates";
import "./app.css";

export default function App() {
  const [rates, setRates] = useState<Rate[]>([]);
  const [amount, setAmount] = useState("100");
  const [from, setFrom] = useState("USD");
  const [task, setTask] = useState<Task>(noTask);
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState("");

  function refresh() {
    setBusy(true);
    setProblem("");
    setTask(
      fetchJson<Rate[]>(ADDRESS, {
        timeout: 15000,
        onDone: (list) => {
          setBusy(false);
          setRates(list);
          saveData<Saved>(FILE, { rates: list, at: Date.now() }, { onError: (e) => setProblem(`เก็บไว้ดูตอนไม่มีเน็ตไม่ได้: ${e.message}`) });
        },
        onError: (e) => {
          setBusy(false);
          if (e.code !== "cancelled") setProblem(e.message);
        },
      }),
    );
  }

  // เปิดด้วยอัตราที่เก็บไว้ครั้งก่อน แล้วค่อยถามอัตราใหม่ จึงใช้ได้ทันทีแม้ไม่มีเน็ต
  useEffect(() => {
    loadData<Saved>(FILE, {
      onDone: (saved) => {
        setRates(saved.rates);
        refresh();
      },
      onError: () => refresh(),
    });
  }, []);

  const value = Number(amount);
  const wrong = isNaN(value) || value < 0;
  const base = perEuro(rates, from);
  // แต่ละสกุลอัปเดตไม่พร้อมกันได้ จึงบอกวันของสกุลที่เลือก
  const day = dayOf(rates, from === "EUR" ? "THB" : from);
  const others = NAMES.filter((n) => rates.length > 0 && n.code !== from && perEuro(rates, n.code) > 0);

  return (
    <div className="page">
      <header>
        <h1>แลกเงิน</h1>
        {busy ? <button className="plain" onClick={() => task.cancel()}>ยกเลิก</button> : <button className="plain" onClick={refresh}>อัปเดต</button>}
      </header>

      <label className="from">
        <span>
          <b>{from}</b> {nameOf(from)}
        </span>
        <input className={wrong ? "amount wrong" : "amount"} value={amount} onChange={(e) => setAmount(e.target.value)} aria-label="จำนวนเงิน" maxLength={12} autoFocus />
      </label>

      <p className={problem === "" ? "status" : "status problem"} aria-live="polite">
        {problem !== "" ? problem : busy ? "กำลังดึงอัตราล่าสุด..." : wrong ? "ใส่จำนวนเงินเป็นตัวเลข" : "กดที่สกุลเงินเพื่อแลกจากสกุลนั้น"}
      </p>

      <div className="list">
        {others.map((n) => (
          <button key={n.code} className="row" onClick={() => setFrom(n.code)}>
            <span>
              <b>{n.code}</b> {n.name}
            </span>
            <span className="value">{wrong ? "-" : money((value / base) * perEuro(rates, n.code))}</span>
          </button>
        ))}
        {rates.length === 0 && !busy && <p className="empty">ยังไม่มีอัตราแลกเปลี่ยน ต่อเน็ตแล้วกดอัปเดต</p>}
      </div>

      <footer>{day === "" ? "ข้อมูลจาก Frankfurter" : `อัตราวันที่ ${day} ข้อมูลจาก Frankfurter`}</footer>
    </div>
  );
}
