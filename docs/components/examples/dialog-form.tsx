import { useState } from "recur";
import { Dialog } from "recur/ui";

export default function App() {
  const [name, setName] = useState("Holiday");
  const [typed, setTyped] = useState("");
  const [open, setOpen] = useState(false);
  const close = () => setOpen(false);
  return (
    <div className="ui-row">
      <h3>{name}</h3>
      <button
        className="ui-outline ui-small"
        onClick={() => { setTyped(name); setOpen(true); }}
      >
        Rename
      </button>
      <Dialog open={open} title="Rename the list" onClose={close}>
        <form
          className="ui-field"
          onSubmit={(e) => { e.preventDefault(); setName(typed); close(); }}
        >
          <label htmlFor="list">Name</label>
          <input
            id="list"
            value={typed}
            onChange={(e) => setTyped(e.target.value)}
          />
          <div className="ui-dialog-end">
            <button
              type="button"
              className="ui-outline"
              onClick={close}
            >
              Cancel
            </button>
            <button type="submit" disabled={typed === ""}>Rename</button>
          </div>
        </form>
      </Dialog>
    </div>
  );
}
