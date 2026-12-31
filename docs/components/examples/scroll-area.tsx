import "recur/ui.css";

const versions = Array.from({ length: 30 }, (_, i) => `v1.${30 - i}`);

export default function App() {
  return (
    <div className="ui-scroll" style={{ height: 220 }}>
      <div className="ui-field">
        <h3>Versions</h3>
        {versions.map((v) => <div key={v} className="ui-field"><p>{v}</p><hr /></div>)}
      </div>
    </div>
  );
}
