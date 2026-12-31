# Dropdown menu

A button with a list of things to do.

<Example name="dropdown-menu" :height="290" top>

<<< ./examples/dropdown-menu.tsx

</Example>

| Prop | What it is |
|---|---|
| `trigger` | What is on the button |
| `label` | What the menu is for, for screen readers |
| `look` | The button: `outline`, `plain` or `main` |
| `items` | What is in it, see below |

## Entries {#entries}

| Prop | What it is |
|---|---|
| `label`, `onSelect` | What it says, and what it does |
| `hint` | Quiet text at its end, such as the keys for it |
| `icon` | Before the text |
| `group` | A heading above the first of each group |
| `line` | A line above it |
| `checked` | A tick before it, or room for one |
| `bad`, `disabled` | Red, and cannot be chosen |

- Arrow keys move, Enter chooses, and Esc closes the menu.
- `hint` only shows the keys. Your app has to listen for them itself.
- **Not yet:** menus inside menus.
