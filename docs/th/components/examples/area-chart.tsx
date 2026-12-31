import { AreaChart } from "recur/ui";

const months = ["ม.ค.", "ก.พ.", "มี.ค.", "เม.ย.", "พ.ค.", "มิ.ย."];

export default function App() {
  return (
    <div className="ui-card">
      <div>
        <h3>ผู้ฟัง</h3>
        <p className="ui-soft">มกราคมถึงมิถุนายน</p>
      </div>
      <AreaChart
        stacked
        label="ผู้ฟัง"
        labels={months}
        series={[
          { name: "เพลง", values: [1860, 3050, 2370, 1730, 2090, 2840] },
          { name: "รายการพูดคุย", values: [800, 1200, 1500, 1900, 1300, 1700] },
        ]}
      />
    </div>
  );
}
