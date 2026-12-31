# Alert dialog

Asks before something important. People have to answer, so a click beside it does not close it.

<Example name="alert-dialog" :height="300">

<<< ./examples/alert-dialog.tsx

</Example>

| Prop | What it is |
|---|---|
| `open`, `onClose` | Whether it can be seen, and where to set that to `false` |
| `title`, `text` | The question, and what happens then |
| `action`, `onAction` | The button that does it, and what it does |
| `cancel` | The other button. `Cancel` if left out |
| `bad` | For an answer that deletes something. Adds a warning sign before the title |
