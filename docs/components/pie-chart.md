# Pie chart

Shows the parts of a whole. Put the mouse on one to see its number in the middle.

<Example name="pie-chart" :width="500">

<<< ./examples/pie-chart.tsx

</Example>

| Prop | What it is |
|---|---|
| `label` | What the chart shows, for screen readers |
| `parts` | Up to five, each with a `name` and a `value` |
| `title`, `text` | What is in the middle |
| `hole` | How much of the middle is empty, from 0 to 1. 0 makes a pie |
| `size` | In pixels. 200 if left out |
| `format` | Turns a number into text |

- When the numbers change, the chart moves from the old ones to the new ones. It does not if the computer is set to less movement.
- With more than five parts, put the small ones together as "Other".
- The colors are `--ui-chart-1` to `--ui-chart-5`. People who see colors differently can tell them apart, so check yours if you change them. See [your own colors](start.md#your-own-colors).
