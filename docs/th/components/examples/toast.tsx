import { Toaster, useToast } from "recur/ui";

function Save() {
  const toast = useToast();
  return (
    <button
      onClick={() => toast({
        kind: "good",
        title: "บันทึกแล้ว",
        text: "notes.txt อยู่ในเครื่องนี้",
        action: "เลิกทำ",
        onAction: () => toast({ title: "ไม่ได้บันทึก" }),
      })}
    >
      บันทึก
    </button>
  );
}

export default function App() {
  return <Toaster><Save /></Toaster>;
}
