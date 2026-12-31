import { Accordion } from "recur/ui";

export default function App() {
  return (
    <Accordion
      start={0}
      items={[
        { title: "Where are my files?", body: "On this computer, in the folder of the app." },
        { title: "Does it work without the internet?", body: "Yes. Nothing is sent anywhere." },
        { title: "Can I bring my old notes?", body: "Yes. Open the folder they are in." },
      ]}
    />
  );
}
