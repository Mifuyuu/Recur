import { useState } from "recur";
import { Progress } from "recur/ui";

export default function App() {
  const [done, setDone] = useState(30);
  return (
    <div className="ui-card">
      <div className="ui-field">
        <div className="ui-ends">
          Copying photos <span className="ui-soft">{done}%</span>
        </div>
        <Progress label="Copying photos" value={done} />
      </div>
      <div className="ui-field">
        Looking for more
        <Progress label="Looking for more" />
      </div>
      <button className="ui-outline" onClick={() => setDone(done >= 100 ? 0 : done + 10)}>Go on</button>
    </div>
  );
}
