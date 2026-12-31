# Select

For one of a few. For more than about fifteen, use a [Combobox](combobox.md), where people can type.

<Example name="select" :height="290" :width="240" top>

<<< ./examples/select.tsx

</Example>

| Prop | What it is |
|---|---|
| `value` | The `value` of the option that is chosen, or `""` for none |
| `options` | Each has `value` and `label`, and can have `group` and `disabled` |
| `onChange` | Gets the new `value` |
| `label` | What it is, for screen readers |
| `placeholder`, `disabled` | What it says while nothing is chosen, and whether it can be used |

- Arrow keys, Home and End move, Enter chooses, and Esc closes the list.
- Options with the same `group` get a heading. Keep them next to each other.
