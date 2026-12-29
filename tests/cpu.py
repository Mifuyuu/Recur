"""How much of a processor an app uses while nothing or something moves, and how long a frame takes.
usage: cpu.py <folder with programs> [seconds]    Needs an X display of at least 3840x2160 and xdotool.
Every line: app, what happens, window size, ms of processor time per second, frames per second, ms per
frame (median and 95 %), how much of the window a frame draws, and PSS in MB while it goes on."""
import os, re, statistics, subprocess, sys, tempfile, time

apps, seconds = sys.argv[1], float(sys.argv[2]) if len(sys.argv) > 2 else 4
only = os.environ.get("ONLY", "").split(",") if os.environ.get("ONLY") else None
tick = os.sysconf("SC_CLK_TCK")
# app, what is clicked (x from the left, or from the right if negative), what it is called
cases = [
    ("weather", None, "sun turns, cloud drifts"), ("weather", (100, 95), "rain"), ("weather", (100, -36), "stopped"),
    ("board", None, "nothing moves"), ("album", None, "nothing moves"), ("todo", None, "nothing moves"), ("counter", None, "nothing moves"),
    ("whole", None, "nothing moves"), ("whole", "corner", "one icon turns"), ("whole", "run", "60 cards slide"),
    ("whole", "slide", "whole page slides"), ("whole", "fade", "whole page fades"), ("whole", "plain", "whole page changes colour"),
]
sizes = [None, (1920, 1080), (3840, 2160)]

def sh(*a):
    return subprocess.run(a, capture_output=True, text=True).stdout.strip()
def used(pid):
    f = open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()
    return (int(f[11]) + int(f[12])) * 1000 / tick
def pss(pid):
    return int(re.search(r"^Pss:\s+(\d+)", open(f"/proc/{pid}/smaps_rollup").read(), re.M)[1]) / 1024

for app, click, name in cases:
    path = os.path.join(apps, app)
    if not os.path.exists(path) or only and app not in only:
        continue
    for size in sizes if app in ("weather", "whole") else [None]:
        log = tempfile.TemporaryFile("w+")
        env = dict(os.environ, RECUR_TRACE="1", XDG_DATA_HOME=tempfile.mkdtemp())
        p = subprocess.Popen([path], stderr=log, env=env)
        win = ""
        for _ in range(50):
            time.sleep(0.1)
            win = sh("xdotool", "search", "--onlyvisible", "--pid", str(p.pid)).split("\n")[-1]
            if win:
                break
        sh("xdotool", "windowmove", win, "0", "0")
        if size:
            sh("xdotool", "windowsize", "--sync", win, *map(str, size))
        time.sleep(0.6)
        g = dict(l.split("=") for l in sh("xdotool", "getwindowgeometry", "--shell", win).split("\n") if "=" in l)
        w, h = int(g["WIDTH"]), int(g["HEIGHT"])
        if isinstance(click, str):
            # The buttons of `whole` stand in a row, 80 px apart.
            order = ["plain", "slide", "fade", "run", "corner", "none"]
            click_at = (16 + 36 + order.index(click) * 80, 30)
        else:
            click_at = click
        if click_at:
            x, y = click_at
            sh("xdotool", "mousemove", "--window", win, str(x), str(y if y >= 0 else h + y), "click", "1")
            sh("xdotool", "mousemove", "--window", win, str(w // 2), str(h - 5))
        time.sleep(1.2)
        log.seek(0, 2); start = log.tell(); a, t = used(p.pid), time.time()
        time.sleep(seconds)
        b, took = used(p.pid), time.time() - t
        mem = pss(p.pid)
        log.seek(start)
        frames = re.findall(r"frame (\d+)x(\d+)(?: \(only (\d+)x(\d+)\))? in ([\d.]+) ms", log.read())
        times = sorted(float(f[4]) for f in frames)
        part = statistics.mean((int(f[2]) * int(f[3]) if f[2] else int(f[0]) * int(f[1])) / (int(f[0]) * int(f[1])) for f in frames) * 100 if frames else 0
        speed = f"{len(frames) / took:4.0f} frames/s  {statistics.median(times):6.2f} / {times[int(len(times) * 0.95)]:6.2f} ms  {part:5.1f}% of window" if frames else "   0 frames/s"
        print(f"{app:8} {name:26} {w}x{h}  {(b - a) / took:6.1f} ms/s  {mem:5.1f} MB  {speed}", flush=True)
        p.terminate(); p.wait()
