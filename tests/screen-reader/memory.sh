#!/bin/bash
# What it costs when some program asks for the screen reader tree: PSS in MB (median of three) of the
# four examples, just opened and after use, with nobody asking and with assistive technology turned on.
# RECUR_APPS=<folder with the built examples> [OLD_APPS=<other build>] tests/screen-reader/memory.sh
# Needs what run.sh needs.
if [ -z "$RECUR_OWN_BUS" ]; then RECUR_OWN_BUS=1 exec dbus-run-session -- "$0" "$@"; fi
bus=$(ls /usr/libexec/at-spi-bus-launcher /usr/lib/at-spi2-core/at-spi-bus-launcher 2>/dev/null | head -1)
"$bus" --launch-immediately 2>/dev/null & launcher=$!
trap 'kill $launcher' EXIT
sleep 1
ask() {
  for p in IsEnabled ScreenReaderEnabled; do
    gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus --method org.freedesktop.DBus.Properties.Set org.a11y.Status $p "<$1>" >/dev/null
  done
}
pss() { awk '/^Pss:/ {printf "%.1f", $2/1024}' "/proc/$1/smaps_rollup"; }
once() {
  "$1/$2" 2>/dev/null & pid=$!
  sleep 1.8
  idle=$(pss $pid)
  win=$(xdotool search --onlyvisible --pid $pid | tail -1)
  # To the end and back, twice, and through the buttons with Tab.
  xdotool windowfocus --sync $win mousemove --window $win 300 400 click --repeat 500 --delay 1 5 click --repeat 500 --delay 1 4 \
    click --repeat 500 --delay 1 5 click --repeat 500 --delay 1 4 key --repeat 20 --delay 10 Tab
  sleep .6
  echo "$idle $(pss $pid)"
  kill $pid; wait $pid 2>/dev/null
}
median() { sort -n | sed -n 2p; }
for on in false true; do
  ask $on
  for app in ${ONLY:-counter list todo photos}; do
    for dir in "$RECUR_APPS" $OLD_APPS; do
      runs=$(for i in 1 2 3; do once "$dir" $app; done)
      echo "asked=$on $app $dir: idle $(echo "$runs" | cut -d' ' -f1 | median), used $(echo "$runs" | cut -d' ' -f2 | median)"
    done
  done
done
