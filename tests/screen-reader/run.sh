#!/bin/sh
# tests/screen-reader/run.sh <the built to-do example> [<the built list example>]
# Needs an X display, xdotool, at-spi2-core, dbus-run-session, gdbus and python3-pyatspi (PYTHON picks the interpreter).
set -e
here="$(cd "$(dirname "$0")" && pwd)"
if [ -z "$RECUR_OWN_BUS" ]; then
  RECUR_OWN_BUS=1 exec dbus-run-session -- "$0" "$@"
fi
bus=$(ls /usr/libexec/at-spi-bus-launcher /usr/lib/at-spi2-core/at-spi-bus-launcher 2>/dev/null | head -1)
"$bus" --launch-immediately & launcher=$!
trap 'kill $launcher' EXIT
sleep 1
for p in IsEnabled ScreenReaderEnabled; do
  gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus --method org.freedesktop.DBus.Properties.Set org.a11y.Status $p "<true>" >/dev/null
done
"${PYTHON:-python3}" "$here/read.py" "$1"
[ -z "$2" ] || "${PYTHON:-python3}" "$here/list.py" "$2"
