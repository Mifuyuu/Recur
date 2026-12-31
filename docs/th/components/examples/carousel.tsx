import { Carousel } from "recur/ui";

const tips = ["ลากไฟล์มาวางบนหน้าต่างเพื่อเปิด", "กด Ctrl+K เพื่อค้นหา", "คลิกขวาที่บันทึกเพื่อดูเพิ่ม"];

export default function App() {
  return (
    <Carousel
      label="เคล็ดลับ"
      slides={tips.map((t, i) => (
        <div key={i} className="ui-card">
          <div>
            <h3>เคล็ดลับที่ {i + 1}</h3>
            <p className="ui-soft">{t}</p>
          </div>
        </div>
      ))}
    />
  );
}
