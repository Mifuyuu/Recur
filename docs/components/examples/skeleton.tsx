import "recur/ui.css";

export default function App() {
  return (
    <div className="ui-row">
      <div className="ui-skeleton ui-round" style={{ height: 34 }} />
      <div className="ui-field">
        <div className="ui-skeleton" style={{ width: 220, height: 14 }} />
        <div className="ui-skeleton" style={{ width: 160, height: 14 }} />
      </div>
    </div>
  );
}
