import { Toaster, useToast } from "recur/ui";

function Save() {
  const toast = useToast();
  return (
    <button
      onClick={() => toast({
        kind: "good",
        title: "Saved",
        text: "notes.txt is on this computer.",
        action: "Undo",
        onAction: () => toast({ title: "Not saved" }),
      })}
    >
      Save
    </button>
  );
}

export default function App() {
  return <Toaster><Save /></Toaster>;
}
