import "recur/ui.css";
import { useState } from "recur";

export default function App() {
  const [size, setSize] = useState(40);
  return (
    <label className="ui-field">
      <span className="ui-ends">ความดัง <span className="ui-soft">{size}%</span></span>
      <input
        type="range"
        min={0}
        max={100}
        value={size}
        onChange={(e) => setSize(Number(e.target.value))}
      />
    </label>
  );
}
