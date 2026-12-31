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
- The greys are `--ui-chart-1` to `--ui-chart-5`, far enough apart to tell one from the next. To use colors, set these. See [your own colors](start.md#your-own-colors).
