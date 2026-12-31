import { Table } from "recur/ui";

export default function App() {
  return (
    <Table
      columns={[{ title: "บิล", grow: 2 }, { title: "สถานะ" }, { title: "บาท", end: true }]}
      rows={[
        ["ค่าเช่า", <span className="ui-badge ui-badge-good">จ่ายแล้ว</span>, "8,600"],
        ["ค่าไฟ", <span className="ui-badge ui-badge-warn">ครบกำหนด</span>, "1,240"],
        ["ค่าโทรศัพท์", <span className="ui-badge ui-badge-good">จ่ายแล้ว</span>, "399"],
      ]}
      foot={["รวม", "", "10,239"]}
    />
  );
}
