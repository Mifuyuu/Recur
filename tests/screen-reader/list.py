"""Walks the 1,000-row example to its end through AT-SPI, the way a screen reader does: by asking for
the last row it knows of to be scrolled into view. Then checks what is said when Tab moves the focus
to a row far off screen."""
import functools, subprocess, sys, time
import pyatspi
from gi.repository import GLib
print = functools.partial(print, flush=True)
pyatspi.setTimeout(1500, 3000)
app = subprocess.Popen([sys.argv[1]])
time.sleep(1.5)

def pump(s):
    end = time.time() + s
    c = GLib.MainContext.default()
    while time.time() < end:
        while c.pending(): c.iteration(False)
        time.sleep(.01)
def pss():
    return next(int(l.split()[1]) / 1024 for l in open(f"/proc/{app.pid}/smaps_rollup") if l.startswith("Pss:"))
def find(n, role):
    if n.getRoleName() == role: return n
    for c in n:
        r = c and find(c, role)
        if r: return r
def place(n):
    a = dict(x.split(":", 1) for x in n.getAttributes())
    return int(a["posinset"]), int(a["setsize"])

try:
    me = None
    for _ in range(20):
        me = next((a for a in pyatspi.Registry.getDesktop(0) if a and a.get_process_id() == app.pid and a.childCount), None)
        if me: break
        time.sleep(.3)
    rows = find(me, "list")
    print(f"{rows.childCount} of {place(rows[0])[1]} rows given out, PSS {pss():.1f} MB")
    assert place(rows[0]) == (1, 1000)
    reached = steps = 0
    while reached < 1000:
        last = rows[rows.childCount - 1]
        n, size = place(last)
        assert size == 1000 and n > reached, (n, reached)
        reached = n
        last.queryComponent().scrollTo(pyatspi.SCROLL_ANYWHERE) if hasattr(pyatspi, "SCROLL_ANYWHERE") else last.scroll_to(6)
        steps += 1
        pump(.08)
    print(f"row 1000 reached in {steps} steps: {rows[rows.childCount - 1].name!r}, PSS {pss():.1f} MB")

    # Back to the top, then Shift+Tab from the start goes to the last button of the last row.
    win = subprocess.run(f"xdotool search --onlyvisible --pid {app.pid} | tail -1", shell=True, capture_output=True, text=True).stdout.strip()
    subprocess.run(f"xdotool windowfocus --sync {win} mousemove --window {win} 300 400 click --repeat 600 --delay 1 4", shell=True)
    pump(.5)
    assert place(rows[0])[0] == 1
    said = []
    pyatspi.Registry.registerEventListener(lambda e: said.append((e.source.name, e.source.getRoleName(), e.source.parent.name)) if e.detail1 else None, "object:state-changed:focused")
    subprocess.run(["xdotool", "key", "shift+Tab"])
    pump(.8)
    print("focus moved to", said[-1])
    assert said[-1][0] == "ลบ" and "1000" in said[-1][2]
    print("far rows can be reached and are announced")
finally:
    app.kill()
