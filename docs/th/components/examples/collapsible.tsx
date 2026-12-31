import { Collapsible, Item } from "recur/ui";

export default function App() {
  return (
    <Collapsible title="notes.txt มี 3 เวอร์ชัน" start>
      <div className="ui-field">
        <Item title="วันนี้" text="10:05" />
        <Item title="เมื่อวาน" text="09:41" />
        <Item title="วันจันทร์" text="16:20" />
      </div>
    </Collapsible>
  );
}
