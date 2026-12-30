import { useState } from "recur";
import "recur/ui.css";

export default function App() {
  const [monthly, setMonthly] = useState(true);
  const [remind, setRemind] = useState(false);
  return (
    <div className="ui-field">
      <label className="ui-check">
        <input
          type="checkbox"
          checked={monthly}
          onChange={(e) => setMonthly(e.target.checked)}
        />
        จ่ายทุกเดือน
      </label>
      <label className="ui-check">
        <input
          type="checkbox"
          checked={remind}
          onChange={(e) => setRemind(e.target.checked)}
        />
        เตือนก่อนหนึ่งวัน
      </label>
    </div>
  );
}
