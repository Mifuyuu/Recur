import { loadData, saveData, useEffect, useState, type FormEvent } from "recur";
import TodoItem from "./TodoItem";
import { FILE, FIRST, type Saved } from "./todos";
import logo from "./logo.png";
import "./app.css";

type Filter = "all" | "open" | "done";

const FILTERS: { id: Filter; label: string }[] = [
  { id: "all", label: "ทั้งหมด" },
  { id: "open", label: "ยังไม่เสร็จ" },
  { id: "done", label: "เสร็จแล้ว" },
];

export default function App() {
  const [data, setData] = useState<Saved>({ todos: [], nextId: 1 });
  // loading: กำลังเปิดไฟล์, ready: ใช้ได้, broken: เปิดไฟล์ไม่ได้ จึงยังไม่ให้แก้ เพื่อไม่ให้เขียนทับ
  const [phase, setPhase] = useState<"loading" | "ready" | "broken">("loading");
  const [problem, setProblem] = useState("");
  const [unsaved, setUnsaved] = useState(false);
  const [text, setText] = useState("");
  const [filter, setFilter] = useState<Filter>("all");
  const [editing, setEditing] = useState(0);
  const [note, setNote] = useState("");

  const todos = data.todos;
  const left = todos.filter((t) => !t.done).length;
  const visible = todos.filter((t) => filter === "all" || t.done === (filter === "done"));

  useEffect(() => {
    loadData<Saved>(FILE, {
      onDone: (saved, file) => {
        setData(saved);
        setPhase("ready");
        if (file.recovered) setProblem("ไฟล์ล่าสุดเสีย จึงเปิดรายการที่บันทึกไว้ก่อนหน้านั้นแทน สิ่งที่เพิ่งแก้อาจหายไป");
        if (file.readOnly) setProblem("แอปนี้เปิดอยู่อีกหน้าต่างหนึ่ง สิ่งที่แก้ในหน้าต่างนี้จะไม่ถูกบันทึก");
      },
      onError: (e) => {
        // ยังไม่มีไฟล์ แปลว่าเพิ่งเปิดแอปครั้งแรก
        if (e.code === "not_found") {
          setData(FIRST);
          setPhase("ready");
        } else {
          setPhase("broken");
          setProblem(`เปิดรายการที่บันทึกไว้ไม่ได้: ${e.message}`);
        }
      },
    });
  }, []);

  // ข้อความแจ้งผลหายไปเองใน 4 วินาที
  useEffect(() => {
    if (note === "") return;
    const timer = setTimeout(() => setNote(""), 4000);
    return () => clearTimeout(timer);
  }, [note]);

  // ทุกครั้งที่รายการเปลี่ยน แสดงผลทันทีแล้วบันทึก
  function change(next: Saved) {
    setData(next);
    saveData(FILE, next, {
      onDone: () => {
        if (unsaved) setProblem("");
        setUnsaved(false);
      },
      onError: (e) => {
        setUnsaved(true);
        setProblem(`ยังไม่ได้บันทึก: ${e.message}`);
      },
    });
  }

  function add(e: FormEvent) {
    e.preventDefault();
    const words = text.trim();
    if (words === "" || phase !== "ready") return;
    change({ todos: [...todos, { id: data.nextId, text: words, done: false }], nextId: data.nextId + 1 });
    setText("");
    setNote(`เพิ่ม ${words} แล้ว`);
  }

  function save(id: number, words: string) {
    setEditing(0);
    if (words === "") return;
    change({ ...data, todos: todos.map((t) => (t.id === id ? { ...t, text: words } : t)) });
    setNote(`แก้เป็น ${words} แล้ว`);
  }

  const toggle = (id: number) => change({ ...data, todos: todos.map((t) => (t.id === id ? { ...t, done: !t.done } : t)) });
  const remove = (id: number) => {
    change({ ...data, todos: todos.filter((t) => t.id !== id) });
    setNote("ลบแล้ว 1 รายการ");
  };
  const startOver = () => {
    setPhase("ready");
    setProblem("");
    change({ todos: [], nextId: 1 });
  };

  return (
    <div className="app">
      <header className="top">
        <img src={logo} alt="" width={52} height={52} />
        <div>
          <h1 className="title">สิ่งที่ต้องทำ</h1>
          <p className="count">
            เหลืออีก <strong>{left}</strong> จาก {todos.length} รายการ
          </p>
        </div>
      </header>

      {problem !== "" && (
        <div className="problem">
          <p className="problem-text" aria-live="polite">
            {problem}
          </p>
          {unsaved && (
            <button className="small" onClick={() => change(data)}>
              ลองบันทึกอีกครั้ง
            </button>
          )}
          {phase === "broken" && (
            <button className="small" onClick={startOver}>
              เริ่มรายการใหม่
            </button>
          )}
          {phase === "ready" && !unsaved && (
            <button className="small" onClick={() => setProblem("")}>
              รับทราบ
            </button>
          )}
        </div>
      )}

      <form className="add" onSubmit={add}>
        <input className="field" aria-label="รายการใหม่" placeholder="พิมพ์สิ่งที่ต้องทำ แล้วกด Enter" value={text} autoFocus onChange={(e) => setText(e.target.value)} />
        <button className="main" disabled={text.trim() === "" || phase !== "ready"}>
          เพิ่ม
        </button>
      </form>

      <nav className="filters" aria-label="เลือกหมวด">
        {FILTERS.map((f) => (
          <button key={f.id} className={f.id === filter ? "filter selected" : "filter"} onClick={() => setFilter(f.id)}>
            {f.label}
          </button>
        ))}
      </nav>

      <main className="list">
        {phase === "ready" && visible.length === 0 && <p className="empty">ไม่มีรายการในหมวดนี้</p>}
        {visible.map((t) => (
          <TodoItem key={t.id} todo={t} editing={t.id === editing} onEdit={setEditing} onSave={save} onToggle={toggle} onRemove={remove} />
        ))}
      </main>

      <p className="note" aria-live="polite">
        {note}
      </p>
    </div>
  );
}
