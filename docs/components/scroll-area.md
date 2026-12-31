# Scroll area

Give a box a height and `ui-scroll`. The page behind it stays where it is.

<Example name="scroll-area" :height="240" :width="220">

<<< ./examples/scroll-area.tsx

</Example>

- For thousands of rows, use [VirtualList](../guide/long-lists.md), which only makes the ones that can be seen.
