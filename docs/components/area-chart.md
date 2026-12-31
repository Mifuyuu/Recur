# Area chart

A [Line chart](line-chart.md) with the space under the lines filled. `stacked` shows how much all of them are together.

<Example name="area-chart" :width="520">

<<< ./examples/area-chart.tsx

</Example>

| Prop | What it is |
|---|---|
| `label` | What the chart shows. Screen readers say it with all its numbers |
| `labels` | The names along the bottom |
| `series` | Up to five, each with a `name` and `values` in the order of `labels` |
| `height` | In pixels. 220 if left out |
| `format` | Turns a number into text, such as ``(v) => `${v} kg` `` |
| `stacked` | On top of each other |
| `straight` | Straight lines from point to point |

- When the numbers change, the chart moves from the old ones to the new ones. It does not if the computer is set to less movement.
- The colors are `--ui-chart-1` to `--ui-chart-5`. People who see colors differently can tell them apart, so check yours if you change them. See [your own colors](start.md#your-own-colors).
