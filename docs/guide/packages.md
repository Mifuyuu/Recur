# Packages

A package is a folder of components, styles and, if you like, native commands that several apps can share. Packages are local: Recur never downloads anything.

```json
{
  "permissions": ["command:greeter.hello"],
  "packages": {
    "ui-kit": "./packages/ui-kit",
    "@demo/greeter": { "path": "../shared/greeter", "version": "1.0.0" }
  }
}
```

Names are `name` or `@scope/name` (lowercase letters, digits, `-`, `_`). Paths start at the folder with `recur.json` and may point outside of the app. Each package needs a folder of its own, without the app in it.

## A package folder

```
packages/ui-kit/
  recur-package.json   (optional)
  src/index.tsx        (the entry; default)
  src/kit.css
```

`recur-package.json` may have `name`, `version`, `entry`, `css` and `permissions`. Unknown keys are errors. The name that counts is the one in the app's `recur.json`.

```tsx
import { Badge } from "ui-kit";          // the entry
import { formatTag } from "ui-kit/format"; // src/format.ts of the package
```

- Files of a package can import each other with `./` and `../`, but nothing outside of the package folder. A package can import another package by its name, if the app lists that one too.
- `css` names a CSS file that is loaded whenever the entry is imported. The files can also import CSS themselves.
- CSS counts in this order: `recur/ui.css`, then the packages in the order they are imported, then the app. So the app can override everything.
- Class names are shared by the whole app. Start those of a package with a word of its own, such as `kit-badge`.
- If `recur.json` gives a `version`, it must equal the version in `recur-package.json`.
- Packages that are not imported add nothing to the app.

## Permissions

A package lists the permissions that its code uses in `recur-package.json`. The app must list every one of them too, or it does not compile. A permission that only the app lists does not count for the code of a package: using it there is an error that names the package and the permission.

Sometimes an address is only known in the running app, such as in `fetchText(url)` or `<img src={url}>`. In a package this needs every address that the app may use and, for an image, also `files:read` if the app lists it. It is often easier to start the address with the server, or to let the app hand over the whole `<img>` as `children`.

**The list does not limit Rust code.** Code in the `native/` folder of a package can do anything a normal program can, such as read all your files or use the network, without asking and without saying so. Only use packages that you trust.

## Native commands

A package with `native/mod.rs` can have [commands](native.md), written the same way as those of an app. The Rust code can use the standard library and the [crates](native.md#crates) that the app lists: a package cannot bring its own yet. The app and its packages share the names of commands, so start them with a word of your own, such as `kit.count`. The Rust types are made for each package apart, so types with the same name do not get in each other's way.

`recur dev` follows changes in the files of packages too. As with the app's own commands, it cannot call the Rust code.

## Types in the editor

TypeScript does not see folders outside `src`. Add a `declare module "ui-kit" { ... }` file in `src` for the types.
