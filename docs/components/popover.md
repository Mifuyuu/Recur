# Popover

A small panel beside a button, for a few fields or a longer explanation.

<Example name="popover" :height="220" top>

<<< ./examples/popover.tsx

</Example>

| Prop | What it is |
|---|---|
| `trigger` | What is on the button |
| `label` | What it is, for screen readers |
| `look` | The button: `outline`, `plain` or `main` |

- It opens above the button where there is more room, and Esc or a click beside it closes it.
