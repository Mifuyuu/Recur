# Toggle and Toggle group

A button that stays down while something is on, as in the toolbar of an editor.

<Example name="toggle">

<<< ./examples/toggle.tsx

</Example>

| Prop | What it is |
|---|---|
| `on`, `onChange` | Whether it is down, and what to do when it changes |
| `label` | What it does, for screen readers |

## One of several {#one-of-several}

<Example name="toggle-group">

<<< ./examples/toggle-group.tsx

</Example>

| Prop | What it is |
|---|---|
| `value`, `onChange` | The one that is down |
| `options` | `value`, `label` and, if you like, an `icon` shown in its place |
| `label` | What they are for |
