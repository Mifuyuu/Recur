import { useState } from "recur";
import { Calendar } from "recur/ui";

const thai = {
  months: ["มกราคม", "กุมภาพันธ์", "มีนาคม", "เมษายน", "พฤษภาคม", "มิถุนายน", "กรกฎาคม", "สิงหาคม", "กันยายน", "ตุลาคม", "พฤศจิกายน", "ธันวาคม"],
  days: ["อา", "จ", "อ", "พ", "พฤ", "ศ", "ส"],
};

export default function App() {
  const [day, setDay] = useState<Date | null>(new Date());
  return (
    <div className="ui-card">
      <Calendar value={day} onChange={setDay} names={thai} />
    </div>
  );
}
