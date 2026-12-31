import { useState } from "recur";
import { Popover } from "recur/ui";

export default function App() {
  const [width, setWidth] = useState("320");
  return (
    <Popover trigger="ขนาด" label="ขนาด">
      <label className="ui-field">
        ความกว้างเป็นพิกเซล
        <input value={width} onChange={(e) => setWidth(e.target.value)} />
      </label>
    </Popover>
  );
}
