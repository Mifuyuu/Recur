import { useState } from "recur";
import { DropdownMenu } from "recur/ui";

export default function App() {
  const [grid, setGrid] = useState(true);
  return (
    <DropdownMenu
      trigger="ตัวเลือก"
      label="ตัวเลือก"
      items={[
        { label: "เปลี่ยนชื่อ", hint: "F2" },
        { label: "แชร์", hint: "Ctrl+S" },
        { label: "แสดงเส้นตาราง", checked: grid, line: true, onSelect: () => setGrid(!grid) },
        { label: "ล็อก", checked: false, disabled: true },
        { label: "ลบ", bad: true, line: true },
      ]}
    />
  );
}
