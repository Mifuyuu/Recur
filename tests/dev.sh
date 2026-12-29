#!/bin/bash
# `recur dev` with a real window and a real keyboard: what is typed stays when the source changes, the
# app starts over with Ctrl+Shift+R, and it can still save its files afterwards.
# Needs an X display, xdotool and a window manager.  usage: tests/dev.sh <recur program>
set -e
recur=$(realpath "$1"); here=$(dirname "$(realpath "$0")"); d=$(mktemp -d); trap 'kill $p 2>/dev/null; rm -rf "$d"' EXIT
cp -r "$here/../examples/todo" "$d/app"
XDG_DATA_HOME=$d/data "$recur" dev "$d/app" > "$d/log" 2>&1 & p=$!
sleep 1.5
w=$(xdotool search --onlyvisible --pid $p | tail -1); xdotool windowfocus --sync $w
say() { grep -q "$1" "$d/log" || { echo "missing in the log: $1"; cat "$d/log"; exit 1; }; }
file="$d/data/recur-todo.dev/files/todos.json"
kept() { grep -q "$1" "$file" || { echo "not saved: $1"; cat "$file"; exit 1; }; }
xdotool type half
sed -i 's/<h1 /<h1 aria-label="x" /' "$d/app/src/App.tsx"; sleep .4; say โค้ดเปลี่ยน
xdotool type done; xdotool key Return; sleep .4
kept halfdone
xdotool type gone; xdotool key ctrl+shift+r; sleep .6
xdotool type after; xdotool key Return; sleep .4
kept halfdone; kept '"after"'
sed -i 's/"width": [0-9]*/"width": 640/' "$d/app/recur.json"; sleep .8; say "recur.json เปลี่ยน"
xdotool getwindowgeometry $w | grep -q "Geometry: 640x"
xdotool type third; xdotool key Return; sleep .4; kept '"third"'
echo "const x = ;" >> "$d/app/src/App.tsx"; sleep .4; say ผิดพลาด; xdotool getwindowname $w | grep -q "1 จุดที่ต้องแก้"
sed -i '$d' "$d/app/src/App.tsx"; sleep .4; ! xdotool getwindowname $w | grep -q "จุดที่ต้องแก้"
if ss -ltnp 2>/dev/null | grep -q "pid=$p,"; then echo "it listens on a port"; exit 1; fi
echo "recur dev: all as it should be"; grep เห็นผล "$d/log"
