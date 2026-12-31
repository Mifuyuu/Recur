import { useState } from "recur";
import { Progress } from "recur/ui";

export default function App() {
  const [done, setDone] = useState(30);
  return (
    <div className="ui-page">
      <Progress label="กำลังคัดลอก" value={done} />
      <Progress label="กำลังหาไฟล์" />
      <div className="ui-row">
        <button className="ui-outline ui-small" onClick={() => setDone(done >= 100 ? 0 : done + 20)}>ทำต่อ</button>
        <span className="ui-soft">{done}%</span>
      </div>
    </div>
  );
}
