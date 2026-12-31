import { Resizable } from "recur/ui";

export default function App() {
  return (
    <div style={{ height: 200 }}>
      <Resizable
        start={35}
        first={<p className="ui-page">Notes</p>}
        second={<p className="ui-page">What the note says</p>}
      />
    </div>
  );
}
