#!/bin/bash
# Makes what recur-check.exe tries out, and recur-check.exe itself: two versions of a small app's installer,
# the apps that try the network and pictures, and an app that updates itself with files of every bad kind.
# The keys that sign those files are made here and gone at the end. They are of no use to anyone.
# tests/installer/build.sh <folder to put them in>     (RECUR = the recur command, if not in PATH)
set -e
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../.." && pwd)
to=$(mkdir -p "$1/check" && cd "$1" && pwd)
export RECUR_HOME="${RECUR_HOME:-$root}"
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
for v in 1.0.0 1.1.0; do
  rm -rf "$work/check"; cp -r "$here/app" "$work/check"
  sed -i "s/1\.0\.0/$v/" "$work/check/recur.json" "$work/check/src/version.ts"
  "${RECUR:-recur}" installer "$work/check" --out "$to/check/check-$v-setup.exe"
done
# The same app under another name, as if its folder and title had changed.
mv "$work/check" "$work/renamed"; sed -i "s/1\.1\.0/1.2.0/; s/\"title\": .*/\"title\": \"ชื่อใหม่\",/" "$work/renamed/recur.json"
"${RECUR:-recur}" installer "$work/renamed" --out "$to/check/renamed-1.2.0-setup.exe"
"${RECUR:-recur}" build "$here/../netcheck" --out "$to/check/net.exe" --target x86_64-pc-windows-gnu
"${RECUR:-recur}" build "$here/../picturecheck" --out "$to/check/pictures.exe" --target x86_64-pc-windows-gnu
"${RECUR:-recur}" build "$here/../barcheck" --out "$to/check/bar.exe" --target x86_64-pc-windows-gnu
cp "$here"/../files/{a.jpg,a.png,a.webp,a.gif} "$to/check/"

# maker: the one that the app knows. stranger: somebody else.
for k in maker stranger; do "${RECUR:-recur}" key "$work/$k.key" > "$work/$k.txt"; done
public() { sed -n 's/^  "key": "\(.*\)"$/\1/p' "$work/$1.txt"; }
up="$to/check/update"; mkdir -p "$up"
# <name of the description> <version> <key> [another id]
offer() {
  rm -rf "$work/self"; cp -r "$here/../updatecheck" "$work/self"
  sed -i "s/KEY/$(public "$3")/; s/1\.0\.0/$2/" "$work/self/recur.json"
  [ -z "$4" ] || sed -i "s/recur-update-check/$4/" "$work/self/recur.json"
  "${RECUR:-recur}" update "$work/self" --key "$work/$3.key" --notes "ทดสอบ" --out "$work/out/self-$2-setup.exe" > /dev/null
  mv "$work/out/update.txt" "$up/$1.txt"
}
mkdir -p "$work/out"
offer first 1.0.0 maker; mv "$work/out/self-1.0.0-setup.exe" "$up/"
offer good 1.1.0 maker; mv "$work/out/self-1.1.0-setup.exe" "$up/"
offer older 0.9.0 maker
offer stranger 1.1.0 stranger
offer other 1.1.0 maker recur-another-app
# Signed all right, but the setup program inside is the old one.
rm -rf "$work/self"; cp -r "$here/../updatecheck" "$work/self"; sed -i "s/KEY/$(public maker)/; s/1\.0\.0/1.1.0/" "$work/self/recur.json"
"${RECUR:-recur}" update "$work/self" --key "$work/maker.key" --setup "$up/self-1.0.0-setup.exe" > /dev/null
mv "$up/update.txt" "$up/mixed.txt"; rm "$up/first.txt"

cargo build -q --release --manifest-path "$root/Cargo.toml" --target x86_64-pc-windows-gnu -p recur-measure --features recur-measure/certificate
cp "${CARGO_TARGET_DIR:-$root/target}"/x86_64-pc-windows-gnu/release/{recur-check,recur-measure}.exe "$to/"
