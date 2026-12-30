# async and await

Use `await` to wait for files, the network or time without freezing the screen.

```tsx
const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

async function open() {
  try {
    const [items, names] = await Promise.all([loadData<Item[]>("items.json"), listFiles()]);
    setItems(items);
  } catch (e) {
    setNote(e.message);
  } finally {
    setBusy(false);
  }
}
useEffect(() => { open(); }, []);
```

- **File, network and native commands** return a Promise when you leave out `onDone` and `onError`, so you can `await` them. The form with `onDone` works as before.
- You can use `await` in `const`, in calculations, in `if`, in `for` / `while` / `switch`, in `return` and in values you pass to functions. Things happen in the same order as in JavaScript.
- `try` / `catch` / `finally`, `throw new Error("...")`, `new Promise`, `Promise.all`, `Promise.race`, `Promise.resolve`, `Promise.reject`, `.then()`, `.catch()` and `.finally()` work.
- `e` in `catch` has `code`, `message` and `status`. If it comes from `new Error`, `code` is `"error"`.
- If nothing handles an error, the compiler warns you at build time and the app writes it to its log.
- The screen does not freeze while waiting. State that you read after `await` still has the value from the moment of the click, as in React.
- What `.catch()` returns can be used if it is of the same type as the Promise, as in `await loadList().catch(() => [])`. If it is of another type, such as `null`, the result has no value.
- **Not yet:** `Promise<never>`, `Promise.race` of Promises of different types, `await` inside `? :` and `&&`, `await` and `return` inside `finally`, and the extra data some commands give, such as a file's `info` (use `onDone` instead). The compiler reports each of these with a way around it.
