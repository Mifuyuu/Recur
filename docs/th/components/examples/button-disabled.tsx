import "recur/ui.css";

export default function App() {
  return (
    <div className="ui-row">
      <button disabled>บันทึก</button>
      <button className="ui-outline" disabled>แก้ไข</button>
      <button className="ui-plain" disabled>ยกเลิก</button>
      <button className="ui-bad" disabled>ลบ</button>
    </div>
  );
}
