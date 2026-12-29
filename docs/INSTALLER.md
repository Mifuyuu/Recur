# Windows installer

```sh
recur installer my-app
```

You get a single file, `my-app/dist/my-app-1.0.0-setup.exe`, that other people can open. You can also create it on Linux.

It was tried (with v0.9) on one real Windows 11 24H2 computer. Installing, updating, going back a version and uninstalling passed 22 of 22 checks. Those ran without questions and without a signature, with Smart App Control turned off. A user also installed and uninstalled by hand and ticked it off. What has not been tried is in [platform support](SUPPORT.md).

## What recur.json needs

```json
{
  "title": "To-do list",
  "id": "com.example.todo",
  "version": "1.0.0",
  "publisher": "Your name or company",
  "icon": "icon.png"
}
```

| Name | Required | What it is |
|---|---|---|
| `id` | Yes | Says that it is the same app. **Do not change it after you share the app.** If you do, Windows sees a different app, and the app does not see its old data. Start it with a name nobody else uses |
| `version` | Yes | 1 to 4 numbers separated by dots. Increase it for every release |
| `publisher` | Recommended | The name people see when installing |
| `icon` | No | A square PNG, at least 256 pixels on each side. Without one, Recur's icon is used |

The name of the app's folder becomes the name of the program file, such as `my-app.exe`.

## What people see

| When | What happens |
|---|---|
| Installing | It asks once, then installs for that account only, without administrator rights. The app gets a shortcut in the Start menu and an entry in Settings > Apps > Installed apps |
| Updating | They can open the new installer on top of the old version. The app's data stays as it was |
| The app is open | It asks first, then closes the app the same way as the X button, so the app finishes saving. The installer never forces it to close |
| A newer version is installed | It warns first, because the older version may not be able to open the newer version's data |
| Uninstalling | The data is kept. To delete it too, tick the box in that window |

The windows are in Thai when Windows is in Thai, and in English otherwise.

## Where things are

| What | Where |
|---|---|
| The program and the uninstaller | `%LOCALAPPDATA%\Programs\<id>` |
| The app's data | `%LOCALAPPDATA%\<id>` |
| The shortcut | The Start menu of that account, named after `title` |
| The entry in the list of apps | `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\<id>` |

After uninstalling, the uninstaller moves itself to the `%TEMP%` folder, because a running program cannot delete itself. It is one file of about 0.4 MB that can be deleted at any time. The next Recur installer deletes it.

## If something goes wrong

- The installer writes all the new files first, and only then swaps them in. If the disk is full or a file is damaged, the old version still works.
- If it is closed or the power fails halfway, the app's file is either the complete old version or the complete new one, never half of it. Open the installer again to finish.
- It deletes only the files it put there. If the folder has other files, the folder stays.
- If another program uses the same `id` or shortcut name, that program's files are not overwritten.

## Installing without questions

For scripts and administrators.

| Command | What it does |
|---|---|
| `setup.exe --silent` | Installs or updates (`/S` also works) |
| `--close-app` | Closes the app if it is open |
| `--allow-older` | Allows an older version over a newer one |
| `--log <file>` | Records what was done |
| `--from-app` | Used by apps that update themselves: asks nothing, closes the app, installs only if newer, then opens the app. See [self-updating](UPDATE.md) |
| `uninstall.exe --silent` | Uninstalls and keeps the data |
| `uninstall.exe --silent --delete-data` | Uninstalls and deletes the data |

| Exit code | Meaning |
|---|---|
| 0 | Done |
| 1 | The user cancelled |
| 2 | Wrong options |
| 3 | The app is open |
| 4 | A newer version is installed |
| 5 | It failed |
| 6 | This app is already being installed or uninstalled |

## Signing your program

### What happens without a signature

- **People who download it get a warning**, "Windows protected your PC". They have to click More info and then Run anyway themselves, and the warning starts over with every release.
- **Some computers cannot open it at all.** If Smart App Control is on in Windows 11, programs that are not signed and not known to Microsoft are blocked, with no button to continue.
- Some companies do not allow programs without a signature.

None of the example files that come with Recur are signed.

### What a signature gives you

People see the developer's verified name, and Smart App Control lets the program open. However, **the warning does not go away at once**. People have to download the program for a while first. Since 2024, EV certificates do not skip the warning either, so there is no need to pay more for that.

### Your options

The prices and conditions come from Microsoft's page as of November 10, 2026. Check them again before you buy.

| Option | Approximate price | Who can use it |
|---|---|---|
| Azure Artifact Signing | $9.99 a month | Organizations in the US, Canada, the EU and the UK. Individuals only in the US and Canada |
| OV certificate | $150 to $300 a year | Worldwide. You have to prove your identity, and keep the key on a USB device or in the issuer's service |
| EV certificate | $400 or more a year | Worldwide |
| Microsoft Store | See the Store's conditions | The Store signs MSIX packages for you, but Recur cannot create MSIX yet |

Certificates issued from February 24, 2026 are valid for at most 459 days.

Buying a certificate and opening an account is up to you.

### How to sign once you have a certificate

Put your signing command in `--sign`, with `{file}` in place of the file name.

```sh
recur installer my-app --sign "signtool sign /n \"Name on the certificate\" /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 {file}"
```

Or set it as the `RECUR_SIGN` variable, so you do not have to type it every time.

- `signtool` comes with the Windows SDK, usually under `C:\Program Files (x86)\Windows Kits\10\bin\`.
- `/tr` adds the time of signing, so the signature stays valid after the certificate expires.
- Recur signs three files in order: the app, the uninstaller, and then the installer. The app on the user's computer is therefore signed too.
- After each file, Recur checks that it really has a signature, and stops if it does not.
- **Do not put passwords or keys in `recur.json` or in your code.**

Check the result with `signtool verify /pa /v my-app-1.0.0-setup.exe`.

This was tried on Linux with `osslsigncode` and a certificate made for testing, and the signatures on all three files were correct. **It has never been tried with `signtool` or a real certificate.**

## Not available yet

- Installing for all accounts on the computer, or choosing the folder
- Desktop shortcuts, and opening files with the app by double-clicking them
- A file with the licenses of Recur, the fonts and the libraries in the app. Add one yourself before you share the app (they are listed in `README.md`)
- MSI, MSIX and ARM64 installers
- Installers for macOS and Linux

## Sources

- [Microsoft's signing options](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options)
- [SmartScreen warnings](https://learn.microsoft.com/windows/apps/package-and-deploy/smartscreen-reputation)
- [Smart App Control](https://support.microsoft.com/windows/smart-app-control-faq-285ea03d-fa88-4d56-882e-6698afdb7003)
- [SignTool](https://learn.microsoft.com/en-us/windows/win32/SecCrypto/signtool)
- [How long certificates are valid](https://knowledge.digicert.com/alerts/code-signing-certificates-459-day-validity)
