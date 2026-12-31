# Sidebar

The places of an app, down its side. `small` leaves only the icons.

<Example name="sidebar" :height="384" :width="520">

<<< ./examples/sidebar.tsx

</Example>

| Prop | What it is |
|---|---|
| `items` | Each has `value` and `label`, and can have `icon`, `group` and `badge` |
| `value`, `onChange` | Where people are, and where they want to go |
| `head`, `foot` | What is above and below the list |
| `small` | Only the icons |

- Put it and the page into a `<div className="ui-beside">`. In an app, give that the height of the window: `style={{ height: "100vh" }}`.
