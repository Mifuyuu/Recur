import { useState } from "recur";
import { Toggle } from "recur/ui";

const b = <svg viewBox="0 0 16 16" width="16" height="16"><path d="M4.5 2.5h4a2.75 2.75 0 0 1 0 5.5h-4zM4.5 8h4.7a2.75 2.75 0 0 1 0 5.5H4.5z" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" /></svg>;
const i = <svg viewBox="0 0 16 16" width="16" height="16"><path d="M6.5 2.5h5M4.5 13.5h5M9.5 2.5l-3 11" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" /></svg>;
const u = <svg viewBox="0 0 16 16" width="16" height="16"><path d="M4.5 2.5v5a3.5 3.5 0 0 0 7 0v-5M3.5 13.5h9" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" /></svg>;

export default function App() {
  const [bold, setBold] = useState(true);
  const [slanted, setSlanted] = useState(false);
  const [under, setUnder] = useState(false);
  return (
    <div className="ui-row">
      <Toggle on={bold} onChange={setBold} label="ตัวหนา">{b}</Toggle>
      <Toggle on={slanted} onChange={setSlanted} label="ตัวเอียง">{i}</Toggle>
      <Toggle on={under} onChange={setUnder} label="ขีดเส้นใต้">{u}</Toggle>
    </div>
  );
}
