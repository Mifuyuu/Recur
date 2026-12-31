import { useState } from "recur";
import { Sheet } from "recur/ui";

export default function App() {
  const [open, setOpen] = useState(false);
  return (
    <>
      <button className="ui-outline" onClick={() => setOpen(true)}>แก้โปรไฟล์</button>
      <Sheet open={open} title="แก้โปรไฟล์" onClose={() => setOpen(false)}>
        <label className="ui-field">ชื่อ <input defaultValue="Ann Lee" /></label>
        <button onClick={() => setOpen(false)}>บันทึก</button>
      </Sheet>
    </>
  );
}
