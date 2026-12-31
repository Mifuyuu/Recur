import { useState } from "recur";
import { Calendar } from "recur/ui";

export default function App() {
  const [day, setDay] = useState<Date | null>(new Date());
  return (
    <div className="ui-card">
      <Calendar value={day} onChange={setDay} />
    </div>
  );
}
