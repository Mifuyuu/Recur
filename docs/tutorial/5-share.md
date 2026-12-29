# 5. Share your app

In this last part you turn the code into a real program. The people you give it to do not have to install anything else.

## Create the program

```sh
recur build expenses
```

You get a single file in `expenses/dist/`. The first build may take a few minutes, because it also compiles the shared parts of Recur. Later builds are much faster.

Open the file and try the app again. This program keeps its data in a different place from `recur dev`, so the list starts empty.

## Create a Windows installer

The installer needs a version number and the name of the publisher. Add them to `recur.json`:

```json
{
  "title": "Expenses",
  "width": 420,
  "height": 400,
  "id": "com.example.expenses",
  "version": "1.0.0",
  "publisher": "Your name",
  "permissions": ["files:read", "files:write"]
}
```

::: warning Choose the id carefully before you share the app
The `id` is what makes it the same app. If you change it after sharing, people no longer see their old data. The data you saved in the previous part is also under the old name.
:::

```sh
recur installer expenses
```

You get `expenses/dist/expenses-1.0.0-setup.exe`, which you can send to other people. They can install it without being an administrator, and remove it from Settings.

## The Windows warning

Windows warns about files that are not signed with "Windows protected your PC", and computers with Smart App Control turned on do not open them at all. If you plan to share the app widely, see [how to sign it](../INSTALLER.md#signing-your-program).

## Where to go next

- Make the app look good day and night with [dark mode](../guide/dark-mode.md)
- Add [icons](../guide/icons.md) or [pictures of receipts](../guide/images.md)
- Get exchange rates [from the internet](../guide/network.md)
- Let the app [update itself](../UPDATE.md) when there is a new version
- Look at the 12 example apps in [`examples/`](https://github.com/Mifuyuu/Recur/tree/main/examples)
