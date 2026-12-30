import { useState } from "recur";
import "recur/ui.css";

export default function App() {
  const [note, setNote] = useState("");
  return (
    <div className="ui-field">
      <label htmlFor="note">Note</label>
      <textarea
        id="note"
        rows={3}
        maxLength={200}
        placeholder="Optional"
        value={note}
        onChange={(e) => setNote(e.target.value)}
      />
      <p className="ui-soft">{note.length} / 200</p>
    </div>
  );
}
