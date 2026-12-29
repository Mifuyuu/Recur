#!/bin/sh
# Measures memory on Linux: every example, five runs each, just opened. The same apps in React +
# WebKitGTK are measured too when tests/webkit/run.sh has been run first. Needs an X display.
# RECUR_APPS=<folder> measures programs that are already built; OLD_APPS=<folder> adds every program
# in another folder, to compare two versions.
set -e
cd "$(dirname "$0")/.."
bin="${TMPDIR:-/tmp}/recur-memory"
web="${TMPDIR:-/tmp}/recur-webkit"
mkdir -p "$bin"
if [ -z "$RECUR_APPS" ]; then
  for app in counter list todo photos primes notepad biglist board weather; do
    cargo run -q --release -p recur-cli -- build "examples/$app" --out "$bin/$app"
  done
  RECUR_APPS="$bin"
fi
cargo build -q --release -p recur-measure
measure="${CARGO_TARGET_DIR:-target}/release/recur-measure"
XDG_DATA_HOME=$(mktemp -d); export XDG_DATA_HOME
export WEBKIT_DISABLE_COMPOSITING_MODE=1
for run in 1 2 3 4 5; do
  "$measure" --auto --wait 2 "$RECUR_APPS/counter" "$RECUR_APPS/list" "$RECUR_APPS/todo" "$RECUR_APPS/photos" "$RECUR_APPS/primes" "$RECUR_APPS/notepad" "$RECUR_APPS/biglist" "$RECUR_APPS/board" "$RECUR_APPS/weather" ${OLD_APPS:+"$OLD_APPS"/*} 2>/dev/null | grep -E ' idle +[0-9]'
  if [ -x "$web/webview" ]; then
    for page in "counter 420 460" "list 720 640" "todo 520 680" "photos 760 640"; do
      set -- $page
      [ -d "$web/out/$1" ] || continue
      "$measure" --auto --wait 3 "$web/webview" -- "$web/out/$1/index.html" "$2" "$3" 2>/dev/null | grep -E ' idle +[0-9]' | sed "s/^webview/webview-$1/"
    done
  fi
done
