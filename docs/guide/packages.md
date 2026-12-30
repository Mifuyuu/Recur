# Packages

A package is a folder of components, styles and (optionally) native commands that an app can share. Packages are local: Recur never downloads anything.

```json
{
  "permissions": ["command:greeter.hello"],
  "packages": {
    "ui-kit": "./packages/ui-kit",
    "@demo/greeter": { "path": "./packages/greeter", "version": "1.0.0" }
  }
}
```

Names are `name` or `@scope/name` (lowercase letters, digits, `-`, `_`). Paths start at the folder with `recur.json` and cannot leave the package folder once inside it.

## A package folder

```
packages/ui-kit/
  recur-package.json   (optional)
  src/index.tsx        (the entry; default)
  src/kit.css
```

`recur-package.json` may have `name`, `version`, `entry`, `css` and `permissions`. Unknown keys are errors.

```tsx
import { Badge } from "ui-kit";          // the entry
import { formatTag } from "ui-kit/format"; // src/format.ts of the package
```

- The `css` of a package loads before the app's own CSS, so the app can override it.
- If `recur.json` gives a `version`, it must equal the version in `recur-package.json`.
- A package that lists `permissions` only works if the app lists every one of them too. A package never gains rights by itself.
- A package with `native/mod.rs` provides native commands, the same way as the app's own `native/mod.rs`.
- Packages that are not imported add nothing to the app.

TypeScript does not see folders outside `src`. Add a `declare module "ui-kit" { ... }` file in `src` for the types.
