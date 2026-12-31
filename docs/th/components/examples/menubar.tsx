import { Menubar } from "recur/ui";

export default function App() {
  return (
    <Menubar
      menus={[
        { label: "ไฟล์", items: [{ label: "สร้างใหม่", hint: "Ctrl+N" }, { label: "เปิด", hint: "Ctrl+O" }, { label: "ออก", line: true }] },
        { label: "แก้ไข", items: [{ label: "เลิกทำ", hint: "Ctrl+Z" }, { label: "ทำซ้ำ", hint: "Ctrl+Y" }] },
        { label: "มุมมอง", items: [{ label: "แถบข้าง", checked: true }, { label: "แถบสถานะ", checked: false }] },
      ]}
    />
  );
}
