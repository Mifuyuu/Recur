import { Resizable } from "recur/ui";

export default function App() {
  return (
    <div style={{ height: 200 }}>
      <Resizable
        start={35}
        first={
          <div className="ui-page">
            <h3>Notes</h3>
            <p>Shopping</p>
            <p className="ui-soft">Trip to Krabi</p>
          </div>
        }
        second={
          <div className="ui-page">
            <h3>Shopping</h3>
            <p className="ui-soft">Rice, eggs and coffee.</p>
          </div>
        }
      />
    </div>
  );
}
