#!/bin/bash
# Uses the examples over and over with real keys and clicks, and prints PSS after every round, to see
# whether memory keeps growing. Needs an X display and xdotool.
# RECUR_APPS=<folder with the examples> tests/growth.sh [rounds] [todo|photos|list|primes|biglist|board|notepad|weather]
# ASKED=1 turns assistive technology on first, so that every frame also gives out the screen reader tree
# (needs what tests/screen-reader/run.sh needs).
export LC_ALL=C.UTF-8
if [ -n "$ASKED" ]; then
  if [ -z "$RECUR_OWN_BUS" ]; then RECUR_OWN_BUS=1 exec dbus-run-session -- "$0" "$@"; fi
  bus=$(ls /usr/libexec/at-spi-bus-launcher /usr/lib/at-spi2-core/at-spi-bus-launcher 2>/dev/null | head -1)
  "$bus" --launch-immediately 2>/dev/null & launcher=$!
  trap 'kill $launcher' EXIT
  sleep 1
  for p in IsEnabled ScreenReaderEnabled; do
    gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus --method org.freedesktop.DBus.Properties.Set org.a11y.Status $p "<true>" >/dev/null
  done
fi
rounds="${1:-6}"
# The to-do app saves after every change; keep that away from the person's own list.
XDG_DATA_HOME=$(mktemp -d); export XDG_DATA_HOME
pss() { awk '/^Pss:/ {printf "%.1f", $2/1024}' "/proc/$1/smaps_rollup"; }
start() { "$RECUR_APPS/$1" & pid=$!; sleep 1; for t in $(seq 20); do win=$(xdotool search --onlyvisible --pid $pid | tail -1); [ -n "$win" ] && break; sleep .3; done; [ -n "$win" ] || { echo "$1: no window found, run it again"; kill $pid; exit 1; }; xdotool windowfocus --sync $win; sleep .2; }

