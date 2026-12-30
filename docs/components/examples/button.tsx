import "recur/ui.css";

export default function App() {
  return (
    <div className="ui-row">
      <button>Save</button>
      <button className="ui-outline">Edit</button>
      <button className="ui-plain">Cancel</button>
      <button className="ui-bad">Delete</button>
    </div>
  );
}
