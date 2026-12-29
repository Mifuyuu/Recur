import { useState } from "recur";
import type { Task } from "./tasks";

type Props = {
  task: Task;
  onToggle: (id: number) => void;
  onRemove: (id: number) => void;
};

export default function TaskRow({ task, onToggle, onRemove }: Props) {
  const [open, setOpen] = useState(false);

  return (
    <section className={task.done ? "task done" : "task"}>
      <div className="line" onClick={() => setOpen(!open)}>
        <button
          className="check"
          onClick={(e) => {
            e.stopPropagation();
            onToggle(task.id);
          }}
        >
          {task.done && "✓"}
        </button>
        <span className="name">{task.title}</span>
        <button
          className="remove"
          onClick={(e) => {
            e.stopPropagation();
            onRemove(task.id);
          }}
        >
          ลบ
        </button>
      </div>
      {open && (
        <p className="detail">
          รายละเอียดของงานหมายเลข {task.id} ข้อความนี้ยาวพอที่จะต้องขึ้นบรรทัดใหม่ เพื่อดูว่าภาษาไทยที่ไม่มีช่องว่างระหว่างคำถูกตัดบรรทัดตรงตำแหน่งที่อ่านรู้เรื่องหรือไม่
        </p>
      )}
    </section>
  );
}
