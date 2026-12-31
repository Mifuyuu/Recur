import { LineChart } from "recur/ui";

const months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];

export default function App() {
  return (
    <div className="ui-card">
      <div>
        <h3>Warmth in the garden</h3>
        <p className="ui-soft">Average of each month</p>
      </div>
      <LineChart
        label="Warmth in the garden"
        labels={months}
        format={(v) => `${v}°`}
        series={[
          { name: "Day", values: [31, 33, 35, 36, 34, 33] },
          { name: "Night", values: [21, 23, 25, 27, 26, 26] },
        ]}
      />
    </div>
  );
}
