# Data table

A table that people can sort, search and page through. Click a title to sort by it, and again to turn it around.

<Example name="data-table" :height="340" :width="500" top>

<<< ./examples/data-table.tsx

</Example>

| Prop | What it is |
|---|---|
| `columns` | As in a [Table](table.md). `number` sorts by size and not by letter |
| `rows` | The texts of each row |
| `size` | How many rows a page has. 8 if left out |
| `search` | Adds a search field with this text in it |
| `empty`, `previous`, `next` | What it says when nothing is found, and on the two buttons under it |
| `onSelect` | Runs when a row is clicked, with its place in `rows` |
