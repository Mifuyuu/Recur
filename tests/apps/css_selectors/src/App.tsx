import { useState } from "recur";
import "./app.css";

export default function App() {
  const [items, setItems] = useState<string[]>(["One", "Two", "Three"]);
  const [on, setOn] = useState(false);
  const [filled, setFilled] = useState(false);

  return (
    <div className="wrap">
      <div className="calc-sub">calc-sub</div>
      <div className="calc-var">calc-var</div>
      <div className="calc-vp">calc-vp</div>

      <div className="list">
        {items.map((name) => (
          <p key={name} className="item">{name}</p>
        ))}
      </div>

      <div className="nth-list">
        <p className="row">R1</p>
        <p className="row">R2</p>
        <p className="row">R3</p>
        <p className="row">R4</p>
      </div>

      <div className="not-list">
        <p className="pill active">ActivePill</p>
        <p className="pill">MutedPill</p>
      </div>

      <div className="sib-list">
        <p className={on ? "lead on" : "lead"}>Lead</p>
        <p className="step">NextStep</p>
        <p className="tail">LaterTail</p>
      </div>

      <div className="empty-wrap">
        <div className="empty-box">{filled ? <span>Filled</span> : null}</div>
        <p className="empty-label">EmptyStatus</p>
      </div>

      <button onClick={() => setItems(["Solo"])}>ToSolo</button>
      <button onClick={() => setItems(["Zero", ...items])}>Prepend</button>
      <button onClick={() => setOn(!on)}>ToggleLead</button>
      <button onClick={() => setFilled(!filled)}>ToggleEmpty</button>
    </div>
  );
}
