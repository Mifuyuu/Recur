import { useState } from "recur";
import { Sheet } from "recur/ui";

export default function App() {
  const [open, setOpen] = useState(false);
  return (
    <>
      <button className="ui-outline" onClick={() => setOpen(true)}>Edit profile</button>
      <Sheet open={open} title="Edit profile" onClose={() => setOpen(false)}>
        <label className="ui-field">Name <input defaultValue="Ann Lee" /></label>
        <button onClick={() => setOpen(false)}>Save</button>
      </Sheet>
    </>
  );
}
