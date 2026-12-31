# Line chart

Shows how something changes over time. Put the mouse on it, or select it and use the arrow keys, to see the numbers.

<Example name="line-chart" :width="520">

<<< ./examples/line-chart.tsx

</Example>

| Prop | What it is |
|---|---|
| `label` | What the chart shows. Screen readers say it with all its numbers |
| `labels` | The names along the bottom |
| `series` | Up to five, each with a `name` and `values` in the order of `labels` |
| `height` | In pixels. 220 if left out |
| `format` | Turns a number into text, such as ``(v) => `${v} kg` `` |
| `straight` | Straight lines from point to point |

- When the numbers change, the chart moves from the old ones to the new ones. It does not if the computer is set to less movement.
- The numbers up the side always have 0 among them.
- The colors are `--ui-chart-1` to `--ui-chart-5`. People who see colors differently can tell them apart, so check yours if you change them. See [your own colors](start.md#your-own-colors).
