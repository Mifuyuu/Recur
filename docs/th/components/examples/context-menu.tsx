import { ContextMenu } from "recur/ui";

export default function App() {
  return (
    <ContextMenu
      items={[
        { label: "เปิด" },
        { label: "คัดลอก", hint: "Ctrl+C" },
        { label: "ลบ", bad: true, line: true },
      ]}
    >
      <div className="ui-empty">คลิกขวาตรงนี้</div>
    </ContextMenu>
  );
}
