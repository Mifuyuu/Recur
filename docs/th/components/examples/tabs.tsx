import { Tabs } from "recur/ui";

export default function App() {
  return (
    <Tabs
      tabs={[
        {
          title: "บัญชี",
          body: <label className="ui-field">ชื่อ <input defaultValue="Ann Lee" /></label>,
        },
        {
          title: "รหัสผ่าน",
          body: <label className="ui-field">รหัสผ่านใหม่ <input type="password" /></label>,
        },
      ]}
    />
  );
}
