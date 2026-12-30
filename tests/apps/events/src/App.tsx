import { useState, MouseEvent, KeyboardEvent, UIEvent } from "recur";
import "./app.css";

export default function App() {
  const [hoverLog, setHoverLog] = useState("");
  const [mouseLog, setMouseLog] = useState("");
  const [movePos, setMovePos] = useState("none");
  const [dblCount, setDblCount] = useState(0);
  const [keyLog, setKeyLog] = useState("");
  const [scrollLog, setScrollLog] = useState("0,0/0,0/0,0");
  const [outerScrolls, setOuterScrolls] = useState(0);
  const [text, setText] = useState("");
  const [away, setAway] = useState(false);
  const [dodges, setDodges] = useState(0);

  function dodge() {
    setAway(true);
    setDodges((n) => n + 1);
  }

  function appendHover(tag: string) {
    setHoverLog((old) => (old ? `${old},${tag}` : tag));
  }
  function appendMouse(tag: string) {
    setMouseLog((old) => (old ? `${old}|${tag}` : tag));
  }
  function handleMove(e: MouseEvent) {
    setMovePos(`${Math.round(e.clientX)},${Math.round(e.clientY)}`);
  }
  function handleKeyUp(e: KeyboardEvent) {
    const mods = `${e.shiftKey ? "S" : ""}${e.ctrlKey ? "C" : ""}`;
    setKeyLog((old) => (old ? `${old},` : "") + `up:${e.key}:${mods}:${e.target.value}`);
  }
  function handleScroll(e: UIEvent) {
    const t = e.currentTarget;
    setScrollLog(
      `${Math.round(t.scrollTop)},${Math.round(t.scrollLeft)}/` +
      `${Math.round(t.clientHeight)},${Math.round(t.clientWidth)}/` +
      `${Math.round(t.scrollHeight)},${Math.round(t.scrollWidth)}`
    );
  }

  return (
    <div onScroll={() => setOuterScrolls((n) => n + 1)}>
      <div
        className="outer"
        onMouseEnter={() => appendHover("enter:outer")}
        onMouseLeave={() => appendHover("leave:outer")}
      >
        <div
          className="inner"
          onMouseEnter={() => appendHover("enter:inner")}
          onMouseLeave={() => appendHover("leave:inner")}
        >
          InnerBox
        </div>
      </div>

      <div
        className="pad"
        onMouseDown={(e) => appendMouse(`down:${e.button}:${Math.round(e.clientX)},${Math.round(e.clientY)}:${e.shiftKey ? "S" : ""}${e.ctrlKey ? "C" : ""}`)}
        onMouseUp={(e) => appendMouse(`up:${e.button}`)}
        onClick={(e) => appendMouse(`click:${e.button}:${Math.round(e.clientX)},${Math.round(e.clientY)}`)}
        onDoubleClick={() => setDblCount((n) => n + 1)}
        onMouseMove={handleMove}
      >
        MousePad
      </div>

      <button
        disabled
        onMouseDown={() => appendMouse("disabled-down")}
        onMouseEnter={() => appendHover("disabled-enter")}
      >
        DisabledBtn
      </button>

      <input
        placeholder="TypeHere"
        value={text}
        onChange={(e) => setText(e.target.value)}
        onKeyDown={(e) => setKeyLog((old) => (old ? `${old},` : "") + `down:${e.key}`)}
        onKeyUp={handleKeyUp}
      />

      <button
        onMouseDown={(e) => e.preventDefault()}
      >
        NoFocusBtn
      </button>

      <div className="scroller" onScroll={handleScroll}>
        <div className="tall">ScrollBody</div>
      </div>

      <div className={away ? "dodge away" : "dodge"} onMouseEnter={dodge} onMouseLeave={() => setAway(false)}>Dodger</div>

      <p>dodges={dodges}:{away ? "away" : "home"}</p>
      <p>hover={hoverLog}</p>
      <p>mouse={mouseLog}</p>
      <p>move={movePos}</p>
      <p>dbl={dblCount}</p>
      <p>keys={keyLog}</p>
      <p>scroll={scrollLog}</p>
      <p>outerScrolls={outerScrolls}</p>
    </div>
  );
}
