import { useState } from "recur";
import { Dialog } from "recur/ui";

export default function App() {
  const [name, setName] = useState("ค่ากาแฟกับทีม");
  const [amount, setAmount] = useState("420.00");
  const [monthly, setMonthly] = useState(true);
  const [open, setOpen] = useState(false);
  return (
    <form
      className="ui-card"
      onSubmit={(e) => { e.preventDefault(); setOpen(true); }}
    >
      <div>
        <h2>รายจ่ายใหม่</h2>
        <p className="ui-soft">บันทึกเฉพาะที่จ่ายไปแล้ว</p>
      </div>
      <div className="ui-field">
        <label htmlFor="name">ชื่อรายการ</label>
        <input
          id="name"
          value={name}
          onChange={(e) => setName(e.target.value)}
        />
      </div>
      <div className="ui-field">
        <label htmlFor="amount">จำนวนเงิน</label>
        <input
          id="amount"
          value={amount}
          onChange={(e) => setAmount(e.target.value)}
        />
      </div>
      <label className="ui-check">
        <input
          type="checkbox"
          checked={monthly}
          onChange={(e) => setMonthly(e.target.checked)}
        />
        จ่ายทุกเดือน
      </label>
      <div className="ui-row">
        <button type="submit">บันทึก</button>
        <button
          type="button"
          className="ui-plain"
          onClick={() => { setName(""); setAmount(""); }}
        >
          ล้าง
        </button>
      </div>
      <Dialog
        open={open}
        title="บันทึกแล้ว"
        onClose={() => setOpen(false)}
      >
        <p className="ui-soft">
          {name || "ไม่มีชื่อ"}: {amount || "0.00"}{monthly ? " ทุกเดือน" : ""}
        </p>
        <div className="ui-dialog-end">
          <button
            type="button"
            onClick={() => setOpen(false)}
          >
            เสร็จ
          </button>
        </div>
      </Dialog>
    </form>
  );
}
