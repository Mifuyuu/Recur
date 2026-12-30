import "recur/ui.css";

export default function App() {
  return (
    <div className="ui-field">
      <label htmlFor="plan">Plan</label>
      <input id="plan" defaultValue="Free" disabled />
    </div>
  );
}
