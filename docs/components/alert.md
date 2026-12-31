# Alert

Says something important within the page, and stays there.

<Example name="alert" :width="440">

<<< ./examples/alert.tsx

</Example>

| Prop | What it is |
|---|---|
| `title`, `children` | What happened, and what to do about it |
| `kind` | `good`, `warn` or `bad`. Neutral if left out |
| `icon` | An `<svg>` before the text |
