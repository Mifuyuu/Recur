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
        I pay this every month
      </label>
      <label className="ui-check">
        <input
          type="checkbox"
          checked={remind}
          onChange={(e) => setRemind(e.target.checked)}
        />
        Remind me the day before
      </label>
    </div>
  );
}
