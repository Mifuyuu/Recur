import { Table } from "recur/ui";

export default function App() {
  return (
    <Table
      columns={[{ title: "Bill", grow: 2 }, { title: "State" }, { title: "Baht", end: true }]}
      rows={[
        ["Rent", <span className="ui-badge ui-badge-good">Paid</span>, "8,600"],
        ["Power", <span className="ui-badge ui-badge-warn">Due</span>, "1,240"],
        ["Phone", <span className="ui-badge ui-badge-good">Paid</span>, "399"],
      ]}
      foot={["Together", "", "10,239"]}
    />
  );
}
