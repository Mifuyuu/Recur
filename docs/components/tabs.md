# Tabs

Several pages in the same place. The left and right arrow keys go from one to the next.

<Example name="tabs" :height="190" :width="320" top>

<<< ./examples/tabs.tsx

</Example>

| Prop | What it is |
|---|---|
| `tabs` | Each has a `title` and a `body` |
| `start` | The one that is shown at first, counted from 0 |

- What is in a page is made anew every time it is shown. Keep what people typed in a `useState` outside.
