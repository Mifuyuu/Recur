# Dialog

A dialog asks something on top of the page, and the page waits. Your app decides when it is open.

<Example name="dialog" :height="300">

<<< ./examples/dialog.tsx

</Example>

| Prop | What it is |
|---|---|
| `open` | Whether it can be seen |
| `title` | The question or the task, in a few words |
| `onClose` | Runs on Esc and on a click beside the dialog. Set `open` to `false` here |
| `children` | What is in it. Put the buttons in a `<div className="ui-dialog-end">` |

## With a form

<Example name="dialog-form" :height="320">

<<< ./examples/dialog-form.tsx

</Example>

- Tab stays inside the dialog, and the page behind it does not scroll.
- Say what the button does, as in "Delete". "OK" makes people read the question again.
- What is in the dialog is made anew every time it opens. Keep what people typed in a `useState` outside of it, as above.
- When it closes, the keyboard goes back to the button that opened it.
- To ask before something that cannot be undone, use an [Alert dialog](alert-dialog.md).
