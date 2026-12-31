# Table

Rows and columns. A cell can be text or anything else.

<Example name="table" :width="480">

<<< ./examples/table.tsx

</Example>

| Prop | What it is |
|---|---|
| `columns` | Each has a `title`. `grow` makes one wider than the others, and `end` puts it to the right |
| `rows` | A list of cells for each row |
| `foot` | The cells of the last line |

- To sort, search and turn pages, use a [Data table](data-table.md).
