# Navigation menu

The main places of an app. An entry with `links` opens a panel with a few words about each.

<Example name="navigation-menu" :height="230" :width="470" top>

<<< ./examples/navigation-menu.tsx

</Example>

| Prop | What it is |
|---|---|
| `label`, `onSelect` | What it says, and what it does |
| `links` | Opens a panel instead. Each has `label`, `text` and `onSelect` |
