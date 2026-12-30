# Heavy work in Rust

If a calculation takes long enough to freeze the screen, write it as a Rust command and call it from TypeScript.

Write the work in Rust in `native/mod.rs`, next to `src`, and declare its types in TypeScript.

```ts
import { command } from "recur";

// input, result, event (optional)
export const countWords = command<{ text: string }, { words: number }, number>("words.count");
```

```rust
use super::commands::*;

pub fn words_count(input: WordsCountInput, job: &Job<WordsCountEvent>) -> Result<WordsCountOutput, Failure> {
    let mut words = 0;
    for (i, _) in input.text.split_whitespace().enumerate() {
        job.check()?;             // stop if cancelled
        job.latest(i as f64)?;    // report progress
        words += 1;
    }
    Ok(WordsCountOutput { words: words as f64 })
}
```

```tsx
const task = startTask(countWords, { text }, {
  onEvent: (n) => setProgress(n),
  onDone: (r) => setWords(r.words),
  onError: (e) => setProblem(e.message),
});
task.cancel();
```

- The permission in `recur.json` is `"command:words.count"`. Write the full name, because there is no `*`.
- Recur creates the Rust types from your TypeScript types. If the two sides do not match, the build fails.
- You can keep the task in state with `useState<Task>(noTask)`.
- Every task ends with either `onDone` or `onError`, once.
- After `cancel()` there are no more events and no `onDone`. `onError` gets `cancelled` once the work has really stopped.
- Work can stop where it calls `job.check()`, `job.send()` or `job.latest()`. If it never calls them, it runs to the end and the result is thrown away.
- `job.send(x)` delivers every event in order. `job.latest(x)` delivers only the newest one, which suits a progress bar.
- If the Rust code panics, that task gets `crashed` and the app stays open.

## Using external Rust crates

To use crates from crates.io, git, or a local folder (for SQLite, audio, PDF, compression, etc.), add a `native/Cargo.toml` next to `native/mod.rs`:

```toml
[dependencies]
rusqlite = { version = "0.32", features = ["bundled"] }
my-helper = { path = "../my-helper" }
```

- Any crate listed under `[dependencies]`, `[target.'cfg(...)'.dependencies]`, or `[patch.crates-io]` is compiled into your app and can be imported with `use` in `native/mod.rs` (and in other `.rs` files in `native/`).
- Relative `path` entries are resolved relative to `native/`.
- Do not declare `recur-runtime` in `native/Cargo.toml` — Recur adds it automatically.
- To pin exact dependency versions across machines, place a `native/Cargo.lock` next to `native/Cargo.toml`.
- Apps without `native/Cargo.toml` pay zero extra build time or memory.

**Permissions control which commands the screen can call. They do not control what your Rust code does.** Code in `native/` can do anything a normal program can, so always check its input.
