# Radial chart

Rings that fill up, each on its own, for how much of a goal is done.

<Example name="radial-chart" :width="460">

<<< ./examples/radial-chart.tsx

</Example>

| Prop | What it is |
|---|---|
| `label` | What the chart shows, for screen readers |
| `parts` | Up to five, each with a `name` and a `value` |
| `most` | The value of a full ring |
| `title`, `text` | What is in the middle |
| `size`, `format` | As in a [Pie chart](pie-chart.md) |

- When the numbers change, the chart moves from the old ones to the new ones. It does not if the computer is set to less movement.
- The colors are `--ui-chart-1` to `--ui-chart-5`. People who see colors differently can tell them apart, so check yours if you change them. See [your own colors](start.md#your-own-colors).
