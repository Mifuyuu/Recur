import { useState } from "recur";
import "./app.css";

export default function App() {
  const [dark, setDark] = useState(false);
  const [flip, setFlip] = useState(false);

  return (
    <div className={dark ? "dark" : ""}>
      <div className="chain">
        <div className="swatch">s</div>
      </div>
      <div className="self-var">in</div>
      <div className="wheel">w</div>
      <div className="row">
        <div className="item first">A</div>
        <div className={flip ? "item flipped" : "item second"}>B</div>
        <div className="item">C</div>
      </div>
      <div className="row">
        <div className="item button danger">D</div>
        <div className="item copy">R</div>
      </div>
      <button onClick={() => setDark(!dark)}>toggle-dark</button>
      <button onClick={() => setFlip(!flip)}>toggle-order</button>
    </div>
  );
}
