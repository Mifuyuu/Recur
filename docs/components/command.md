# Command

Everything an app can do in one list that is found by typing.

<Example name="command" :height="360" :width="420">

<<< ./examples/command.tsx

</Example>

## On top of the page

`CommandDialog` is the same in a dialog. Many programs open it with Ctrl+K.

<Example name="command-dialog" :height="300">

<<< ./examples/command-dialog.tsx

</Example>

| Prop | What it is |
|---|---|
| `items` | The same as in a [Dropdown menu](dropdown-menu.md#entries) |
| `placeholder`, `empty` | The texts of the field, and for when nothing fits |
| `open`, `onClose` | Only for `CommandDialog` |
