# Dates and times

`Date` works as in JavaScript, in the time zone of the user's computer.

```tsx
import { useEffect, useState } from "recur";

const two = (n: number) => String(n).padStart(2, "0");
const months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

function show(d: Date): string {
  return `${d.getDate()} ${months[d.getMonth()] ?? ""} ${d.getFullYear()} ${two(d.getHours())}:${two(d.getMinutes())}`;
}

export default function App() {
  const [now, setNow] = useState(new Date());

  useEffect(() => {
    const timer = setInterval(() => setNow(new Date()), 1000);
    return () => clearInterval(timer);
  }, []);

  const tomorrow = new Date(now);
  tomorrow.setDate(tomorrow.getDate() + 1);

  return <p>{show(now)}. Tomorrow: {show(tomorrow)}</p>;
}
```

| Making one | What you get |
|---|---|
| `new Date()` | Now |
| `new Date(2026, 11, 31, 18, 30)` | A time where the user is. Months count from 0, so 11 is December |
| `new Date("2026-12-31T18:30")` | The same, from text |
| `new Date("2026-12-31")` | A day alone is midnight **in UTC**, as in JavaScript. For midnight where the user is, write `new Date(2026, 11, 31)` |
| `new Date(date)` | A copy, to change without changing the first one |

- **Reading:** `getFullYear getMonth getDate getDay getHours getMinutes getSeconds getMilliseconds getTime`, the same in UTC with `getUTC...`, and `getTimezoneOffset`.
- **Changing:** `setFullYear setMonth setDate setHours setMinutes setSeconds setMilliseconds setTime`. A day past the end of the month goes on into the next one.
- **Comparing:** `<`, `<=`, `>` and `>=` work between dates. For the time between two, or to see whether they are equal, use `a.getTime()` and `b.getTime()`.

## Saving

JSON has no dates. Save `date.toISOString()` or `date.getTime()`, and make a date again with `new Date(...)` when you read it.

## Text that is not a date

- Text from a person or a server has to look like `2026-12-31`, `2026-12-31T18:30`, `2026-12-31T18:30:05Z` or `2026-12-31T18:30:05+07:00`. Browsers disagree about anything else, so Recur does not guess.
- For other text the date is empty. Check it with `Number.isNaN(date.getTime())`.
- `toISOString()` of an empty date gives `"Invalid Date"`. In JavaScript it throws an error.

**Not yet:** `toLocaleDateString`, `toLocaleTimeString`, `Intl`, `Date.parse`, `Date.UTC` and `setUTC...`. Put the text together yourself, as in the example.
