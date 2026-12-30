import "./app.css";
import { useState } from "recur";
import { Dialog } from "recur/ui";

export default function App() {
  const [open, setOpen] = useState(false);
  const [on, setOn] = useState(true);
  return (
    <div className="ui-card">
      <button className="wide" onClick={() => setOpen(true)}>Remove</button>
      <button className="ui-outline" disabled>Not now</button>
      <label className="ui-check"><input type="checkbox" checked={on} onChange={(e) => setOn(e.target.checked)} />Every month</label>
      <input placeholder="Name" />
      <div className="tall">Far below</div>
      <Dialog open={open} title="Remove all?" onClose={() => setOpen(false)}>
        <p>They will be gone.</p>
        <div className="ui-dialog-end">
          <button className="ui-outline" onClick={() => setOpen(false)}>Keep</button>
          <button className="ui-bad" onClick={() => setOpen(false)}>Yes</button>
        </div>
      </Dialog>
    </div>
  );
}
