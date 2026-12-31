# Error codes and limits

## Error codes

`onError` gets a `CommandError` with a `code` for your code to check, and a `message` you can show. The `message` is in English, so in an app in another language, write your own text for each `code`.

| `code` | Meaning |
|---|---|
| `denied` | The app did not ask for this permission |
| `not_found` | There is no such file |
| `bad_name` | The file name is not allowed |
| `damaged` | The file is damaged, and there is no usable earlier version. Also an encrypted file from another user or computer |
| `mismatch` | The data does not match the type you gave |
| `too_large`, `too_deep` | Larger or more deeply nested than the limit |
| `too_many` | More files were picked, or are in the picked folder, than the limit |
| `disk_full` | The disk is full |
| `in_use` | The app is open in another window |
| `cannot_encrypt` | The app uses [`encryptFiles`](../guide/files.md#encrypting-the-files), and this system cannot do it. Nothing was saved |
| `busy` | The queue is full |
| `cancelled` | It was cancelled |
| `crashed` | The command's code panicked |
| `closing` | The app is closing |
| `changed` | Another program changed the picked file, or it was replaced by something else |
| `not_text`, `not_file`, `not_folder` | What was picked is not text, not an ordinary file, or not a folder |
| `no_file`, `no_folder` | No file or folder has been picked yet |
| `read_only`, `no_access` | The file is read-only, or the system refuses access |
| `dialog_open`, `no_dialog` | A file dialog is already open, or it cannot be opened |
| `unavailable`, `io` | The folder cannot be opened, or reading or writing failed |
| `no_connection` | No connection, the server was not found, or the connection was lost halfway |
| `timeout` | No answer within the time you set |
| `http` | The server said it could not do it. See `status`, for example 404 |
| `certificate` | The server's identity could not be confirmed |
| `redirected` | The server redirected to a place you did not declare, or too many times |
| `bad_answer` | The answer could not be read |
| `bad_address`, `bad_header` | The address or `headers` are not allowed |
| `open_failed` | The system could not open the link in a browser |
| `not_image` | Not a JPEG, PNG or WebP image, or the file is damaged |
| `bad_signature`, `bad_update` | The update file is not from the app's maker, is damaged, or belongs to another app |
| `no_update` | There is no newer version |
| `not_installed` | The app was not installed with the installer, so it cannot update itself |
| `blocked`, `install_failed` | Windows did not let the installer run, or installing failed. The old app is still there |
| `not_in_dev` | Rust commands in `native/` do not work in `recur dev`. Use `recur run` instead |

Your app's own commands can use other codes with `Failure::new("code", "text")`.

## Limits

| What | Limit | Beyond it |
|---|---|---|
| One file, or the data in or out of one command | 4 MB (set with `fileLimit`) | `too_large` |
| Nested data | 64 levels | `too_deep` |
| Unfinished native commands | 64, with 2 running at a time | `busy` |
| Unfinished file commands | 256, or 32 MB in total. They run one by one, in order | `busy` |
| Events the screen has not received yet | 64 for each task | `job.send` waits |
| File names in a list | 1,000 | `too_large` |
| Files picked at once, and files in a picked folder | 100, and 10,000 | `too_many` |
| One answer from the network, after decompression | 4 MB (set with `networkLimit`, up to 64) | `too_large` |
| Unfinished network requests | 64, with 4 running at a time | `busy` |
| Time for one request | 30 seconds (set with `timeout`, up to 10 minutes), with at most 10 seconds to connect | `timeout` |
| One image file from outside | 32 MB, 30,000 pixels on each side, 120 million pixels in total | `too_large` |
| Memory for decoding one image (in the separate program) | 64 MB. WebP has to be decoded whole: 12 million pixels worked in a test and 20 million did not. JPEG was tested up to 81 million pixels | `not_image` |
| An installer used for updating | 512 MB | `bad_update` |

There is no limit yet on the number of files or the total space an app uses.

## When the app closes

1. If something is being saved, the window waits for it to finish, for up to 5 seconds.
2. If saving fails during that time, or failed less than 1.5 seconds ago, the window stays so that the message can be seen. Closing it again closes it for good.
3. The cleanup functions of `useEffect` run, and can save one last time (unlike in browsers).
4. Native work is told to stop. The program waits up to 2 seconds and then ends.

## Log

- It is in the app's `logs` folder, takes up to about 512 KB, and exists only for apps with an `id`.
- It records refused permissions, failed reads and writes, and `console.log`, `warn` and `error`.
- It does not record file names, contents or folder locations.
- In `console.log`, words written in your code appear as they are. Other text becomes `[10 characters hidden]`, and numbers of a million or more are hidden, because they may be phone or card numbers.
- In the terminal during development, you see the full text.
- Recur does not filter what Rust code in `native/` logs by itself.
