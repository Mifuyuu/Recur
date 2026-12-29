#!/bin/bash
# How long the window takes to show a click, with nothing to do and while native commands work as hard
# as they can. Needs an X display with a window manager, xdotool, gcc, libx11-dev and libxtst-dev.
# RECUR_APPS=<folder with primes> tests/latency/run.sh [clicks]
set -e
work=$(mktemp -d)
gcc -O2 "$(dirname "$0")/press.c" -o "$work/press" -lX11 -lXtst
export XDG_DATA_HOME="$work/data"
# ONE_CPU=1 gives the whole program a single processor, which the work and the window then share.
${ONE_CPU:+taskset -c 0} "$RECUR_APPS/primes" & pid=$!
trap 'kill $pid 2>/dev/null; rm -rf "$work"' EXIT
sleep 1
win=$(xdotool search --onlyvisible --pid $pid | tail -1)
xdotool windowfocus --sync "$win"
press() { "$work/press" "$win" 260 ${TAP_Y:-327} 200 305 120 40 "${1:-100}"; }
cpu() { awk '{print $14 + $15}' /proc/$pid/stat; }
echo "idle:    $(press $1)"
# Count to 4,000 million: far longer than this script runs.
xdotool key Tab ctrl+a; xdotool type 4000000000; xdotool key Return
sleep .5
a=$(cpu); s=$(date +%s%N)
echo "working: $(press $1)"
b=$(cpu); e=$(date +%s%N)
echo "the program used $(( (b - a) * 1000 / ((e - s) / 10000000) / 10 ))% of one processor meanwhile"
[ -n "$SHOT" ] && import -window "$win" "$SHOT"
grep -E "Threads" /proc/$pid/status
