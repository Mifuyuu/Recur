# recur.json

| Name | What it is |
|---|---|
| `title`, `width`, `height` | The title and size of the window |
| `entry` | The main file. The default is `src/App.tsx` |
| `titleBar` | `"system"` (the default), or `"custom"` if the app draws its own title bar. See [custom title bars](../WINDOW.md) |
| `imageMemory` | The memory limit for images, in MB. The default is 24 |
| `id` | The app's permanent name, used as the name of its data folder. If you change it, the app no longer sees its old data |
| `permissions` | What the app may do (`files:read`, `files:write`, `dialog:open`, `dialog:save`, `clipboard:read`, `clipboard:write`, `open:https://...`, `network:https://...`, `command:...`). Anything not listed is refused |
| `packages` | Local packages: `{ "ui-kit": "./packages/ui-kit" }` or `{ "name": { "path": "...", "version": "1.0.0" } }`. See [Packages](../guide/packages.md) |
| `update` | The address and key for self-updating. See [self-updating](../UPDATE.md) |
| `fileLimit` | The size limit for one file, in MB. The default is 4 and the most is 64 |
| `encryptFiles` | `true` encrypts the app's own files. Windows only. See [encrypting the files](../guide/files.md#encrypting-the-files) |
| `networkLimit` | The size limit for one answer from the network, in MB. The default is 4 and the most is 64 |
| `version` | The version number, such as `"1.2.0"`, with 1 to 4 numbers. Required for an installer |
| `publisher` | The developer's name that people see when installing |
| `icon` | A square PNG, at least 256 pixels on each side. Used on Windows for the program file, the window and the Start menu |
| `screenReader` | `false` leaves out screen reader support. The file gets smaller, but people who listen instead of look cannot use the app |

Installers and signing are covered in [Windows installer](../INSTALLER.md).
