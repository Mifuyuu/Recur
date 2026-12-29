import { fetchJson, fetchText, saveData, useEffect, useState } from "recur";

// recur-check เปิดแอปนี้พร้อมเซิร์ฟเวอร์จำลองในเครื่อง แล้วอ่านผลจากไฟล์ result.json
const HERE = "http://127.0.0.1:47831";
const UNKNOWN = "https://localhost:47832";
const REAL = "https://api.frankfurter.dev/v2/rates";

type Line = { name: string; code: string; status: number; ms: number };
type Rate = { quote: string; rate: number };

export default function App() {
  const [step, setStep] = useState(0);
  const [lines, setLines] = useState<Line[]>([]);
  // นับทุก 50 ms ถ้าหน้าต่างค้าง ตัวเลขจะไม่เดิน
  const [ticks, setTicks] = useState(0);
  const [marks, setMarks] = useState<number[]>([]);

  useEffect(() => {
    const t = setInterval(() => setTicks((n) => n + 1), 50);
    return () => clearInterval(t);
  }, []);

  useEffect(() => {
    setMarks((m) => [...m, ticks]);
  }, [step]);

  useEffect(() => {
    const start = Date.now();
    const end = (name: string, code: string, status: number) => {
      setLines((l) => [...l, { name, code, status, ms: Date.now() - start }]);
      setStep((s) => s + 1);
    };
    const text = (name: string, address: string, timeout: number) =>
      fetchText(address, { timeout, onDone: (t, r) => end(name, `ok ${t}`, r.status), onError: (e, status) => end(name, e.code, status) });
    if (step === 0) fetchJson<{ hello: string }>(`${HERE}/data`, { onDone: (d, r) => end("data", `ok ${d.hello}`, r.status), onError: (e, status) => end("data", e.code, status) });
    if (step === 1) text("moved", `${HERE}/moved`, 5000);
    if (step === 2) text("big", `${HERE}/big`, 5000);
    if (step === 3) text("slow", `${HERE}/slow`, 1000);
    if (step === 4) {
      const task = text("cancel", `${HERE}/cancel`, 20000);
      setTimeout(() => task.cancel(), 300);
    }
    if (step === 5) text("unknown", `${UNKNOWN}/`, 5000);
    if (step === 6) fetchJson<Rate[]>(REAL, { timeout: 10000, onDone: (d, r) => end("real", `ok ${d.length}`, r.status), onError: (e, status) => end("real", e.code, status) });
    if (step === 7) saveData("result.json", { lines, marks }, { onDone: () => setStep((s) => s + 1), onError: () => {} });
  }, [step]);

  return (
    <div>
      {lines.map((l) => (
        <p key={l.name}>
          {l.name}: {l.code} {l.status} ({l.ms} ms)
        </p>
      ))}
      {step > 7 && <b>เสร็จแล้ว</b>}
    </div>
  );
}
