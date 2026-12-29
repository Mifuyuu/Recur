import { useEffect, useRef, useState, loadData, saveData, setTheme } from "recur";
import { TitleBar } from "./TitleBar";
import "./app.css";

type Entry = { id: number; text: string; mood: string };
type Look = { theme: string };

const MOODS = ["ดี", "เฉย ๆ", "เหนื่อย"];
const THEMES = [
  { id: "system", name: "ตามระบบ" },
  { id: "light", name: "สว่าง" },
  { id: "dark", name: "มืด" },
];

const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

/** ไฟล์ที่ยังไม่เคยมีไม่ใช่ข้อผิดพลาด แค่ยังไม่มีอะไรให้อ่าน */
async function readEntries(): Promise<Entry[]> {
  try {
    return await loadData<Entry[]>("entries.json");
  } catch (e) {
    if (e.code === "not_found") return [];
    throw e;
  }
}
async function readLook(): Promise<Look> {
  try {
    return await loadData<Look>("look.json");
  } catch {
    return { theme: "system" };
  }
}

export default function App() {
  const [entries, setEntries] = useState<Entry[]>([]);
  const [text, setText] = useState("");
  const [mood, setMood] = useState("ดี");
  const [theme, setChosen] = useState("system");
  const [note, setNote] = useState("กำลังเปิดบันทึก");
  const field = useRef<HTMLTextAreaElement>(null);
  const round = useRef(0);

  async function open() {
    try {
      const [saved, look] = await Promise.all([readEntries(), readLook()]);
      setEntries(saved);
      setChosen(look.theme);
      setTheme(look.theme);
      setNote("");
    } catch (e) {
      setNote("เปิดบันทึกไม่ได้: " + e.message);
    }
    field.current?.focus();
  }
  useEffect(() => { open(); }, []);

  async function keep(list: Entry[], done: string) {
    setEntries(list);
    round.current += 1;
    const mine = round.current;
    try {
      await saveData("entries.json", list);
      setNote(done);
      await sleep(2000);
      // ถ้ามีข้อความใหม่กว่านี้แล้ว ให้ข้อความนั้นอยู่ต่อ
      if (mine === round.current) setNote("");
    } catch (e) {
      setNote("เก็บลงไฟล์ไม่ได้: " + e.message);
    }
  }

  function add() {
    if (text.trim() === "") return;
    const id = entries.reduce((most, e) => Math.max(most, e.id), 0) + 1;
    keep([{ id, text: text.trim(), mood }, ...entries], "เก็บแล้ว");
    setText("");
    field.current?.focus();
  }

  async function choose(next: string) {
    setChosen(next);
    setTheme(next);
    try {
      await saveData("look.json", { theme: next });
    } catch (e) {
      setNote("จำสีที่เลือกไว้ไม่ได้: " + e.message);
    }
  }

  return (
    <div className="app">
      <TitleBar title="บันทึกประจำวัน">
        <div className="themes">
          {THEMES.map((t) => (
            <button key={t.id} className={t.id === theme ? "theme on" : "theme"} onClick={() => choose(t.id)}>{t.name}</button>
          ))}
        </div>
      </TitleBar>
      <main className="page">
        <div className="write">
          <textarea
            ref={field}
            className="text"
            rows={3}
            placeholder="วันนี้เป็นอย่างไร"
            value={text}
            onChange={(e) => setText(e.target.value)}
            onKeyDown={(e) => { if (e.key === "Enter" && e.ctrlKey) add(); }}
          />
          <div className="row">
            {MOODS.map((m) => <button key={m} className={m === mood ? "mood on" : "mood"} onClick={() => setMood(m)}>{m}</button>)}
            <span className="note" aria-live="polite">{note}</span>
            <button className="add" disabled={text.trim() === ""} onClick={add}>เพิ่ม</button>
          </div>
        </div>
        <div className="list">
          {entries.map((e) => (
            <div key={e.id} className="card">
              <p className="words">{e.text}</p>
              <span className="tag">{e.mood}</span>
              <button className="drop" aria-label={"ลบ " + e.text} onClick={() => keep(entries.filter((x) => x.id !== e.id), "ลบแล้ว")}>ลบ</button>
            </div>
          ))}
          {entries.length === 0 && note === "" && <p className="empty">ยังไม่มีบันทึก</p>}
        </div>
      </main>
    </div>
  );
}
