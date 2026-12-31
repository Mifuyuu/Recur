# Resizable

Two parts with a line between them. Drag it, or use the arrow keys when it is selected.

<Example name="resizable" :height="220" :width="440">

<<< ./examples/resizable.tsx

</Example>

| Prop | What it is |
|---|---|
| `first`, `second` | The two parts |
| `start` | How much the first one gets, in percent. 50 if left out |
| `least` | The least that each keeps, in percent. 15 if left out |
| `down` | Puts them under each other. The box around them then needs a height |
