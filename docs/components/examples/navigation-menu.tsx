import { NavigationMenu } from "recur/ui";

export default function App() {
  return (
    <NavigationMenu
      items={[
        { label: "Home", onSelect: () => {} },
        {
          label: "Tools",
          links: [
            { label: "Notes", text: "Write things down, and find them again.", onSelect: () => {} },
            { label: "Budget", text: "See where the money went.", onSelect: () => {} },
            { label: "Photos", text: "Every trip in one place.", onSelect: () => {} },
            { label: "Calendar", text: "What comes next.", onSelect: () => {} },
          ],
        },
        { label: "Help", onSelect: () => {} },
      ]}
    />
  );
}
