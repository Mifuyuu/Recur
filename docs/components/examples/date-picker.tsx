import { useState } from "recur";
import { DatePicker } from "recur/ui";

export default function App() {
  const [day, setDay] = useState<Date | null>(null);
  return (
    <div className="ui-field">
      <label>Day of the trip</label>
      <DatePicker
        label="Day of the trip"
        placeholder="Pick a date"
        value={day}
        onChange={setDay}
      />
    </div>
  );
}
