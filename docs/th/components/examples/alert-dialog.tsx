import { useState } from "recur";
import { AlertDialog } from "recur/ui";

export default function App() {
  const [open, setOpen] = useState(false);
  const [there, setThere] = useState(true);
  return (
    <>
      <button className="ui-outline" disabled={!there} onClick={() => setOpen(true)}>
        {there ? "ลบบัญชี" : "ลบบัญชีแล้ว"}
      </button>
      <AlertDialog
        open={open}
        title="ลบบัญชีของคุณ?"
        text="ทุกอย่างในบัญชีจะหายไปด้วย และเอากลับมาไม่ได้"
        action="ลบ"
        cancel="เก็บไว้"
        bad
        onAction={() => setThere(false)}
        onClose={() => setOpen(false)}
      />
    </>
  );
}
