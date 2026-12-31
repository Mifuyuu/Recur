import { useState } from "recur";
import { Accordion, AlertDialog, BarChart, Calendar, Combobox, DataTable, DropdownMenu, InputOTP, NavigationMenu, PieChart, Select, Switch, Tabs, Toaster, useToast } from "recur/ui";

const fruit = [
  { value: "a", label: "Apple" },
  { value: "b", label: "Banana" },
  { value: "c", label: "Cherry", disabled: true },
  { value: "m", label: "Mango" },
];
const guests = [["Ann", "Bangkok", "31"], ["Bo", "Krabi", "9"], ["Cy", "Phuket", "120"], ["Dee", "Bangkok", "45"]];

function Save() {
  const toast = useToast();
  return <button onClick={() => toast({ title: "Saved", action: "Undo", onAction: () => toast({ title: "Undone" }) })}>Save</button>;
}

function Charts() {
  const [more, setMore] = useState(false);
  return (
    <div className="ui-field">
      <button onClick={() => setMore(!more)}>Change</button>
      <BarChart numbers label="Visits" labels={["Jan", "Feb"]} series={[{ name: "Web", values: more ? [47, 11] : [23, 11] }]} />
      <PieChart label="Time" parts={[{ name: "Work", value: 3 }, { name: "Rest", value: 1 }]} />
    </div>
  );
}

export default function App() {
  const [last, setLast] = useState("nothing");
  const [one, setOne] = useState("b");
  const [town, setTown] = useState("");
  const [ask, setAsk] = useState(false);
  const [loud, setLoud] = useState(true);
  const [day, setDay] = useState<Date | null>(new Date(2026, 0, 30));
  const [code, setCode] = useState("");
  return (
    <Toaster>
      <div className="ui-page">
        <p>Last: {last}</p>
        <div className="ui-row">
          <DropdownMenu
            trigger="Options"
            label="Options"
            items={[
              { label: "Rename", onSelect: () => setLast("rename") },
              { label: "Locked", disabled: true },
              { label: "Loud", checked: loud, onSelect: () => setLoud(!loud) },
            ]}
          />
          <button onClick={() => setAsk(true)}>Ask</button>
          <Save />
          <Switch checked={loud} onChange={setLoud}>Sounds</Switch>
          <NavigationMenu items={[{ label: "Places", links: [{ label: "Notes", onSelect: () => setLast("notes") }, { label: "Budget", onSelect: () => setLast("budget") }] }]} />
        </div>
        <Select label="Fruit" value={one} options={fruit} onChange={setOne} />
        <Combobox label="Town" value={town} options={["Bangkok", "Krabi", "Phuket"].map((t) => ({ value: t, label: t }))} onChange={setTown} />
        <Tabs
          tabs={[
            { title: "Day", body: <><p>{day ? `${day.getDate()}.${day.getMonth() + 1}.` : "-"}</p><Calendar value={day} onChange={setDay} /></> },
            { title: "Code", body: <><p>Code: {code}</p><InputOTP label="Digits" length={4} value={code} onChange={setCode} /></> },
            { title: "Table", body: <DataTable search="Search" size={3} columns={[{ title: "Name" }, { title: "Town" }, { title: "Nights", number: true, end: true }]} rows={guests} onSelect={(n) => setLast(`row ${n}`)} /> },
            { title: "Charts", body: <Charts /> },
            { title: "Help", body: <Accordion items={[{ title: "Where?", body: "Here." }, { title: "When?", body: "Now." }]} /> },
          ]}
        />
        <AlertDialog open={ask} title="Sure?" text="It cannot come back." action="Delete" bad onAction={() => setLast("deleted")} onClose={() => setAsk(false)} />
      </div>
    </Toaster>
  );
}
