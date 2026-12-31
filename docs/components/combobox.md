# Combobox

Like a [Select](select.md) with a search field, for long lists.

<Example name="combobox" :height="350" :width="240" top>

<<< ./examples/combobox.tsx

</Example>

| Prop | What it is |
|---|---|
| `value` | The `value` of the option that is chosen, or `""` for none |
| `options` | Each has `value` and `label`, and can have `group` and `disabled` |
| `onChange` | Gets the new `value` |
| `label` | What it is, for screen readers |
| `placeholder`, `disabled` | What it says while nothing is chosen, and whether it can be used |
| `search`, `empty` | The texts of the search field, and for when nothing fits |
