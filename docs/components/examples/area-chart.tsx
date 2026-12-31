import { AreaChart } from "recur/ui";

const months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];

export default function App() {
  return (
    <div className="ui-card">
      <h3>Listeners</h3>
      <AreaChart
        stacked
        label="Listeners"
        labels={months}
        series={[
          { name: "Music", values: [1860, 3050, 2370, 1730, 2090, 2840] },
          { name: "Talks", values: [800, 1200, 1500, 1900, 1300, 1700] },
        ]}
      />
    </div>
  );
}
