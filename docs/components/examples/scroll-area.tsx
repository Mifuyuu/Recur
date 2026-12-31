import "recur/ui.css";

const versions = Array.from({ length: 30 }, (_, i) => `v1.${30 - i}`);

export default function App() {
  return (
    <div className="ui-scroll" style={{ height: 180 }}>
      {versions.map((v) => <p key={v} className="ui-rows-title">{v}</p>)}
    </div>
  );
}
