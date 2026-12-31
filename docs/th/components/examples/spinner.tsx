import { useState } from "recur";
import { Spinner } from "recur/ui";

export default function App() {
  const [busy, setBusy] = useState(false);
  const save = () => {
    setBusy(true);
    setTimeout(() => setBusy(false), 2000);
  };
  return (
    <div className="ui-row">
      <Spinner /> กำลังหาไฟล์
      <span className="ui-upright" />
      <button disabled={busy} onClick={save}>
        {busy && <Spinner />}
        {busy ? "กำลังบันทึก" : "บันทึก"}
      </button>
    </div>
  );
}
