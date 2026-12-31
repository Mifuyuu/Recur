import { BarChart } from "recur/ui";

export default function App() {
  return (
    <div className="ui-card">
      <div>
        <h3>Spent this month</h3>
        <p className="ui-soft">In baht</p>
      </div>
      <BarChart
        across
        label="Spent this month"
        labels={["Rent", "Food", "Travel", "Books"]}
        series={[{ name: "Baht", values: [8600, 5400, 3150, 720] }]}
      />
    </div>
  );
}
