import { useState } from "recur";
import { Sheet } from "recur/ui";

export default function App() {
  const [open, setOpen] = useState(false);
  return (
    <>
      <button className="ui-outline" onClick={() => setOpen(true)}>แก้โปรไฟล์</button>
      <Sheet open={open} title="แก้โปรไฟล์" onClose={() => setOpen(false)}>
        <p className="ui-soft">คนอื่นจะเห็นข้อมูลนี้</p>
        <label className="ui-field">ชื่อ <input defaultValue="Ann Lee" /></label>
        <label className="ui-field">อีเมล <input defaultValue="ann@example.com" /></label>
        <button onClick={() => setOpen(false)}>บันทึก</button>
      </Sheet>
    </>
  );
}
