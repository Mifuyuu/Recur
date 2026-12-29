import { useRef, useState, setTheme } from "recur";
import "./app.css";

export default function App() {
  const [open, setOpen] = useState(false);
  const field = useRef<HTMLInputElement>(null);
  const far = useRef<HTMLDivElement>(null);
  const [there, setThere] = useState("");
  return (
    <main>
      <h1>page</h1>
      <div className="card">card</div>
      <div className="wide">wide</div>
      <div className="late">late</div>
      <input className="field" defaultValue="words" ref={field} />
      <input type="checkbox" defaultChecked />
      <button onClick={() => setTheme("dark")}>dark</button>
      <button onClick={() => setTheme("light")}>light</button>
      <button onClick={() => setTheme("system")}>system</button>
      <button onClick={() => field.current?.select()}>select</button>
      <button onClick={() => { setOpen(true); far.current?.scrollIntoView(); setThere(far.current ? "yes" : "no"); }}>far</button>
      <button onClick={() => { if (far.current !== null) far.current.scrollIntoView(); setThere(far.current ? "yes" : "no"); }}>again</button>
      <button onClick={() => { setOpen(false); }}>shut</button>
      <p>there:{there}</p>
      {open && <div className="far" ref={far}>end</div>}
    </main>
  );
}
