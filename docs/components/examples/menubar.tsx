import { Menubar } from "recur/ui";

export default function App() {
  return (
    <Menubar
      menus={[
        { label: "File", items: [{ label: "New", hint: "Ctrl+N" }, { label: "Open", hint: "Ctrl+O" }, { label: "Quit", line: true }] },
        { label: "Edit", items: [{ label: "Undo", hint: "Ctrl+Z" }, { label: "Redo", hint: "Ctrl+Y" }] },
        { label: "View", items: [{ label: "Side bar", checked: true }, { label: "Status bar", checked: false }] },
      ]}
    />
  );
}
