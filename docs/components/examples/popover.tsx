import { useState } from "recur";
import { Popover } from "recur/ui";

export default function App() {
  const [width, setWidth] = useState("320");
  return (
    <Popover trigger="Size" label="Size">
      <label className="ui-field">
        Width in pixels
        <input value={width} onChange={(e) => setWidth(e.target.value)} />
      </label>
    </Popover>
  );
}
