import { useState } from "recur";
import { BarChart } from "recur/ui";

const months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
const years = [
  [{ name: "Desktop", values: [186, 305, 237, 73, 209, 214] }, { name: "Phone", values: [80, 200, 120, 190, 130, 140] }],
  [{ name: "Desktop", values: [240, 180, 310, 260, 330, 290] }, { name: "Phone", values: [150, 170, 210, 240, 190, 260] }],
];

export default function App() {
  const [year, setYear] = useState(0);
  return (
    <div className="ui-card">
      <div className="ui-ends">
        <div>
          <h3>Visitors</h3>
          <p className="ui-soft">January to June</p>
        </div>
        <button className="ui-outline ui-small" onClick={() => setYear(1 - year)}>{year === 0 ? "2025" : "2026"}</button>
      </div>
      <BarChart label="Visitors" labels={months} series={years[year] ?? []} />
    </div>
  );
}
