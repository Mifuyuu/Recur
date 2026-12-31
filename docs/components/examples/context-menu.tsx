import { ContextMenu } from "recur/ui";

export default function App() {
  return (
    <ContextMenu
      items={[
        { label: "Open" },
        { label: "Copy", hint: "Ctrl+C" },
        { label: "Delete", bad: true, line: true },
      ]}
    >
      <div className="ui-empty">Right-click here</div>
    </ContextMenu>
  );
}
