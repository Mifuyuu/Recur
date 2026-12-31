# Radar chart

Compares two or three things on the same sides. Put the mouse on a name to see the numbers.

<Example name="radar-chart" :width="420">

<<< ./examples/radar-chart.tsx

</Example>

| Prop | What it is |
|---|---|
| `label` | What the chart shows. Screen readers say it with all its numbers |
| `labels` | The names of the sides, three or more |
| `series` | Up to five, each with a `name` and `values` in the order of `labels` |
| `size` | In pixels. 260 if left out |
| `format` | Turns a number into text, such as ``(v) => `${v} kg` `` |

- When the numbers change, the chart moves from the old ones to the new ones. It does not if the computer is set to less movement.
- The colors are `--ui-chart-1` to `--ui-chart-5`. People who see colors differently can tell them apart, so check yours if you change them. See [your own colors](start.md#your-own-colors).
