import { useState } from "recur";
import { Command } from "recur/ui";

export default function App() {
  const [last, setLast] = useState("-");
  return (
    <div className="ui-field">
      <Command
        placeholder="พิมพ์สิ่งที่อยากทำ"
        empty="ไม่พบ"
        items={[
          { group: "ไฟล์", label: "บันทึกใหม่", hint: "Ctrl+N", onSelect: () => setLast("บันทึกใหม่") },
          { group: "ไฟล์", label: "เปิดโฟลเดอร์", hint: "Ctrl+O", onSelect: () => setLast("เปิดโฟลเดอร์") },
          { group: "การตั้งค่า", label: "สีมืด", onSelect: () => setLast("สีมืด") },
          { group: "การตั้งค่า", label: "ภาษา", onSelect: () => setLast("ภาษา") },
        ]}
      />
      <p className="ui-soft">ล่าสุด: {last}</p>
    </div>
  );
}
