import { useState } from "recur";
import { Breadcrumb } from "recur/ui";

const way = ["หน้าแรก", "รูปภาพ", "หน้าร้อน"];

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
      <button className="ui-outline ui-small" disabled={at === 2} onClick={() => setAt(2)}>เข้าไปอีกครั้ง</button>
    </div>
  );
}
