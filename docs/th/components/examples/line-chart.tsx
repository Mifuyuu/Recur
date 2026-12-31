import { LineChart } from "recur/ui";

const months = ["ม.ค.", "ก.พ.", "มี.ค.", "เม.ย.", "พ.ค.", "มิ.ย."];

export default function App() {
  return (
    <div className="ui-card">
      <h3>อุณหภูมิในสวน</h3>
      <LineChart
        label="อุณหภูมิในสวน"
        labels={months}
        format={(v) => `${v}°`}
        series={[
          { name: "กลางวัน", values: [31, 33, 35, 36, 34, 33] },
          { name: "กลางคืน", values: [21, 23, 25, 27, 26, 26] },
        ]}
      />
    </div>
  );
}
