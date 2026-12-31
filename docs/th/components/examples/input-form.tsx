import { useState } from "recur";
import "recur/ui.css";

export default function App() {
  const [task, setTask] = useState("");
  const [last, setLast] = useState("");
  return (
    <form
      className="ui-field"
      onSubmit={(e) => { e.preventDefault(); setLast(task); setTask(""); }}
    >
      <label htmlFor="task">งานใหม่</label>
      <div className="ui-row">
        <input
          id="task"
          style={{ flexGrow: 1 }}
          value={task}
          onChange={(e) => setTask(e.target.value)}
        />
        <button type="submit" disabled={task === ""}>เพิ่ม</button>
      </div>
      <p className="ui-soft">
        {last ? `เพิ่มแล้ว: ${last}` : "กด Enter เพื่อเพิ่ม"}
      </p>
    </form>
  );
}
