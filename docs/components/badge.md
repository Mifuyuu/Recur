# Badge

<Soon />

A badge says in a word or two how something is doing. Add a color only when it means something.

<Example name="badge">

<<< ./examples/badge.tsx

</Example>

| Class | What it says |
|---|---|
| `ui-badge` | A state that is neither good nor bad |
| `ui-badge ui-badge-good` | Done, paid, working |
| `ui-badge ui-badge-warn` | Needs attention soon |
| `ui-badge ui-badge-bad` | Late, failed, stopped |

Always write the state in words. Not everybody can tell the colors apart. [Card](card.md#with-lines-between) shows badges in a list.
