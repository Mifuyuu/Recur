import { useState } from "recur";
import { DatePicker } from "recur/ui";

export default function App() {
  const [day, setDay] = useState<Date | null>(null);
  return (
    <div className="ui-field">
      <label>วันเดินทาง</label>
      <DatePicker
        label="วันเดินทาง"
        placeholder="เลือกวัน"
        value={day}
        onChange={setDay}
        format={(d) => `${d.getDate()}/${d.getMonth() + 1}/${d.getFullYear()}`}
      />
    </div>
  );
}
