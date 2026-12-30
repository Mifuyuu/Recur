#!/bin/sh
# Checks every example, test app and example of a component with TypeScript and the types that `recur new` writes. Needs Node.
cd "$(dirname "$0")/.." || exit 1
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
(cd "$dir" && npm init -y >/dev/null && npm install --silent --no-audit typescript@7) || exit 1
mkdir "$dir/apps"
for app in examples/* tests/apps/*; do
  [ -f "$app/recur.json" ] || continue
  to="$dir/apps/$(basename "$app")"
  mkdir "$to" && cp -r "$app/src" crates/recur-cli/src/new/* "$to" || exit 1
done
for docs in docs docs/th; do
  to="$dir/apps/components-$(basename $docs)"
  mkdir "$to" && cp -r $docs/components/examples "$to/src" && cp -r crates/recur-cli/src/new/* "$to" || exit 1
done
"$dir/node_modules/.bin/tsc" -b "$dir"/apps/*
