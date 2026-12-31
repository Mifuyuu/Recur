import { useState } from "recur";
import { DropdownMenu } from "recur/ui";

export default function App() {
  const [grid, setGrid] = useState(true);
  return (
    <DropdownMenu
      trigger="Options"
      label="Options"
      items={[
        { label: "Rename", hint: "F2" },
        { label: "Share", hint: "Ctrl+S" },
        { label: "Show grid", checked: grid, line: true, onSelect: () => setGrid(!grid) },
        { label: "Locked", checked: false, disabled: true },
        { label: "Delete", bad: true, line: true },
      ]}
    />
  );
}
