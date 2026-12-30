import "recur/ui.css";

export default function App() {
  return (
    <div className="ui-field">
      <label className="ui-check">
        <input type="checkbox" defaultChecked disabled />
        เก็บสำเนาไว้ในเครื่องนี้
      </label>
      <label className="ui-check">
        <input type="checkbox" disabled />
        ซิงก์กับโทรศัพท์
      </label>
    </div>
  );
}
