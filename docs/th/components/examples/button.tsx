import "recur/ui.css";

export default function App() {
  return (
    <div className="ui-row">
      <button>บันทึก</button>
      <button className="ui-outline">แก้ไข</button>
      <button className="ui-plain">ยกเลิก</button>
      <button className="ui-bad">ลบ</button>
    </div>
  );
}
