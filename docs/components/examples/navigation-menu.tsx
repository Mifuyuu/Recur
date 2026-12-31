import { useState } from "recur";
import { NavigationMenu } from "recur/ui";

export default function App() {
  const [place, setPlace] = useState("Home");
  return (
    <div className="ui-field">
      <NavigationMenu
        items={[
          { label: "Home", onSelect: () => setPlace("Home") },
          {
            label: "Tools",
            links: [
              { label: "Notes", text: "Write things down, and find them again.", onSelect: () => setPlace("Notes") },
              { label: "Budget", text: "See where the money went.", onSelect: () => setPlace("Budget") },
            ],
          },
        ]}
      />
      <p className="ui-soft">You are at {place}</p>
    </div>
  );
}
