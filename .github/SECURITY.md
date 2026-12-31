# Security policy

## Report a problem

Please do not open a public issue. Use the private form instead: [Report a vulnerability](https://github.com/Mifuyuu/Recur/security/advisories/new). Only the maintainer sees it.

Say which version you use (`recur version`), on which system, and how to make the problem happen. An app as small as possible helps most.

Recur is made by one person, so an answer can take some days. When the problem is fixed, the release notes say so, with your name if you like.

## Which versions get fixes

Only the [latest release](https://github.com/Mifuyuu/Recur/releases/latest). Recur has not reached 1.0, and older versions are not fixed. The code of Recur is part of every program made with it, so a fix reaches people only after the app is built again.

## What counts

- An app that reaches files or servers that its `recur.json` does not list
- A file, picture, answer from a server or text that makes an app run code of somebody else, or read outside of its own folder
- An update that an app accepts without the right signature
- An installer or uninstaller that lets somebody else change what it does
- A program that contains something from the computer that built it, such as a user name

## What does not count

- Rust code in `native/` and the crates it uses. They can do everything, and the permissions do not limit them.
- Reading the texts, addresses and keys in a finished program. Anybody who has the program can do that, so keep secrets on a server.
- The warning of Windows about programs that are not signed.
