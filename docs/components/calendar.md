# Calendar

Shows a month, and gives your app a `Date`.

<Example name="calendar" :height="370">

<<< ./examples/calendar.tsx

</Example>

| Prop | What it is |
|---|---|
| `value`, `onChange` | The day that is chosen, or `null` |
| `least`, `most` | The first and the last day that can be chosen |
| `names` | `months` and `days` in another language. The days start with Sunday |

- The arrow keys go from day to day, and Page Up and Page Down from month to month.
- **Not yet:** choosing a range of days, and years of the Buddhist era.
