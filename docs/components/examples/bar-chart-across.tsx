import { BarChart } from "recur/ui";

export default function App() {
  return (
    <div className="ui-card">
      <BarChart
        across
        label="Spent this month"
        labels={["Rent", "Food", "Travel", "Books"]}
        series={[{ name: "Baht", values: [8600, 5400, 3150, 720] }]}
      />
    </div>
  );
}
