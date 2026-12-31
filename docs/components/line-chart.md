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
- The greys are `--ui-chart-1` to `--ui-chart-5`, far enough apart to tell one from the next. To use colors, set these. See [your own colors](start.md#your-own-colors).
