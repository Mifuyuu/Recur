import { BarChart } from "recur/ui";

export default function App() {
  return (
    <div className="ui-card">
      <div>
        <h3>ใช้จ่ายเดือนนี้</h3>
        <p className="ui-soft">หน่วยเป็นบาท</p>
      </div>
      <BarChart
        across
        label="ใช้จ่ายเดือนนี้"
        labels={["ค่าเช่า", "อาหาร", "เดินทาง", "หนังสือ"]}
        series={[{ name: "บาท", values: [8600, 5400, 3150, 720] }]}
      />
    </div>
  );
}
