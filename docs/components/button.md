# Button

A plain `<button>` is the main button. Use one on a screen, for what people came to do, and give the others a quieter class.

<Example name="button">

<<< ./examples/button.tsx

</Example>

| Class | When to use it |
|---|---|
| none | The main action |
| `ui-outline` | Other actions |
| `ui-plain` | Cancel, close and the like |
| `ui-bad` | Deletes something, or cannot be undone. It turns dark under the mouse |
| `ui-link` | A few words within a text |

## Small

Add `ui-small` to any of them, for buttons in rows and toolbars.

<Example name="button-small">

<<< ./examples/button-small.tsx

</Example>

## With an icon

Put an `<svg>` before the text. `currentColor` gives it the color of the text. See [svg icons](../guide/icons.md).

<Example name="button-icon">

<<< ./examples/button-icon.tsx

</Example>

## Disabled

<Example name="button-disabled">

<<< ./examples/button-disabled.tsx

</Example>

- Inside a `<form>`, a button without `type` sends the form. Give the others `type="button"`.
- Enter and Space press a button, and Tab goes from one to the next.
- A button with only an icon needs an `aria-label` that says what it does.
