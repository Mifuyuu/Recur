import { useState, type FormEvent } from "recur";
import type { Todo } from "./todos";

type Props = {
  todo: Todo;
  editing: boolean;
  onEdit: (id: number) => void;
  onSave: (id: number, text: string) => void;
  onToggle: (id: number) => void;
  onRemove: (id: number) => void;
};

export default function TodoItem({ todo, editing, onEdit, onSave, onToggle, onRemove }: Props) {
  if (editing) {
    return <Editor todo={todo} onSave={onSave} onCancel={() => onEdit(0)} />;
  }
  return (
    <div className={todo.done ? "row done" : "row"}>
      <label className="what">
        <input type="checkbox" checked={todo.done} onChange={() => onToggle(todo.id)} />
        <span className="words">{todo.text}</span>
      </label>
      <button className="small" aria-label={`แก้ไข ${todo.text}`} onClick={() => onEdit(todo.id)}>
        แก้ไข
      </button>
      <button className="small remove" aria-label={`ลบ ${todo.text}`} onClick={() => onRemove(todo.id)}>
        ลบ
      </button>
    </div>
  );
}

function Editor({ todo, onSave, onCancel }: { todo: Todo; onSave: (id: number, text: string) => void; onCancel: () => void }) {
  const [text, setText] = useState(todo.text);

  function save(e: FormEvent) {
    e.preventDefault();
    onSave(todo.id, text.trim());
  }

  return (
    <form className="row" onSubmit={save}>
      <input
        className="field"
        aria-label="แก้ข้อความ"
        value={text}
        autoFocus
        onChange={(e) => setText(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Escape") onCancel();
        }}
      />
      <button className="small save">บันทึก</button>
      <button className="small" type="button" onClick={onCancel}>
        ยกเลิก
      </button>
    </form>
  );
}
