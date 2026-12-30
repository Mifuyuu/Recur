# Getting data from the internet

An app can connect only to the servers declared in `recur.json`. Everything else is refused, both when you build and on every call.

```json
{
  "permissions": ["network:https://api.example.com"],
  "networkLimit": 1
}
```

```tsx
import { fetchJson, noTask, useState, type Task } from "recur";

type Rate = { quote: string; rate: number };

const [task, setTask] = useState<Task>(noTask);

setTask(
  fetchJson<Rate[]>("https://api.example.com/rates", {
    timeout: 15000,
    onDone: (rates, reply) => setRates(rates),
    onError: (e, status) => setProblem(e.message),
  }),
);

task.cancel();   // stops waiting at once, and onError gets the code "cancelled"
```

| Function | What `onDone` gets |
|---|---|
| `fetchJson<Type>(address, { })` | The data in that type, and a `Reply` |
| `fetchText(address, { })` | The text, and a `Reply` |

A `Reply` has `status`, `url` (the address that really answered, after any redirects), `headers` (a list of `{ name, value }` with lowercase names), and `header(name)` (case-insensitive lookup returning `string | undefined`). When a server returns an HTTP error (`4xx`/`5xx`), `CommandError.body` holds the UTF-8 error text (up to 64 KB, as far as it arrives within 2 seconds, and never written to logs).

| Option | What it is |
|---|---|
| `method` | `"GET"` (the default), `"POST"`, `"PUT"`, `"PATCH"`, `"DELETE"` |
| `json` | Data to send as JSON |
| `text` | Text to send. Cannot be combined with `json` |
| `headers` | For example `{ Accept: "text/plain" }`. Values may contain only English letters, digits and symbols |
| `timeout` | How many milliseconds the whole request may take. The default is 30,000 and the most is 600,000 |

Wrap anything that comes from the user before you put it in an address: `` `https://api.example.com/find?q=${encodeURIComponent(word)}` ``

## Security rules

- **Declare each server.** There is no `*`, and no `/` at the end. If the port is not the usual one, include it, as in `network:https://api.example.com:8443`.
- **Only `https`**, except `http://localhost` and `http://127.0.0.1` on the same computer.
- **Certificates are always checked** against the ones the user's system trusts. There is no option to turn this off.
- **Redirects** are followed up to 5 times, and only to servers you declared. The app's `headers` are not sent along to a different server.
- **No cookies**, and Windows credentials are never sent to anyone.
- **Addresses, server names and contents are not written to the log.** Only the reason for a failure is.

Anyone who has your app can take it apart and read a password or API key in its code, so do not put one there.

## The screen does not freeze

- Requests run apart from the part that draws the screen. Four run at a time, and the rest wait.
- If you call one in `useEffect`, return `() => task.cancel()` to stop it when that screen goes away.
- When the window closes, unfinished requests are dropped without waiting for an answer.
- To cope with a slow server or a lost connection, keep the latest answer with `saveData` and show it first. See `examples/money`.

## JSON types

- Every field you declare must be there. If one is missing or has the wrong type, you get `mismatch`. Extra fields are fine.
- Declare a field that the server may leave out with `?`, and one that may be `null` as `string | null`.
- If you did not declare it, `null` in a number field becomes `NaN`, and `null` in a text field gives `mismatch`.
- Field names with symbols, such as `"first-name"`, are not supported yet.
- Only UTF-8 can be read.
