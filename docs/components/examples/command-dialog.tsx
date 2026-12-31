import { useState } from "recur";
import { CommandDialog } from "recur/ui";

export default function App() {
  const [open, setOpen] = useState(false);
  return (
    <div onKeyDown={(e) => { if (e.ctrlKey && e.key === "k") { e.preventDefault(); setOpen(true); } }}>
      <button className="ui-outline" onClick={() => setOpen(true)}>
        Find anything <span className="ui-kbd">Ctrl K</span>
      </button>
      <CommandDialog
        open={open}
        onClose={() => setOpen(false)}
        placeholder="Search"
        items={[{ label: "New note" }, { label: "Open folder" }, { label: "Settings" }]}
      />
    </div>
  );
}
