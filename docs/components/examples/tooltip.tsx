import { Tooltip } from "recur/ui";

export default function App() {
  return (
    <Tooltip text="Adds it to your library">
      <button className="ui-outline">Add</button>
    </Tooltip>
  );
}
