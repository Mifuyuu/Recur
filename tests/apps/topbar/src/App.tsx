import { useState, useWindow, minimizeWindow, maximizeWindow, closeWindow } from "recur";
import "./app.css";

export default function App() {
  const { maximized, focused } = useWindow();
  const [over, setOver] = useState(false);
  const [stay, setStay] = useState(false);
  return (
    <div >
      <div className="bar">
        <span className="name">name</span>
        <button onClick={() => setOver(!over)}>over</button>
        <span className="still">still</span>
        <input className="find" aria-label="find" />
        <button className="b" windowButton="minimize">_</button>
        <button className="b" windowButton="maximize">[]</button>
        <button className="b" windowButton="close" onClick={(e) => { if (stay) e.preventDefault(); }}>x</button>
      </div>
      <p>{maximized ? "large" : "small"} {focused ? "in use" : "away"}</p>
      <button onClick={() => setStay(!stay)}>stay</button>
      <button onClick={() => minimizeWindow()}>a</button>
      <button onClick={() => maximizeWindow()}>b</button>
      <button onClick={() => { closeWindow(); }}>c</button>
      <button windowButton="close" aria-label="leave">named</button>
      <button windowButton="maximize" disabled>off</button>
      {over && <div className="over">on top</div>}
      {over && <div className="grip">grip</div>}
    </div>
  );
}
