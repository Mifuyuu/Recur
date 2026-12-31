import { Tabs } from "recur/ui";

export default function App() {
  return (
    <Tabs
      tabs={[
        {
          title: "Account",
          body: <label className="ui-field">Name <input defaultValue="Ann Lee" /></label>,
        },
        {
          title: "Password",
          body: <label className="ui-field">New password <input type="password" /></label>,
        },
      ]}
    />
  );
}