todo() {
  start todo
  echo "todo start $(pss $pid)"
  for r in $(seq $rounds); do
    for i in 1 2 3 4 5; do
      # Add a line, select it all once more, then edit and delete the last item from the keyboard:
      # the last buttons before the field, going backwards.
      xdotool type --delay 4 "ทดสอบซ้ำ $r $i"
      xdotool key --delay 8 ctrl+a ctrl+c End Return shift+Tab shift+Tab Return ctrl+a ctrl+v End Return
      # Saving takes the editor away; click the field to go on from there.
      xdotool mousemove --window $win 200 113 click 1
      xdotool key --delay 8 shift+Tab Return
      xdotool mousemove --window $win 200 113 click 1
    done
    xdotool windowsize $win $((540 + r % 5 * 20)) 700; sleep .2; xdotool windowsize $win 520 680; sleep .3
    echo "todo after $((r * 5)) items added, edited and deleted: $(pss $pid)"
  done
  [ -n "$SHOT" ] && import -window $win "$SHOT/todo.png"
  kill $pid
}
photos() {
  start photos
  sleep 1
  echo "photos start $(pss $pid)"
  for r in $(seq $rounds); do
    for x in 70 194 316 440 564 686 70 440; do xdotool mousemove --window $win $x 575 click 1; sleep .12; done
    xdotool windowsize $win 1200 900; sleep .5; xdotool windowsize $win 760 640; sleep .5
    echo "photos after $((r * 8)) changes and $r resizes: $(pss $pid)"
  done
  [ -n "$SHOT" ] && import -window $win "$SHOT/photos.png"
  kill $pid
}
list() {
  start list
  echo "list start $(pss $pid)"
  size=$(xdotool getwindowgeometry $win | sed -n 's/.*Geometry: \([0-9]*\)x.*/\1/p')
  for r in $(seq $rounds); do
    # Add five rows, go to the end and back with the wheel, and walk through some buttons with Tab.
    xdotool mousemove --window $win $((size - 70)) 50 click --repeat 5 --delay 30 1
    xdotool mousemove --window $win 300 400 click --repeat 500 --delay 1 5 click --repeat 500 --delay 1 4
    xdotool key --repeat 20 --delay 10 Tab
    sleep .3
    echo "list after $((r * 5)) added rows and $r trips to the end: $(pss $pid)"
  done
  [ -n "$SHOT" ] && import -window $win "$SHOT/list.png"
  kill $pid
}
primes() {
  start primes
  echo "primes start $(pss $pid)"
  xdotool key Tab
  for r in $(seq $rounds); do
    # Ten commands that finish (each sends hundreds of events) and ten that are cancelled.
    for i in 1 2 3 4 5 6 7 8 9 10; do
      xdotool key --delay 5 ctrl+a; xdotool type --delay 2 1000000; xdotool key Return; sleep .25
      xdotool key --delay 5 ctrl+a; xdotool type --delay 2 4000000000; xdotool key Return; sleep .05
      xdotool mousemove --window $win 445 102 click 1; sleep .05
      xdotool mousemove --window $win 200 102 click 1
    done
    sleep .3
    echo "primes after $((r * 20)) commands: $(pss $pid)"
  done
  [ -n "$SHOT" ] && import -window $win "$SHOT/primes.png"
  kill $pid
}
biglist() {
  start biglist
  echo "biglist start $(pss $pid)"
  for r in $(seq $rounds); do
    # Through thousands of rows and back, a search, some buttons with Tab, and a copy of a few screens.
    xdotool mousemove --window $win 300 300 click --repeat 400 --delay 2 5
    xdotool mousemove --window $win 300 200 mousedown 1 mousemove --window $win 300 500 mouseup 1 key ctrl+c
    xdotool mousemove --window $win 300 45 click 1 type --delay 4 "มาลี"; xdotool key ctrl+a BackSpace
    xdotool key --repeat 20 --delay 8 Tab
    xdotool mousemove --window $win 300 300 click --repeat 400 --delay 2 4
    sleep .3
    echo "biglist after $((r * 800)) turns of the wheel: $(pss $pid)"
  done
  [ -n "$SHOT" ] && import -window $win "$SHOT/biglist.png"
  kill $pid
}
board() {
  start board
  echo "board start $(pss $pid)"
  a=$(awk '{print $14 + $15}' /proc/$pid/stat); t=$(date +%s%N)
  for r in $(seq $rounds); do
    # Cards that rise and sink all the time; measured in the middle of it.
    for i in 1 2 3 4 5 6 7 8; do for x in 170 480 790; do xdotool mousemove --window $win $x 160; sleep .07; done; done
    echo "board during $((r * 24)) transitions: $(pss $pid)"
  done
  b=$(awk '{print $14 + $15}' /proc/$pid/stat); e=$(date +%s%N)
  echo "board used $(( (b - a) * 1000 / ((e - t) / 10000000) / 10 ))% of one processor meanwhile"
  xdotool mousemove --window $win 5 600; sleep 1
  echo "board after them: $(pss $pid)"
  [ -n "$SHOT" ] && import -window $win "$SHOT/board.png"
  kill $pid
}
weather() {
  start weather
  xdotool windowmove $win 0 0
  echo "weather start $(pss $pid)"
  for r in $(seq $rounds); do
    # Every city, a refresh, and the window narrow and wide again, while everything moves.
    for i in 1 2 3; do
      for y in 95 140 48; do xdotool mousemove --window $win 100 $y click 1; sleep .15; done
      xdotool mousemove --window $win 760 442 click 1; sleep .1
    done
    xdotool windowsize $win 420 760; sleep .4; xdotool windowsize $win 1200 800; sleep .4; xdotool windowsize $win 880 620; sleep .4
    echo "weather after $((r * 9)) cities and $r trips through small and large windows: $(pss $pid)"
  done
  [ -n "$SHOT" ] && import -window $win "$SHOT/weather.png"
  kill $pid
}
notepad() {
  start notepad
  echo "notepad start $(pss $pid)"
  xdotool type --delay 4 "ภาษาไทย English"
  echo "notepad with Thai and English: $(pss $pid)"
  xdotool type --delay 30 "你好 日本語 "
  sleep .3; echo "notepad with letters from fonts of the system: $(pss $pid)"
  xdotool type --delay 30 "😀🎉"
  sleep .3; echo "notepad with emoji: $(pss $pid)"
  for r in $(seq $rounds); do
    for i in 1 2 3 4 5; do xdotool type --delay 3 "บรรทัดที่ $r $i ยาวพอสมควร"; xdotool key Return; done
    xdotool key ctrl+a ctrl+c End ctrl+v ctrl+z
    echo "notepad after $((r * 5)) lines: $(pss $pid)"
  done
  [ -n "$SHOT" ] && import -window $win "$SHOT/notepad.png"
  kill $pid
}
for app in ${2:-todo photos list primes biglist board notepad weather}; do $app; done
