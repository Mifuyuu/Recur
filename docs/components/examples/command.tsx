import { useState } from "recur";
import { Command } from "recur/ui";

const note = <svg viewBox="0 0 16 16" width="16" height="16"><path d="M4 1.8h5.2L12.5 5v9.2H4zM9 2v3.2h3.3M6.2 8.2h4M6.2 11h4" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" /></svg>;
const folder = <svg viewBox="0 0 16 16" width="16" height="16"><path d="M1.8 4.2a1.2 1.2 0 0 1 1.2-1.2h3l1.6 1.8h5.4a1.2 1.2 0 0 1 1.2 1.2v5.8a1.2 1.2 0 0 1-1.2 1.2H3a1.2 1.2 0 0 1-1.2-1.2z" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" /></svg>;
const moon = <svg viewBox="0 0 16 16" width="16" height="16"><path d="M13.5 9.6A5.8 5.8 0 0 1 6.4 2.5a5.8 5.8 0 1 0 7.1 7.1z" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" /></svg>;
const globe = <svg viewBox="0 0 16 16" width="16" height="16"><path d="M8 14a6 6 0 1 0 0-12 6 6 0 0 0 0 12zM2 8h12M8 2c-4 4-4 8 0 12M8 2c4 4 4 8 0 12" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" /></svg>;

export default function App() {
  const [last, setLast] = useState("");
  return (
    <div className="ui-field">
      <Command
        placeholder="Type what you want to do"
        empty="Nothing found"
        items={[
          { group: "Files", label: "New note", hint: "Ctrl+N", icon: note, onSelect: () => setLast("New note") },
          { group: "Files", label: "Open folder", hint: "Ctrl+O", icon: folder, onSelect: () => setLast("Open folder") },
          { group: "Settings", label: "Dark colors", icon: moon, onSelect: () => setLast("Dark colors") },
          { group: "Settings", label: "Language", icon: globe, onSelect: () => setLast("Language") },
        ]}
      />
      {last !== "" && <p className="ui-soft">You chose {last}</p>}
    </div>
  );
}
