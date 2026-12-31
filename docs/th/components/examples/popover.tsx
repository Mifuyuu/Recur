import { useState } from "recur";
import { Popover } from "recur/ui";

export default function App() {
  const [width, setWidth] = useState("320");
  const [height, setHeight] = useState("180");
  return (
    <Popover trigger="ขนาด" label="ขนาด">
      <div className="ui-field">
        <h3>ขนาด</h3>
        <p className="ui-soft">ขนาดของภาพที่จะได้</p>
        <label className="ui-ends">
          กว้าง <input style={{ width: 140 }} value={width} onChange={(e) => setWidth(e.target.value)} />
        </label>
        <label className="ui-ends">
          สูง <input style={{ width: 140 }} value={height} onChange={(e) => setHeight(e.target.value)} />
        </label>
      </div>
    </Popover>
  );
}
