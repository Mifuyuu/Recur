import { useState } from "recur";
import { Dialog } from "recur/ui";

export default function App() {
  const [name, setName] = useState("เที่ยวทะเล");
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
        เปลี่ยนชื่อ
      </button>
      <Dialog open={open} title="เปลี่ยนชื่อรายการ" onClose={close}>
        <form
          className="ui-field"
          onSubmit={(e) => { e.preventDefault(); setName(typed); close(); }}
        >
          <label htmlFor="list">ชื่อ</label>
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
              ยกเลิก
            </button>
            <button
              type="submit"
              disabled={typed === ""}
            >
              เปลี่ยนชื่อ
            </button>
          </div>
        </form>
      </Dialog>
    </div>
  );
}
