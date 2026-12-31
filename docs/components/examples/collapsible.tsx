import { Collapsible, Item } from "recur/ui";

export default function App() {
  return (
    <div className="ui-field">
      <Item title="notes.txt" />
      <Collapsible title="2 older versions">
        <div className="ui-field">
          <Item title="Yesterday" text="09:41" />
          <Item title="Monday" text="16:20" />
        </div>
      </Collapsible>
    </div>
  );
}
