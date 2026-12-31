import { BarChart } from "recur/ui";

const months = ["ม.ค.", "ก.พ.", "มี.ค.", "เม.ย.", "พ.ค.", "มิ.ย."];

export default function App() {
  return (
    <div className="ui-card">
      <div>
        <h3>พลังงาน</h3>
        <p className="ui-soft">มาจากไหนบ้าง</p>
      </div>
      <BarChart
        stacked
        label="พลังงาน"
        labels={months}
        format={(v) => `${v} kWh`}
        series={[
          { name: "แสงอาทิตย์", values: [42, 55, 71, 80, 76, 60] },
          { name: "ลม", values: [30, 28, 25, 18, 20, 34] },
          { name: "การไฟฟ้า", values: [38, 30, 16, 12, 14, 22] },
        ]}
      />
    </div>
  );
}
