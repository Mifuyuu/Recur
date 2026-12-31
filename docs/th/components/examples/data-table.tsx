import { DataTable } from "recur/ui";

const guests = [
  ["Ann", "กรุงเทพฯ", "31"],
  ["Bo", "เชียงใหม่", "9"],
  ["Cy", "ภูเก็ต", "120"],
  ["Dee", "กรุงเทพฯ", "45"],
  ["Eve", "กระบี่", "8"],
  ["Finn", "หาดใหญ่", "64"],
];

export default function App() {
  return (
    <DataTable
      search="ค้นหาแขก"
      previous="ก่อนหน้า"
      next="ถัดไป"
      size={4}
      columns={[{ title: "ชื่อ" }, { title: "เมือง", grow: 2 }, { title: "คืน", number: true, end: true }]}
      rows={guests}
    />
  );
}
