# Bar chart

Compares amounts. Put the mouse on a group to see its numbers.

<Example name="bar-chart" :width="520">

<<< ./examples/bar-chart.tsx

</Example>

## On top of each other

`stacked` shows how much all of them are together.

<Example name="bar-chart-stacked" :width="520">

<<< ./examples/bar-chart-stacked.tsx

</Example>

## Lying down

`across` suits long names. Every bar has its number.

<Example name="bar-chart-across" :width="460">

<<< ./examples/bar-chart-across.tsx

</Example>

| Prop | What it is |
|---|---|
| `label` | What the chart shows. Screen readers say it with all its numbers |
| `labels` | The names along the bottom |
| `series` | Up to five, each with a `name` and `values` in the order of `labels` |
| `height` | In pixels. 220 if left out |
| `format` | Turns a number into text, such as ``(v) => `${v} kg` `` |
| `stacked`, `across` | On top of each other, or lying down |
| `numbers` | Writes the number above every bar |

- When the numbers change, the chart moves from the old ones to the new ones. It does not if the computer is set to less movement.
- Numbers below 0 go down from the line, but not in `stacked` and `across`.
- The colors are `--ui-chart-1` to `--ui-chart-5`. People who see colors differently can tell them apart, so check yours if you change them. See [your own colors](start.md#your-own-colors).
