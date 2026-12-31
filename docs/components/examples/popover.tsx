import { useState } from "recur";
import { Popover } from "recur/ui";

export default function App() {
  const [width, setWidth] = useState("320");
  const [height, setHeight] = useState("180");
  return (
    <Popover trigger="Size" label="Size">
      <div className="ui-field">
        <h3>Size</h3>
        <p className="ui-soft">How large the picture will be.</p>
        <label className="ui-ends">
          Width <input style={{ width: 140 }} value={width} onChange={(e) => setWidth(e.target.value)} />
        </label>
        <label className="ui-ends">
          Height <input style={{ width: 140 }} value={height} onChange={(e) => setHeight(e.target.value)} />
        </label>
      </div>
    </Popover>
  );
}
