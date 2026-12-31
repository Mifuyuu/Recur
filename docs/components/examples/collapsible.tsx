import { Collapsible, Item } from "recur/ui";

export default function App() {
  return (
    <Collapsible title="3 versions of notes.txt" start>
      <div className="ui-field">
        <Item title="Today" text="10:05" />
        <Item title="Yesterday" text="09:41" />
        <Item title="Monday" text="16:20" />
      </div>
    </Collapsible>
  );
}
