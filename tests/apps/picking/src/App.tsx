import { useState, showMenu } from "recur";
import "./app.css";

export default function App() {
  const [last, setLast] = useState("nothing yet");
  const [name, setName] = useState("Somchai");
  const [locked, setLocked] = useState(false);
  const rows = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
  return (
    <main>
      <h2>ข้อความที่ เลือกได้</h2>
      <p>The first line has <b>bold words</b> in it, and <i>more</i>.</p>
      <p className="center">Middle part</p>
      <p className="quiet">Nobody copies this</p>
      <p className="whole">All of <b>this</b> at once</p>
      <button onClick={() => setLast("pressed")}>Button words</button>
      <p>{last}</p>
      <div className="own" onContextMenu={() => showMenu([
        { label: "Rename", onSelect: () => setLast("rename") },
        { label: "Delete", onSelect: () => setLast("delete"), disabled: locked },
        "line",
        { label: locked ? "Unlock" : "Lock", onSelect: () => setLocked(!locked) },
      ])}>Own menu here</div>
      <div className="none" onContextMenu={(e) => e.preventDefault()}>No menu here</div>
      <button onClick={() => showMenu([{ label: "From a button", onSelect: () => setLast("button menu") }])}>More</button>
      <input aria-label="Name" value={name} onChange={(e) => setName(e.target.value)} />
      <div className="box">{rows.map((r) => <div key={r}>Row number {r}</div>)}</div>
      <p>✓ 😀 中文 ❤️ 👨‍👩‍👧 end</p>
    </main>
  );
}
