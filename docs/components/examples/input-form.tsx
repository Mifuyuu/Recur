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
      <label htmlFor="task">New task</label>
      <div className="ui-row">
        <input
          id="task"
          style={{ flexGrow: 1 }}
          value={task}
          onChange={(e) => setTask(e.target.value)}
        />
        <button type="submit" disabled={task === ""}>Add</button>
      </div>
      <p className="ui-soft">
        {last ? `Added: ${last}` : "Press Enter to add it."}
      </p>
    </form>
  );
}
