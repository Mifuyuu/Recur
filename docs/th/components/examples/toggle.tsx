import { useState } from "recur";
import { Toggle } from "recur/ui";

export default function App() {
  const [bold, setBold] = useState(true);
  const [slanted, setSlanted] = useState(false);
  return (
    <div className="ui-row">
      <Toggle on={bold} onChange={setBold} label="ตัวหนา"><b>B</b></Toggle>
      <Toggle on={slanted} onChange={setSlanted} label="ตัวเอียง"><i>I</i></Toggle>
    </div>
  );
}
