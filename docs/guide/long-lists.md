# Very long lists

`<VirtualList>` creates only the rows near the screen, so a list of 100,000 rows takes about as much memory and time as a short one.

```tsx
import { VirtualList } from "recur";

<VirtualList className="list" items={people}>
  {(p, i) => <Row key={p.id} person={p} />}
</VirtualList>
```

- Write the inside as you would with `.map()`, but **a `key` is required**.
- Rows can have different heights, and you do not have to state them.
- The list scrolls by itself if it has a `height`, or if flex or grid limits its height. Otherwise it scrolls with the page.
- Rows that scroll out of view are put away, but any `useState` that has changed is kept. When you scroll back, the value is still there.
- A row's `useEffect` ends when the row leaves the screen, and starts again when it returns.
- Fields that keep their own value (`defaultValue`) are not put away once someone has typed in them.
- The Tab key, and selecting and copying text, work across rows that have not been created yet.
- When rows are added or removed above, what you are looking at does not move.
- A `<VirtualList>` inside a row of another one creates all its rows as usual.
- In lists taller than about 8 million px in total (for example 250,000 rows of 32 px), positions start to round to whole px. Text may move by up to 1 px.
