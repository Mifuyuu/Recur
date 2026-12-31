import { useState } from "recur";
import { Switch } from "recur/ui";

export default function App() {
  const [sound, setSound] = useState(true);
  const [mail, setMail] = useState(false);
  return (
    <div className="ui-field">
      <Switch checked={sound} onChange={setSound}>Sounds</Switch>
      <Switch checked={mail} onChange={setMail}>Send me mail</Switch>
      <Switch checked={false} onChange={() => {}} disabled>Not on this computer</Switch>
    </div>
  );
}
