# Date picker

A field for a day. It opens a [Calendar](calendar.md).

<Example name="date-picker" :height="420" :width="240" top>

<<< ./examples/date-picker.tsx

</Example>

| Prop | What it is |
|---|---|
| `value`, `onChange` | The day that is chosen, or `null` |
| `label`, `placeholder` | What it is, and what it says while no day is chosen |
| `format` | Turns the day into text. `24 Dec 2026` if left out |
| `least`, `most`, `names` | As in [Calendar](calendar.md) |
