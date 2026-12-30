import "recur/ui.css";

export default function App() {
  return (
    <div className="ui-field">
      <label className="ui-check">
        <input type="checkbox" defaultChecked disabled />
        Keep a copy on this computer
      </label>
      <label className="ui-check">
        <input type="checkbox" disabled />
        Sync with my phone
      </label>
    </div>
  );
}
