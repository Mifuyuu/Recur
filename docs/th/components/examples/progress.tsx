import { useState } from "recur";
import { Progress } from "recur/ui";

export default function App() {
  const [done, setDone] = useState(30);
  return (
    <div className="ui-card">
      <div className="ui-field">
        <div className="ui-ends">
          กำลังคัดลอกรูป <span className="ui-soft">{done}%</span>
        </div>
        <Progress label="กำลังคัดลอกรูป" value={done} />
      </div>
      <div className="ui-field">
        กำลังหาเพิ่ม
        <Progress label="กำลังหาเพิ่ม" />
      </div>
      <button className="ui-outline" onClick={() => setDone(done >= 100 ? 0 : done + 10)}>ทำต่อ</button>
    </div>
  );
}
