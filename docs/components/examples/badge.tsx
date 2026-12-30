import "recur/ui.css";

export default function App() {
  return (
    <div className="ui-row">
      <span className="ui-badge">Draft</span>
      <span className="ui-badge ui-badge-good">Paid</span>
      <span className="ui-badge ui-badge-warn">Due tomorrow</span>
      <span className="ui-badge ui-badge-bad">Late</span>
    </div>
  );
}
