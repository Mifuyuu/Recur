import { useState } from "recur";
import { BarChart } from "recur/ui";

const months = ["ม.ค.", "ก.พ.", "มี.ค.", "เม.ย.", "พ.ค.", "มิ.ย."];
const years = [
  [{ name: "คอมพิวเตอร์", values: [186, 305, 237, 73, 209, 214] }, { name: "โทรศัพท์", values: [80, 200, 120, 190, 130, 140] }],
  [{ name: "คอมพิวเตอร์", values: [240, 180, 310, 260, 330, 290] }, { name: "โทรศัพท์", values: [150, 170, 210, 240, 190, 260] }],
];

export default function App() {
  const [year, setYear] = useState(0);
  return (
    <div className="ui-card">
      <div className="ui-ends">
        <div>
          <h3>ผู้เข้าชม</h3>
          <p className="ui-soft">มกราคมถึงมิถุนายน</p>
        </div>
        <button className="ui-outline ui-small" onClick={() => setYear(1 - year)}>{year === 0 ? "2025" : "2026"}</button>
      </div>
      <BarChart label="ผู้เข้าชม" labels={months} series={years[year] ?? []} />
    </div>
  );
}
