import { RadarChart } from "recur/ui";

export default function App() {
  return (
    <div className="ui-card">
      <div>
        <h3>Two bicycles</h3>
        <p className="ui-soft">Out of 100</p>
      </div>
      <RadarChart
        label="Two bicycles"
        labels={["Speed", "Comfort", "Weight", "Price", "Brakes"]}
        series={[
          { name: "Road", values: [92, 45, 88, 40, 70] },
          { name: "Town", values: [50, 90, 48, 82, 64] },
        ]}
      />
    </div>
  );
}
