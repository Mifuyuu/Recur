import { useState } from "recur";
import { RadialChart } from "recur/ui";

export default function App() {
  const [walked, setWalked] = useState(62);
  return (
    <div className="ui-card">
      <RadialChart
        label="วันนี้"
        most={100}
        title={`${walked}%`}
        text="เดินแล้ว"
        format={(v) => `${v}%`}
        parts={[
          { name: "เดิน", value: walked },
          { name: "ดื่มน้ำ", value: 75 },
          { name: "นอน", value: 48 },
        ]}
      />
      <button className="ui-outline" onClick={() => setWalked(walked >= 100 ? 10 : Math.min(100, walked + 15))}>เดินอีกหน่อย</button>
    </div>
  );
}
