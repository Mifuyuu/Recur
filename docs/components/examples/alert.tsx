import { Alert } from "recur/ui";

export default function App() {
  return (
    <div className="ui-field">
      <Alert title="Everything stays on this computer">Nothing is sent to the internet.</Alert>
      <Alert kind="good" title="The copy is finished" />
      <Alert kind="warn" title="Two days left">Renew before Friday.</Alert>
      <Alert kind="bad" title="Could not save">The disk is full. Delete something and try again.</Alert>
    </div>
  );
}
