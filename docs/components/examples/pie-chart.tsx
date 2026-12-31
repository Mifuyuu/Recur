import { PieChart } from "recur/ui";

export default function App() {
  return (
    <div className="ui-card">
      <PieChart
        label="Where the time went"
        title="40"
        text="hours"
        parts={[
          { name: "Drawing", value: 14 },
          { name: "Meetings", value: 9 },
          { name: "Mail", value: 7 },
          { name: "Reading", value: 6 },
          { name: "Other", value: 4 },
        ]}
      />
    </div>
  );
}
