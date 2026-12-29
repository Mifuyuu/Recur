#!/bin/bash
# Makes what people need to try an update by hand: two versions of the album, the signed description of the
# second, and a way to give them out on this computer only. The key is made here and gone at the end.
# tests/installer/album.sh <folder>     (RECUR = the recur command, if not in PATH)
set -e
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../.." && pwd)
to=$(mkdir -p "$1" && cd "$1" && pwd); export RECUR_HOME="${RECUR_HOME:-$root}"
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
"${RECUR:-recur}" key "$work/demo.key" > "$work/key.txt"
public=$(sed -n 's/^  "key": "\(.*\)"$/\1/p' "$work/key.txt")
cp -r "$root/examples/album" "$work/album"
sed -i "s/\"key\": \".*\"/\"key\": \"$public\"/" "$work/album/recur.json"
"${RECUR:-recur}" installer "$work/album" --out "$to/album-1.0.0-setup.exe"
sed -i 's/"version": "1.0.0"/"version": "1.1.0"/' "$work/album/recur.json"
"${RECUR:-recur}" update "$work/album" --key "$work/demo.key" --notes "ลองอัปเดตจากในแอป" --out "$to/album-1.1.0-setup.exe"
printf '@echo off\r\nrem Gives the files in this folder to the album, on this computer only.\r\ncd /d "%%~dp0"\r\n..\\recur-check.exe --serve .\r\n' > "$to/serve.cmd"
