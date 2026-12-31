import { useState } from "recur";
import { AlertDialog } from "recur/ui";

export default function App() {
  const [open, setOpen] = useState(false);
  const [there, setThere] = useState(true);
  return (
    <>
      <button className="ui-outline" disabled={!there} onClick={() => setOpen(true)}>
        {there ? "Delete account" : "Account deleted"}
      </button>
      <AlertDialog
        open={open}
        title="Delete your account?"
        text="Everything in it goes too, and cannot be brought back."
        action="Delete"
        cancel="Keep it"
        bad
        onAction={() => setThere(false)}
        onClose={() => setOpen(false)}
      />
    </>
  );
}
