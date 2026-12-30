import { useState } from "recur";
import "recur/ui.css";

export default function App() {
  const [note, setNote] = useState("");
  return (
    <div className="ui-field">
      <label htmlFor="note">บันทึก</label>
      <textarea
        id="note"
        rows={3}
        maxLength={200}
        placeholder="ใส่หรือไม่ก็ได้"
        value={note}
        onChange={(e) => setNote(e.target.value)}
      />
      <p className="ui-soft">{note.length} / 200</p>
    </div>
  );
}
