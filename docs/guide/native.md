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

**Permissions control which commands the screen can call. They do not control what your Rust code does.** Code in `native/` can do anything a normal program can, so always check its input.

## Crates

Your Rust code can use crates from crates.io, from git or from a folder, for example for a database, sound or PDF. List them in `native/Cargo.toml`, next to `native/mod.rs`:

```toml
[dependencies]
rusqlite = { version = "0.32", features = ["bundled"] }
my-helper = { path = "../my-helper" }
```

**A crate can do everything your own Rust code can. The permissions in `recur.json` do not limit it.** It runs with all rights on the computers of the people who open your app, and parts of it can already run on yours during the build. Add only crates you trust.

- Use a crate by its name in `native/mod.rs`, such as `rusqlite::Connection`.
- A `path` starts at the `native` folder.
- The first build after you add a crate downloads it, so it needs the internet. Later builds do not.
- `recur build` writes the exact versions to `native/Cargo.lock`. Keep that file together with your code. Every later build then uses the same versions, also after `recur clean` and on other computers.
- The parts of Recur itself keep the versions Recur was tested with, unless one of your crates needs another version of the same crate. After you change to another version of Recur, the next build uses the versions of that one and updates `native/Cargo.lock`.
- To get newer versions of your crates, remove `native/Cargo.lock` and build again.
- `native/Cargo.toml` can have `[dependencies]`, `[target.'cfg(...)'.dependencies]` and `[patch.crates-io]`. Other sections, such as `[features]`, `[build-dependencies]` and `[profile]`, are errors. `[package]` and `[lib]` can be there for your editor, but do nothing in Recur.
- Recur adds `recur-runtime` by itself, so do not list it.
- Some crates need more than Rust. `rusqlite` with `bundled`, for example, needs a C compiler.
