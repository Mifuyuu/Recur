import { RadarChart } from "recur/ui";

export default function App() {
  return (
    <div className="ui-card">
      <div>
        <h3>จักรยานสองคัน</h3>
        <p className="ui-soft">เต็ม 100</p>
      </div>
      <RadarChart
        label="จักรยานสองคัน"
        labels={["ความเร็ว", "ความสบาย", "น้ำหนัก", "ราคา", "เบรก"]}
        series={[
          { name: "เสือหมอบ", values: [92, 45, 88, 40, 70] },
          { name: "ในเมือง", values: [50, 90, 48, 82, 64] },
        ]}
      />
    </div>
  );
}
