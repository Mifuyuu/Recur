import "recur/ui.css";

export default function App() {
  return (
    <section className="ui-card">
      <h2>This month</h2>
      <div className="ui-ends">
        <span>Rent</span>
        <span className="ui-badge ui-badge-good">Paid</span>
      </div>
      <hr />
      <div className="ui-ends">
        <span>Internet</span>
        <span className="ui-badge ui-badge-warn">Due tomorrow</span>
      </div>
      <hr />
      <div className="ui-ends">
        <span>Credit card</span>
        <span className="ui-badge ui-badge-bad">Late</span>
      </div>
    </section>
  );
}
