import { useState } from "recur";
import { Dialog } from "recur/ui";

export default function App() {
  const [open, setOpen] = useState(false);
  const close = () => setOpen(false);
  return (
    <>
      <button
        className="ui-outline"
        onClick={() => setOpen(true)}
      >
        ลบทั้งหมด
      </button>
      <Dialog open={open} title="ลบทั้ง 12 รายการ?" onClose={close}>
        <p className="ui-soft">ลบแล้วกู้คืนไม่ได้</p>
        <div className="ui-dialog-end">
          <button className="ui-outline" onClick={close}>ยกเลิก</button>
          <button className="ui-bad" onClick={close}>ลบ</button>
        </div>
      </Dialog>
    </>
  );
}
