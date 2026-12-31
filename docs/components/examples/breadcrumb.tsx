import { useState } from "recur";
import { Breadcrumb } from "recur/ui";

const way = ["Home", "Photos", "Summer"];

export default function App() {
  const [at, setAt] = useState(2);
  return (
    <div className="ui-field">
      <Breadcrumb
        items={way.slice(0, at + 1).map((label, i) => ({
          label,
          onSelect: i < at ? () => setAt(i) : undefined,
        }))}
      />
      {at < 2 && <button className="ui-outline ui-small" onClick={() => setAt(2)}>Open {way[2]}</button>}
    </div>
  );
}
