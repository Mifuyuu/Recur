import { Collapsible, Item } from "recur/ui";

export default function App() {
  return (
    <div className="ui-field">
      <Item title="notes.txt" />
      <Collapsible title="เวอร์ชันเก่า 2 อัน">
        <div className="ui-field">
          <Item title="เมื่อวาน" text="09:41" />
          <Item title="วันจันทร์" text="16:20" />
        </div>
      </Collapsible>
    </div>
  );
}
