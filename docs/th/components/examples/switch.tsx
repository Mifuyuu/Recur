import { useState } from "recur";
import { Switch } from "recur/ui";

export default function App() {
  const [sound, setSound] = useState(true);
  const [mail, setMail] = useState(false);
  return (
    <div className="ui-field">
      <Switch checked={sound} onChange={setSound}>เสียง</Switch>
      <Switch checked={mail} onChange={setMail}>ส่งอีเมลหาฉัน</Switch>
      <Switch checked={false} onChange={() => {}} disabled>เครื่องนี้ใช้ไม่ได้</Switch>
    </div>
  );
}
