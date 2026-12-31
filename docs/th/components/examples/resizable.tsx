import { Resizable } from "recur/ui";

export default function App() {
  return (
    <div style={{ height: 200 }}>
      <Resizable
        start={35}
        first={<p className="ui-page">บันทึก</p>}
        second={<p className="ui-page">เนื้อหาของบันทึก</p>}
      />
    </div>
  );
}
