import { useState } from "recur";
import { Drawer } from "recur/ui";

export default function App() {
  const [open, setOpen] = useState(false);
  const [steps, setSteps] = useState(6000);
  return (
    <>
      <button className="ui-outline" onClick={() => setOpen(true)}>จำนวนก้าวต่อวัน: {steps}</button>
      <Drawer open={open} title="จำนวนก้าวต่อวัน" onClose={() => setOpen(false)}>
        <div className="ui-row">
          <button className="ui-outline" onClick={() => setSteps(steps - 500)}>-</button>
          <h1>{steps}</h1>
          <button className="ui-outline" onClick={() => setSteps(steps + 500)}>+</button>
        </div>
        <button onClick={() => setOpen(false)}>เสร็จ</button>
      </Drawer>
    </>
  );
}
