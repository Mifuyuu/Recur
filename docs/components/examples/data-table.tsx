import { DataTable } from "recur/ui";

const guests = [
  ["Ann", "Bangkok", "31"],
  ["Bo", "Chiang Mai", "9"],
  ["Cy", "Phuket", "120"],
  ["Dee", "Bangkok", "45"],
  ["Eve", "Krabi", "8"],
  ["Finn", "Hat Yai", "64"],
];

export default function App() {
  return (
    <DataTable
      search="Search guests"
      size={4}
      columns={[{ title: "Name" }, { title: "Town", grow: 2 }, { title: "Nights", number: true, end: true }]}
      rows={guests}
    />
  );
}
