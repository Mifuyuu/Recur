import { useState } from "recur";
import { ToggleGroup } from "recur/ui";

export default function App() {
  const [view, setView] = useState("week");
  return (
    <ToggleGroup
      label="View"
      value={view}
      onChange={setView}
      options={[
        { value: "day", label: "Day" },
        { value: "week", label: "Week" },
        { value: "month", label: "Month" },
      ]}
    />
  );
}
