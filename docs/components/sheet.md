# Sheet

A panel at the side, for settings or details that need more room than a [Dialog](dialog.md).

<Example name="sheet" :height="360">

<<< ./examples/sheet.tsx

</Example>

| Prop | What it is |
|---|---|
| `open`, `onClose` | Whether it can be seen, and where to set that to `false` |
| `title` | What is in it |
| `side` | `right`, `left`, `top` or `bottom`. `right` if left out |
