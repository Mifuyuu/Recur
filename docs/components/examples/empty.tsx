import { Empty } from "recur/ui";

export default function App() {
  return (
    <Empty title="No projects yet">
      <p className="ui-soft">A project keeps its files together.</p>
      <button>New project</button>
    </Empty>
  );
}
