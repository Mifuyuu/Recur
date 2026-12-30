import "recur/ui.css";

export default function App() {
  return (
    <div className="ui-row">
      <button disabled>Save</button>
      <button className="ui-outline" disabled>Edit</button>
      <button className="ui-plain" disabled>Cancel</button>
      <button className="ui-bad" disabled>Delete</button>
    </div>
  );
}
