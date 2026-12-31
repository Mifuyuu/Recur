import { BarChart } from "recur/ui";

const months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];

export default function App() {
  return (
    <div className="ui-card">
      <div>
        <h3>Energy</h3>
        <p className="ui-soft">Where it came from</p>
      </div>
      <BarChart
        stacked
        label="Energy"
        labels={months}
        format={(v) => `${v} kWh`}
        series={[
          { name: "Sun", values: [42, 55, 71, 80, 76, 60] },
          { name: "Wind", values: [30, 28, 25, 18, 20, 34] },
          { name: "Grid", values: [38, 30, 16, 12, 14, 22] },
        ]}
      />
    </div>
  );
}
