import { appVersion, checkUpdate, installUpdate, loadData, saveData, useEffect, useState, type CommandError } from "recur";

// recur-check เปิดแอปนี้พร้อมเซิร์ฟเวอร์จำลองในเครื่อง เซิร์ฟเวอร์ตอบไม่เหมือนกันในแต่ละรอบ
// แอปสั่งอัปเดตไปเรื่อย ๆ และจดว่าแต่ละรอบเป็นอย่างไร รอบสุดท้ายเป็นไฟล์ดี แอปจึงถูกแทนด้วยรุ่นใหม่
type Saved = { opens: number; version: string; found: string; tries: string[] };

const MOST = 20;

export default function App() {
  const [data, setData] = useState<Saved>({ opens: 0, version: "", found: "", tries: [] });
  const [phase, setPhase] = useState(0);
  const [part, setPart] = useState(0);

  // บันทึกก่อน แล้วค่อยลองรอบถัดไป
  function save(next: Saved) {
    setData(next);
    saveData("result.json", next, { onDone: () => setPhase((p) => p + 1), onError: () => {} });
  }
  function begin(before: Saved) {
    const next = { ...before, opens: before.opens + 1, version: appVersion };
    setData(next);
    checkUpdate({
      onDone: (u) => save({ ...next, found: `${u.available} ${u.version} ${u.notes}` }),
      onError: (e) => save({ ...next, found: e.code }),
    });
  }

  useEffect(() => {
    loadData<Saved>("result.json", { onDone: begin, onError: (e) => { if (e.code === "not_found") begin(data); } });
  }, []);

  useEffect(() => {
    if (phase === 0 || phase > MOST || data.opens > 1) return;
    installUpdate({ onProgress: setPart, onError: (e: CommandError) => save({ ...data, tries: [...data.tries, e.code] }) });
  }, [phase]);

  return (
    <div>
      <h1>รุ่น {appVersion}</h1>
      <p>เปิดครั้งที่ {data.opens}: {data.found}</p>
      <p>รอบที่ {phase} ({Math.round(part * 100)}%)</p>
      <p>{data.tries.join(", ")}</p>
    </div>
  );
}
