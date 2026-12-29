import { useState } from "recur";
import "./app.css";

export default function App() {
  const [busy, setBusy] = useState(false);
  return (
    <main>
      <div className="note">hello</div>
      <button onClick={() => setBusy(!busy)}>Work</button>
      {busy && <svg className="spin" width="24" height="24" viewBox="0 0 24 24" aria-label="working"><path d="M12 3a9 9 0 1 0 9 9" fill="none" stroke="currentColor" strokeWidth="3" /></svg>}
      <div className="far" />
      <svg className="spin" width="24" height="24" viewBox="0 0 24 24"><path d="M12 3a9 9 0 1 0 9 9" fill="none" stroke="currentColor" strokeWidth="3" /></svg>
      <div className="slide">passes by</div>
    </main>
  );
}
