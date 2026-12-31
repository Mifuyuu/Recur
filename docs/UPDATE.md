# Apps that update themselves

Your app looks for a new version on your server, downloads the installer, checks that it really comes from you, and installs it in place of itself. This works only on **Windows, for apps installed with Recur's installer**.

**Tried with a simulated server, in Wine and on real Windows 11 24H2.** Both passed 20 of 20 checks. Real Windows was one computer, one round, with Smart App Control turned off. A user also updated from inside an app by hand and ticked it off. It has never been tried with a real server on the internet.

## Setting it up

**1. Create a key** outside your code folder.

```sh
recur key C:\keys\my-app.key
```

- This file is your **private key**. Anyone who gets it can send any program to all your users' computers. Do not put it in git, and do not send it to anyone.
- Keep a backup somewhere else. **If you lose it, the apps you have shared can no longer update themselves**, and people have to download the installer themselves.
- The command prints the public key. That one is not a secret.

**2. Tell the app where new versions are**, in `recur.json`.

```json
{
  "id": "com.example.my-app",
  "version": "1.0.0",
  "update": {
    "address": "https://example.com/my-app/update.txt",
    "key": "the 64 characters of your public key"
  }
}
```

You do not need a `network:` permission for this. If the server redirects the download elsewhere, declare that too, as in `"also": ["https://files.example.com"]`.

**3. Add a button to your app.**

```tsx
import { appVersion, checkUpdate, installUpdate } from "recur";

checkUpdate({
  onDone: (u) => setText(u.available ? `Version ${u.version} is ready: ${u.notes}` : "You have the latest version"),
  onError: (e) => setText(e.message),
});

installUpdate({
  onProgress: (part) => setPart(part),       // 0 to 1
  onError: (e) => setText(e.message),
});
```

| Name | What it is |
|---|---|
| `appVersion` | The version of the running app |
| `checkUpdate({ onDone, onError })` | Only asks. You get an `Update` with `available`, `version`, `notes` and `size` (in bytes) |
| `installUpdate({ onProgress, onError })` | Downloads, checks and installs. If it works, the app closes and opens as the new version, so there is no `onDone` |

Both return a `Task`. You can `cancel()` it until the installer starts.

Recur never checks or installs anything silently. Whether to ask the user first is up to your app. We recommend asking, because the app has to close.

There is a complete example in `examples/album`. You cannot really use its key, because the private half was thrown away. Create your own.

## Releasing a new version

1. Increase `version` in `recur.json`.
2. Create the files:
   ```sh
   recur update my-app --key C:\keys\my-app.key --notes "Fixed the print button"
   ```
   You get two files in `my-app/dist/`: `my-app-1.1.0-setup.exe` and `update.txt`.
3. **Upload the installer first**, to the same folder as `update.txt`.
4. Then upload `update.txt` over the old one.

Any file host works as the server, as long as it uses `https`. Recur does not upload anything for you.

- You can also use `--sign` for a Windows signature. It has nothing to do with this key. See [Windows installer](INSTALLER.md).
- `--setup <file>` uses an installer that was created and signed on another computer. It has to be the same version as in `recur.json`.
- You can set `RECUR_KEY` to the location of the key instead of using `--key`.

Apps that update themselves include other people's signature-checking libraries. Add [LICENSES-update.txt](https://github.com/Mifuyuu/Recur/blob/main/docs/LICENSES-update.txt) to your app.

## Changing the key

1. Create a new key and put both in `recur.json`: `"key": ["old key", "new key"]`.
2. Release that version with `--key old.key --key new.key`.
3. When most people have updated, remove the old key. Anyone still on an earlier version has to install the app again themselves.

If your private key leaks, do this right away. Even then, whoever has the key can still send files to older versions of the app, if they also control the server or the user's connection.

## What the app checks

| Check | If it fails |
|---|---|
| `update.txt` is signed with a key the app knows (Ed25519) | `bad_signature` |
| It belongs to this `id` | `bad_update` |
| The version is newer than the running one | `no_update`. It never goes back a version, even with a correct signature |
| The installer's size and SHA-256 match what was signed. This is checked on the file on disk, which stays locked until it starts | `bad_update`, and the file is deleted |
| Every address is `https` and declared, including redirects | `redirected` |
| The installer itself checks again that it is newer than what is installed, and that the files inside are complete | `install_failed` |

This is what the file looks like. You can read it in Notepad.

```text
recur-update 1
sig <signature, 128 characters>
{"id":"com.example.my-app","version":"1.1.0","file":"my-app-1.1.0-setup.exe","size":1787392,"sha256":"...","notes":"Fixed the print button"}
```

## What it protects against, and what it does not

**Protected**

- Someone who takes over the server, or intercepts the connection, and sends another program instead
- Files from another app, or old versions with vulnerabilities, sent back for you to install
- Files that are damaged, cut short or too long

**Not protected**

- **A leaked private key.** Whoever has it can create files the app trusts.
- **Being kept from seeing a new version.** Whoever controls the server can hide it, or serve an old `update.txt`. The app thinks there is nothing new, and cannot tell that something was hidden.
- **A new version that you broke yourself.** There is no automatic way back. Release an even newer version to fix it.
- **Malware already running in the same account.** It can change the app's files without going through an update.
- **The first installation.** People still have to trust where they downloaded it. A Windows signature helps with this.

## If something stops halfway

- **The connection drops, the app closes or the download is cancelled:** nothing changes. The unfinished file is deleted then, or at the next check.
- **The disk is full, or the installer fails:** the old version's files are put back, and the old app opens again.
- **The power fails or the installer is closed while installing:** the app's file is either the complete old version or the complete new one, but the app does not open by itself. The user opens it from the Start menu.
- **The app's data:** the installer does not touch it. The app finishes saving before it closes, as with the X button.

## What the user sees

They click update in the app, and the app closes and opens again by itself. The installer asks nothing and does not need administrator rights. If it takes longer than half a second, they see a window saying that it is working.

If the app does not close within 12 seconds, the installer asks whether to try again or cancel.

**Computers with Smart App Control turned on** may not allow an installer without a Windows signature. The app then gets `blocked`, and the old version stays. This has not been tried on such a computer.

## Not available yet

- Self-updating on Linux and macOS, and for apps that were copied instead of installed (you get `not_installed`)
- Downloading only what changed. The whole installer is downloaded, about 1.8 MB
- Resuming a download. If the connection drops, it starts over
- Going back by itself when the new version does not open
- Releasing to some of your users first
