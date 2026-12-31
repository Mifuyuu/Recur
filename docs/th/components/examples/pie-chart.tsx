import { PieChart } from "recur/ui";

export default function App() {
  return (
    <div className="ui-card">
      <div>
        <h3>เวลาหมดไปกับอะไร</h3>
        <p className="ui-soft">สัปดาห์นี้</p>
      </div>
      <PieChart
        label="เวลาหมดไปกับอะไร"
        title="40"
        text="ชั่วโมง"
        parts={[
          { name: "วาดภาพ", value: 14 },
          { name: "ประชุม", value: 9 },
          { name: "อีเมล", value: 7 },
          { name: "อ่านหนังสือ", value: 6 },
          { name: "อื่น ๆ", value: 4 },
        ]}
      />
    </div>
  );
}
