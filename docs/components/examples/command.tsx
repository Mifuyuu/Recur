import { useState } from "recur";
import { Command } from "recur/ui";

export default function App() {
  const [last, setLast] = useState("-");
  return (
    <div className="ui-field">
      <Command
        placeholder="Type what you want to do"
        empty="Nothing found"
        items={[
          { group: "Files", label: "New note", hint: "Ctrl+N", onSelect: () => setLast("New note") },
          { group: "Files", label: "Open folder", hint: "Ctrl+O", onSelect: () => setLast("Open folder") },
          { group: "Settings", label: "Dark colors", onSelect: () => setLast("Dark colors") },
          { group: "Settings", label: "Language", onSelect: () => setLast("Language") },
        ]}
      />
      <p className="ui-soft">Last: {last}</p>
    </div>
  );
}
