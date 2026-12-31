# Item

For lists of people, files and settings, where each line has more than a name.

<Example name="item" :width="380">

<<< ./examples/item.tsx

</Example>

| Prop | What it is |
|---|---|
| `title`, `text` | The name, and a few words under it |
| `icon`, `end` | What is before and after them |
| `onClick` | Makes the whole line a button. Leave it out if there is one in `end` |
