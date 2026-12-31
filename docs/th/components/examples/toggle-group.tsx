import { useState } from "recur";
import { ToggleGroup } from "recur/ui";

export default function App() {
  const [view, setView] = useState("week");
  return (
    <ToggleGroup
      label="มุมมอง"
      value={view}
      onChange={setView}
      options={[
        { value: "day", label: "วัน" },
        { value: "week", label: "สัปดาห์" },
        { value: "month", label: "เดือน" },
      ]}
    />
  );
}
