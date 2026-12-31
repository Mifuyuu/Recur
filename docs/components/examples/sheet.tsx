import { useState } from "recur";
import { Sheet } from "recur/ui";

export default function App() {
  const [open, setOpen] = useState(false);
  return (
    <>
      <button className="ui-outline" onClick={() => setOpen(true)}>Edit profile</button>
      <Sheet open={open} title="Edit profile" onClose={() => setOpen(false)}>
        <p className="ui-soft">This is what other people see.</p>
        <label className="ui-field">Name <input defaultValue="Ann Lee" /></label>
        <label className="ui-field">Email <input defaultValue="ann@example.com" /></label>
        <button onClick={() => setOpen(false)}>Save</button>
      </Sheet>
    </>
  );
}
