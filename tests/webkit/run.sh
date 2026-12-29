#!/bin/sh
# Runs the same .tsx and .css files in real React inside WebKitGTK and compares every box, and for the
# apps without text also every pixel. Four at a time; a name after `run.sh` runs only that app.
# Needs: node, gcc, python3 with numpy and Pillow, libwebkit2gtk-4.1-dev, an X display, and the Sarabun
# font installed.
set -e
cd "$(dirname "$0")"
here="$(pwd)"
work="${TMPDIR:-/tmp}/recur-webkit"
root="$here/../.."
if [ "$1" != --one ]; then
  mkdir -p "$work"
  [ -d "$work/node_modules" ] || (cd "$work" && npm init -y >/dev/null && npm install --silent react react-dom esbuild)
  gcc webview.c -o "$work/webview" $(pkg-config --cflags --libs webkit2gtk-4.1)
  cp build.mjs recur-shim.js "$work/"
  cargo build -q --manifest-path "$root/Cargo.toml" -p recur-tests
  # name, folder, width, height, then `@x,y,wheel`, `t=` milliseconds after the start, or `pixels`
  grep "^$1" <<LIST | xargs -P 4 -I{} sh "$here/run.sh" --one "{}"
counter examples 420 460
list examples 720 640
layout tests/apps 700 900
inline tests/apps 640 1400
pictures tests/apps 600 900
todo examples 520 680
photos examples 760 640
primes examples 520 420
notepad examples 720 560
board examples 960 660
journal examples 760 540
weather examples 880 620 pixels t=1000
weather examples 700 620 pixels t=3000
weather examples 420 760 pixels t=5000
position tests/apps 700 900 @100,500,150
grid tests/apps 760 1100
looks tests/apps 640 620
gradients tests/apps 640 560 pixels
drawings tests/apps 640 520 pixels
moves tests/apps 640 600 pixels t=0
moves tests/apps 640 600 pixels t=130
moves tests/apps 640 600 pixels t=730
moves tests/apps 640 600 pixels t=1290
moves tests/apps 640 600 pixels t=2600
sizes tests/apps 900 600
sizes tests/apps 1100 800
sizes tests/apps 700 380
sizes tests/apps 481 701
sizes tests/apps 480 480
sizes tests/apps 420 700
LIST
  exit
fi
set -- $2
app=$1 size="$3x$4" out="$work/$(echo "$*" | tr -c 'a-z0-9\n' -)"
w=$3 h=$4
(cd "$work" && node build.mjs "$root/$2/$1" "$out")
shift 4
act= pixels=
for o; do
  case $o in @*) act=$o ;; t=*) export TIME="${o#t=}" ;; pixels) pixels=1; export SNAP="$out/web.png" ;; esac
done
export WEBKIT_DISABLE_COMPOSITING_MODE=1 SIZE="$size" SCALE=1
"$work/webview" "$out/index.html" "$w" "$h" boxes.js 2>/dev/null >"$out/web.json"
bin="${CARGO_TARGET_DIR:-$root/target}/debug/recur-tests"
"$bin" boxes "$app" $act >"$out/recur.tsv"
say="$app $size${TIME:+ after $TIME ms}: $(python3 compare.py "$out/web.json" "$out/recur.tsv")"
if [ "$pixels" ]; then
  "$bin" picture "$app" >"$out/recur.ppm"
  say="$say
  $(python3 pixels.py "$out/web.png" "$out/recur.ppm" "$out/both.png")"
fi
echo "$say"
