import { useState } from "recur";
import { Drawer } from "recur/ui";

const minus = <svg viewBox="0 0 16 16" width="16" height="16"><path d="M3.5 8h9" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" /></svg>;
const plus = <svg viewBox="0 0 16 16" width="16" height="16"><path d="M3.5 8h9M8 3.5v9" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" /></svg>;

export default function App() {
  const [open, setOpen] = useState(false);
  const [steps, setSteps] = useState(6000);
  return (
    <>
      <button className="ui-outline" onClick={() => setOpen(true)}>จำนวนก้าวต่อวัน: {steps}</button>
      <Drawer open={open} title="จำนวนก้าวต่อวัน" onClose={() => setOpen(false)}>
        <div className="ui-ends">
          <button className="ui-outline ui-round" aria-label="ลด" disabled={steps <= 500} onClick={() => setSteps(steps - 500)}>{minus}</button>
          <h1>{steps}</h1>
          <button className="ui-outline ui-round" aria-label="เพิ่ม" onClick={() => setSteps(steps + 500)}>{plus}</button>
        </div>
        <button onClick={() => setOpen(false)}>เสร็จ</button>
      </Drawer>
    </>
  );
}
