#!/bin/sh
# Builds the Tauri side of the comparison: build.sh [target]
#   build.sh                          for this system
#   build.sh x86_64-pc-windows-gnu    for Windows, from Linux with mingw-w64
# Needs Rust and Node. Results are in out/bin.
set -e
cd "$(dirname "$0")"
target="$1"
out="${COMPARE_OUT:-$PWD/out}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/out/target}"
[ -d node_modules ] || npm ci --silent --ignore-scripts
mkdir -p "$out/bin"
for a in "counter 420 460" "list 720 640" "board 960 660"; do
  set -- $a
  node web.mjs "../../examples/$1" "$out/web-$1"
  title=$(node -p "JSON.parse(require('fs').readFileSync('../../examples/$1/recur.json','utf8')).title")
  # Each program has its own folder for WebView2, like programs of different makers.
  export TAURI_CONFIG="{\"productName\":\"tauri-$1\",\"identifier\":\"dev.recur.compare.$1\",\"build\":{\"frontendDist\":\"$out/web-$1\"},\"app\":{\"windows\":[{\"title\":\"$title\",\"width\":$2,\"height\":$3}]}}"
  cargo build --locked --release --manifest-path tauri/Cargo.toml --features tauri/custom-protocol ${target:+--target "$target"}
  dir="$CARGO_TARGET_DIR/${target:+$target/}release"
  if [ -f "$dir/recur-compare-tauri.exe" ]; then
    cp "$dir/recur-compare-tauri.exe" "$out/bin/tauri-$1.exe"
    [ ! -f "$dir/WebView2Loader.dll" ] || cp "$dir/WebView2Loader.dll" "$out/bin/"
  else
    cp "$dir/recur-compare-tauri" "$out/bin/tauri-$1"
  fi
done
