import { useState } from "recur";
import { CommandDialog } from "recur/ui";

export default function App() {
  const [open, setOpen] = useState(false);
  return (
    <div onKeyDown={(e) => { if (e.ctrlKey && e.key === "k") { e.preventDefault(); setOpen(true); } }}>
      <button className="ui-outline" onClick={() => setOpen(true)}>
        ค้นหาทุกอย่าง <span className="ui-kbd">Ctrl K</span>
      </button>
      <CommandDialog
        open={open}
        onClose={() => setOpen(false)}
        placeholder="ค้นหา"
        items={[{ label: "บันทึกใหม่" }, { label: "เปิดโฟลเดอร์" }, { label: "การตั้งค่า" }]}
      />
    </div>
  );
}
