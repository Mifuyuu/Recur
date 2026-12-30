import "recur/ui.css";

export default function App() {
  return (
    <div className="ui-row">
      <span className="ui-badge">ฉบับร่าง</span>
      <span className="ui-badge ui-badge-good">จ่ายแล้ว</span>
      <span className="ui-badge ui-badge-warn">ครบกำหนดพรุ่งนี้</span>
      <span className="ui-badge ui-badge-bad">เกินกำหนด</span>
    </div>
  );
}
