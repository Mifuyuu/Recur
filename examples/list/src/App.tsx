import { useState } from "recur";
import TaskRow from "./TaskRow";
import { makeTasks, type Task } from "./tasks";
import "./app.css";

type Filter = "all" | "open" | "done";

const FILTERS: { id: Filter; label: string }[] = [
  { id: "all", label: "ทั้งหมด" },
  { id: "open", label: "ยังไม่เสร็จ" },
  { id: "done", label: "เสร็จแล้ว" },
];

export default function App() {
  const [tasks, setTasks] = useState<Task[]>(() => makeTasks(1000));
  const [filter, setFilter] = useState<Filter>("all");
  const [nextId, setNextId] = useState(1001);

  const done = tasks.filter((t) => t.done).length;
  const visible = tasks.filter((t) => filter === "all" || t.done === (filter === "done"));

  function add() {
    setTasks((old) => [{ id: nextId, title: `งานใหม่หมายเลข ${nextId}`, done: false }, ...old]);
    setNextId(nextId + 1);
  }

  const toggle = (id: number) => setTasks((old) => old.map((t) => (t.id === id ? { ...t, done: !t.done } : t)));
  const remove = (id: number) => setTasks((old) => old.filter((t) => t.id !== id));

  return (
    <div className="app">
      <header className="top">
        <div>
          <h1 className="title">งานของฉัน</h1>
          <p className="count">
            เสร็จแล้ว {done} จาก {tasks.length} งาน
          </p>
        </div>
        <button className="add" onClick={add}>
          เพิ่มงาน
        </button>
      </header>

      <nav className="filters">
        {FILTERS.map((f) => (
          <button key={f.id} className={f.id === filter ? "filter selected" : "filter"} onClick={() => setFilter(f.id)}>
            {f.label}
          </button>
        ))}
      </nav>

      <main className="list">
        {visible.length === 0 && <p className="empty">ไม่มีงานในหมวดนี้</p>}
        {visible.map((t) => (
          <TaskRow key={t.id} task={t} onToggle={toggle} onRemove={remove} />
        ))}
      </main>
    </div>
  );
}
