import { useState } from "recur";
import { Dialog } from "recur/ui";
import "./tailwind.css";
import { Real } from "./Real";

export default function App() {
  const [open, setOpen] = useState(false);
  return (
    <div>
      <div className="layer-box">layer</div>
      <div className="unlayered-box">unlayered</div>
      <div className="bg-sky-500 hover:bg-emerald-500 px-4 py-2 rounded-full border w-20 h-10">sky</div>
      <div className="bg-sky-500/50 w-20 h-10">mix</div>
      <div className="supports-ok">sup</div>
      <p className="nested-layer">inner</p>
      <Real />
      <Dialog open={open} title="Info" onClose={() => setOpen(false)}>
        <p>hello</p>
      </Dialog>
    </div>
  );
}
