import { useState } from "recur";
import { Dialog } from "recur/ui";

export default function App() {
  const [name, setName] = useState("Coffee with the team");
  const [amount, setAmount] = useState("420.00");
  const [monthly, setMonthly] = useState(true);
  const [open, setOpen] = useState(false);
  return (
    <form
      className="ui-card"
      onSubmit={(e) => { e.preventDefault(); setOpen(true); }}
    >
      <div>
        <h2>New expense</h2>
        <p className="ui-soft">Only what you have paid already.</p>
      </div>
      <div className="ui-field">
        <label htmlFor="name">Name</label>
        <input
          id="name"
          value={name}
          onChange={(e) => setName(e.target.value)}
        />
      </div>
      <div className="ui-field">
        <label htmlFor="amount">Amount</label>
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
        I pay this every month
      </label>
      <div className="ui-row">
        <button type="submit">Save</button>
        <button
          type="button"
          className="ui-plain"
          onClick={() => { setName(""); setAmount(""); }}
        >
          Clear
        </button>
      </div>
      <Dialog open={open} title="Saved" onClose={() => setOpen(false)}>
        <p className="ui-soft">
          {name || "No name"}: {amount || "0.00"}{monthly ? " every month" : ""}
        </p>
        <div className="ui-dialog-end">
          <button
            type="button"
            onClick={() => setOpen(false)}
          >
            Done
          </button>
        </div>
      </Dialog>
    </form>
  );
}
