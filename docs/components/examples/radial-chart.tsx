import { useState } from "recur";
import { RadialChart } from "recur/ui";

export default function App() {
  const [walked, setWalked] = useState(62);
  return (
    <div className="ui-card">
      <div className="ui-ends">
        <div>
          <h3>Today</h3>
          <p className="ui-soft">How much of each goal is done</p>
        </div>
        <button className="ui-outline ui-small" onClick={() => setWalked(walked >= 100 ? 10 : Math.min(100, walked + 15))}>Walk</button>
      </div>
      <RadialChart
        label="Today"
        most={100}
        title={`${walked}%`}
        text="walked"
        format={(v) => `${v}%`}
        parts={[
          { name: "Walking", value: walked },
          { name: "Water", value: 75 },
          { name: "Sleep", value: 48 },
        ]}
      />
    </div>
  );
}
