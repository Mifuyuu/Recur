import { Alert } from "recur/ui";

export default function App() {
  return (
    <div className="ui-field">
      <Alert title="ทุกอย่างอยู่ในเครื่องนี้">ไม่มีอะไรส่งออกไปอินเทอร์เน็ต</Alert>
      <Alert kind="good" title="สำรองข้อมูลเสร็จแล้ว" />
      <Alert kind="warn" title="เหลืออีกสองวัน">ต่ออายุก่อนวันศุกร์</Alert>
      <Alert kind="bad" title="บันทึกไม่ได้">ดิสก์เต็ม ลบบางอย่างแล้วลองใหม่</Alert>
    </div>
  );
}
