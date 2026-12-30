import { useState } from "recur";
import { Dialog } from "recur/ui";

export default function App() {
  const [open, setOpen] = useState(false);
  const close = () => setOpen(false);
  return (
    <>
      <button
        className="ui-outline"
        onClick={() => setOpen(true)}
      >
        Delete everything
      </button>
      <Dialog open={open} title="Delete all 12 expenses?" onClose={close}>
        <p className="ui-soft">They cannot be brought back.</p>
        <div className="ui-dialog-end">
          <button className="ui-outline" onClick={close}>Cancel</button>
          <button className="ui-bad" onClick={close}>Delete</button>
        </div>
      </Dialog>
    </>
  );
}
