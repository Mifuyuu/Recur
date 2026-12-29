#!/usr/bin/env python3
"""Tries the installer in Wine, on Linux: first recur-check.exe, then what goes wrong in real life.

  tests/installer/build.sh OUT && tests/installer/wine.py OUT [--pictures FOLDER] [--thai]

Needs wine, Xvfb (or an X display), xdotool and openbox. Uses a Wine folder of its own, so it touches
nothing of yours. Wine is not Windows: run recur-check.exe on real Windows as well.
"""
import http.server, os, random, re, shutil, signal, subprocess, sys, tempfile, threading, time
from pathlib import Path

out = Path(sys.argv[1]).resolve()
pictures = Path(sys.argv[sys.argv.index("--pictures") + 1]) if "--pictures" in sys.argv else None
one, two = (out / "check" / f"check-{v}-setup.exe" for v in ("1.0.0", "1.1.0"))
renamed = out / "check" / "renamed-1.2.0-setup.exe"
top = Path(tempfile.mkdtemp(prefix="recur-wine-"))
env = {k: v for k, v in os.environ.items() if k not in ("TMPDIR", "DISPLAY", "WAYLAND_DISPLAY")}
env |= {"WINEPREFIX": str(top / "wine"), "WINEDEBUG": "-all", "WINEDLLOVERRIDES": "mscoree,mshtml,winemenubuilder.exe=", "LC_ALL": "th_TH.UTF-8" if "--thai" in sys.argv else "C.UTF-8", "DISPLAY": ":78"}
started = [subprocess.Popen(["Xvfb", ":78", "-screen", "0", "1280x900x24"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)]
time.sleep(1)
started.append(subprocess.Popen(["openbox"], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))

ID, NAME = "recur-install-check", "ทดสอบตัวติดตั้ง Recur"
KEY = rf"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\{ID}"
SETUP, REMOVE = " setup$|^ติดตั้ง ", "^Uninstall |^ถอนการติดตั้ง "
bad = 0


def sh(*a):
    """Runs a program. What it says goes through a file: Wine's own helpers would keep a pipe open."""
    with tempfile.TemporaryFile() as f:
        r = subprocess.run([str(x) for x in a], env=env, stdin=subprocess.DEVNULL, stdout=f, stderr=subprocess.DEVNULL, timeout=120)
        f.seek(0)
        r.stdout = f.read().decode(errors="replace")
        return r


def wine(*a):
    """The code a program ends with."""
    return sh("wine", *a).returncode


def start(*a):
    return subprocess.Popen(["wine", *map(str, a)], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


clock = time.time()


def check(what, ok, more=""):
    global bad
    bad += not ok
    print(f"{time.time() - clock:5.0f}s " + ("ok    " if ok else "WRONG ") + what + ("" if ok else f"  [{more}]"), flush=True)


def until(f, seconds=15):
    end = time.time() + seconds
    while time.time() < end:
        if f():
            return True
        time.sleep(0.1)
    return False


def reg(name):
    r = sh("wine", "reg", "query", KEY, "/v", name).stdout
    return next((l.split("REG_SZ", 1)[1].strip() for l in r.splitlines() if "REG_SZ" in l), None)


def window(title):
    """The newest window whose title holds this."""
    r = sh("xdotool", "search", "--onlyvisible", "--name", title).stdout.split()
    return r[-1] if r else None


def shot(name):
    if pictures:
        pictures.mkdir(parents=True, exist_ok=True)
        w = sh("xdotool", "getactivewindow").stdout.strip()
        sh("import", "-window", w or "root", pictures / f"{name}.png")


def key(*k):
    time.sleep(0.6)
    sh("xdotool", "key", "--delay", "80", *k)


try:
    sh("wineboot", "-i")
    # Stays up between programs, which makes each of them start sooner.
    subprocess.run(["wineserver", "-p"], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    home = next(p for p in (top / "wine/drive_c/users").iterdir() if p.name != "Public")
    local, start_menu = home / "AppData/Local", home / "AppData/Roaming/Microsoft/Windows/Start Menu/Programs"
    app, data = local / "Programs" / ID, local / ID
    exe, un = app / "check.exe", app / "uninstall.exe"
    link = start_menu / f"{NAME}.lnk"
    links = lambda: [n for n in names(start_menu) if n.endswith(".lnk")]
    names = lambda d: sorted(p.name for p in d.iterdir()) if d.exists() else []

    for part in ("--installer", "--pictures", "--update"):
        r = sh("wine", out / "recur-check.exe", "--auto", part)
        print(r.stdout.strip().split("ระหว่างนี้ไม่ต้องกดอะไร")[-1].strip())
        check(f"recur-check.exe {part}", r.returncode == 0, r.returncode)
    # In a desktop of Wine's own: a window manager of Linux would have its own ideas about where windows go.
    results = out / "results-check.txt"
    for dpi in (96, 144):
        sh("wine", "reg", "add", r"HKCU\Control Panel\Desktop", "/v", "LogPixels", "/t", "REG_DWORD", "/d", dpi, "/f")
        subprocess.run(["wineserver", "-k"], env=env)
        subprocess.run(["wineserver", "-p"], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        results.unlink(missing_ok=True)
        start("explorer", f"/desktop=bar{dpi},1280x900", "Z:" + str(out / "recur-check.exe").replace("/", "\\"), "--auto", "--bar")
        until(lambda: results.exists() and results.stat().st_size > 0, 90)
        said = results.read_text("utf-8-sig") if results.exists() else ""
        check(f"recur-check.exe --bar at {dpi} dpi", "ผ่าน 18 จาก 18" in said and f"{dpi * 100 // 96}%" in said, said[-1500:])
        sh("wine", "reg", "add", r"HKCU\Control Panel\Desktop", "/v", "LogPixels", "/t", "REG_DWORD", "/d", "96", "/f")
    subprocess.run(["wineserver", "-k"], env=env)
    subprocess.run(["wineserver", "-p"], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    left = [p for p in (local / "Temp").glob("recur-uninstall-*.exe")]
    check("only one moved uninstaller stays among the temporary files", len(left) <= 1, left)

    # What each version looks like once it is installed.
    wine(one, "--silent"); first = exe.read_bytes()
    wine(two, "--silent"); second = exe.read_bytes()
    check("the versions differ", first != second)

    # A download that went bad.
    wine(one, "--silent", "--allow-older")
    hurt = bytearray(two.read_bytes())
    hurt[len(hurt) // 2] ^= 1
    (top / "hurt.exe").write_bytes(hurt)
    c = wine(top / "hurt.exe", "--silent")
    check("a damaged setup program changes nothing", c == 5 and exe.read_bytes() == first and reg("DisplayVersion") == "1.0.0" and names(app) == ["check.exe", "uninstall.exe"], (c, names(app)))

    # A full disk. The app's folder is moved to a very small one.
    small = top / "small"
    small.mkdir()
    if subprocess.run(["mount", "-t", "tmpfs", "-o", "size=5m", "none", small], capture_output=True).returncode == 0:
        try:
            keep = local / "Programs.keep"
            (local / "Programs").rename(keep)
            shutil.copytree(keep, small, dirs_exist_ok=True)
            (local / "Programs").symlink_to(small)
            c = wine(two, "--silent", "--log", top / "full.txt")
            check("a full disk changes nothing", c == 5 and exe.read_bytes() == first and names(app) == ["check.exe", "uninstall.exe"], (c, names(app), (top / "full.txt").read_text()))
            (local / "Programs").unlink()
            keep.rename(local / "Programs")
        finally:
            subprocess.run(["umount", small])
    else:
        print("skipped: a full disk (needs the right to mount)")

    # Stopped at any moment, the app is whole, old or new, and the next setup cleans up.
    rounds, seen, torn = 24, {"old": 0, "new": 0, "halfway": 0}, []
    wine(one, "--silent", "--allow-older")
    for i in range(rounds):
        p = start(two, "--silent")
        # From the moment that the first new file shows up until a little after the end.
        end = time.time() + 10
        while not (app / "check.exe.recur-new").exists() and p.poll() is None and time.time() < end:
            pass
        time.sleep(random.choice([0, 0.002, 0.005, 0.01, 0.02, 0.04]))
        p.kill(); p.wait()
        seen["halfway"] += names(app) != ["check.exe", "uninstall.exe"]
        b = exe.read_bytes() if exe.exists() else b""
        if b not in (first, second):
            torn.append(len(b))
        seen["new" if b == second else "old"] += 1
        c = wine(one, "--silent", "--allow-older")
        if c or exe.read_bytes() != first or names(app) != ["check.exe", "uninstall.exe"]:
            torn.append((c, names(app)))
    check(f"killed {rounds} times during an update: {seen}", not torn, torn)

    # A copy that runs from somewhere else keeps its data.
    shutil.copy(exe, top / "loose.exe")
    p = start(top / "loose.exe")
    until(lambda: (data / "files/opens.json").exists() and window(NAME))
    c = wine(un, "--silent", "--delete-data")
    check("data in use by another copy is not deleted", c == 3 and (data / "files/opens.json").exists() and exe.exists(), c)
    sh("pkill", "-f", "loose.exe"); p.wait()

    # Two at once.
    p = start(two)
    until(lambda: window(SETUP))
    c = wine(one, "--silent", "--allow-older")
    check("a second setup of the same app waits its turn", c == 6, c)
    # Through the windows, with the app open. Enter takes the first button each time.
    shot("update")
    opened = start(exe)
    until(lambda: sh("pgrep", "-f", "Programs.*check.exe").stdout)
    time.sleep(1.5)
    w = window(SETUP)
    sh("xdotool", "windowactivate", "--sync", w); key("Return")
    time.sleep(1); shot("app-open"); key("Return")
    ok = until(lambda: reg("DisplayVersion") == "1.1.0")
    ok = ok and until(lambda: opened.poll() is not None)
    check("updates through its windows, and closes the app", ok and exe.read_bytes() == second, reg("DisplayVersion"))
    time.sleep(1); shot("done"); key("Escape")
    check("the last window closes", until(lambda: p.poll() is not None), "")
    check("with code 0", p.returncode == 0, p.returncode)

    p = start(one); until(lambda: window(SETUP)); time.sleep(1); shot("older"); key("Escape"); p.wait(15)
    check("Esc cancels", p.returncode == 1 and reg("DisplayVersion") == "1.1.0", p.returncode)

    p = start(un); until(lambda: window(REMOVE)); time.sleep(1)
    w = window(REMOVE)
    # By keyboard: where the box stands depends on how the fonts here break the lines.
    sh("xdotool", "windowactivate", "--sync", w); key("shift+Tab", "space")
    time.sleep(0.5); shot("uninstall"); key("Tab", "Return")
    ok = until(lambda: not app.exists())
    time.sleep(1); shot("uninstalled"); key("Return"); p.wait(15)
    check("uninstalls through its windows, with the data", ok and p.returncode == 0 and not data.exists() and not link.exists(), (p.returncode, names(app), names(data)))

    # An app that updates itself, stopped at any moment: the app, or the setup program that it started.
    up, own_id = out / "check/update", "recur-update-check"
    app2, data2 = local / "Programs" / own_id, local / own_id
    wine(up / "self-1.1.0-setup.exe", "--silent"); new2 = (app2 / "self.exe").read_bytes()
    wine(up / "self-1.0.0-setup.exe", "--silent", "--allow-older"); old2 = (app2 / "self.exe").read_bytes()
    good = {"/update.txt": (up / "good.txt").read_bytes(), "/self-1.1.0-setup.exe": (up / "self-1.1.0-setup.exe").read_bytes()}
    slow = [0]

    class Maker(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            b = good.get(self.path, b"")
            self.send_response(200 if b else 404); self.send_header("Content-Length", str(len(b))); self.end_headers()
            try:
                for i in range(0, len(b), 100_000):
                    self.wfile.write(b[i:i + 100_000]); time.sleep(slow[0])
            except OSError:
                pass

        def log_message(self, *a):
            pass

    maker = http.server.ThreadingHTTPServer(("127.0.0.1", 47836), Maker)
    threading.Thread(target=maker.serve_forever, daemon=True).start()
    version2 = lambda: re.sub(r"\s", "", (data2 / "files/result.json").read_text()) if (data2 / "files/result.json").exists() else ""
    seen, torn = {"old": 0, "new": 0}, []
    for i in range(18):
        shutil.rmtree(data2, ignore_errors=True)
        slow[0] = 0.03 if i % 3 == 0 else 0
        p = start(app2 / "self.exe")
        if i % 3 == 0:
            # While the file is on its way.
            until(lambda: names(data2 / "update"), 10)
            time.sleep(random.uniform(0, 0.4))
            sh("pkill", "-9", "-f", "self.exe")
        else:
            # The app has closed, and the files are being exchanged. `pkill` would take too long to start.
            end = time.time() + 10
            while not (app2 / "self.exe.recur-new").exists() and time.time() < end:
                pass
            time.sleep(random.choice([0, 0.002, 0.005, 0.01, 0.02]))
            for d in Path("/proc").glob("[0-9]*"):
                try:
                    if b"setup-1.1.0-" in (d / "cmdline").read_bytes():
                        os.kill(int(d.name), signal.SIGKILL)
                except OSError:
                    pass
        time.sleep(0.5)
        sh("pkill", "-9", "-f", "self.exe"); p.wait()
        b = (app2 / "self.exe").read_bytes() if (app2 / "self.exe").exists() else b""
        if b not in (old2, new2):
            torn.append((i, len(b)))
        seen["new" if b == new2 else "old"] += 1
        # The next update works, whatever was left. An app that is new already has nothing to do.
        if b == old2:
            slow[0] = 0
            shutil.rmtree(data2, ignore_errors=True) if i % 2 else None
            shutil.rmtree(data2 / "files", ignore_errors=True)
            p = start(app2 / "self.exe")
            if not until(lambda: '"version":"1.1.0"' in version2(), 20):
                torn.append((i, version2()))
            time.sleep(0.3)
            sh("pkill", "-9", "-f", "self.exe"); p.wait()
        if names(app2) != ["self.exe", "uninstall.exe"] and b == old2:
            torn.append((i, names(app2)))
        wine(up / "self-1.0.0-setup.exe", "--silent", "--allow-older")
    check(f"killed 18 times while an app updated itself: {seen}", not torn, torn)
    # No room for the new version: the old one comes back, and opens again.
    small.mkdir(exist_ok=True)
    if subprocess.run(["mount", "-t", "tmpfs", "-o", "size=5m", "none", small], capture_output=True).returncode == 0:
        try:
            shutil.rmtree(data2, ignore_errors=True)
            keep = local / "Programs.keep"
            (local / "Programs").rename(keep)
            shutil.copytree(keep / own_id, small / own_id)
            (local / "Programs").symlink_to(small)
            good.clear()
            c = wine(up / "self-1.1.0-setup.exe", "--silent", "--from-app")
            opened = until(lambda: '"version":"1.0.0"' in version2(), 10)
            check("an update without room puts the old version back, and opens it", c == 5 and opened and (app2 / "self.exe").read_bytes() == old2 and names(app2) == ["self.exe", "uninstall.exe"], (c, opened, names(app2), version2()))
            sh("pkill", "-9", "-f", "self.exe"); time.sleep(0.5)
            (local / "Programs").unlink()
            keep.rename(local / "Programs")
        finally:
            subprocess.run(["umount", small])
    c = wine(up / "self-1.0.0-setup.exe", "--silent", "--from-app")
    check("a setup program that an app started does not install the same version again", c == 4 and not sh("pgrep", "-f", "self.exe").stdout.strip(), c)
    maker.shutdown()

    c = wine(app2 / "uninstall.exe", "--silent", "--delete-data")
    check("and the app goes away whole", c == 0 and not app2.exists() and not data2.exists(), (c, names(app2), names(data2)))

    # Names that others use.
    sh("wine", "reg", "add", KEY, "/v", "DisplayName", "/d", "Someone else", "/f")
    c = wine(one, "--silent")
    check("does not take over the entry of another program", c == 5 and reg("DisplayName") == "Someone else" and not app.exists(), c)
    sh("wine", "reg", "delete", KEY, "/f")
    link.write_bytes(b"theirs")
    c = wine(one, "--silent")
    own = start_menu / f"{NAME} ({ID}).lnk"
    check("does not take over the shortcut of another program", c == 0 and link.read_bytes() == b"theirs" and own.exists(), (c, links()))
    precious = home / "precious.lnk"
    precious.write_bytes(b"x")
    sh("wine", "reg", "add", KEY, "/v", "RecurShortcut", "/d", r"C:\users\%s\precious.lnk" % home.name, "/f")
    sh("wine", "reg", "add", KEY, "/v", "RecurExe", "/d", r"..\..\..\precious.lnk", "/f")
    (app / "mine.txt").write_text("x")
    c = wine(un, "--silent")
    check("removes only what is its own", c == 0 and precious.exists() and link.exists() and names(app) == ["mine.txt"], (c, names(app)))
    (app / "mine.txt").unlink(); app.rmdir(); link.unlink(); own.unlink(missing_ok=True)

    if renamed.exists():
        wine(one, "--silent")
        c = wine(renamed, "--silent")
        check("a new name replaces the old file and shortcut", c == 0 and names(app) == ["renamed.exe", "uninstall.exe"] and links() == ["ชื่อใหม่.lnk"], (c, names(app), links()))
        wine(un, "--silent")
        check("and goes away whole", not app.exists() and links() == [], links())

    check("an unknown option does nothing", wine(one, "--what") == 2 and not app.exists())
finally:
    sh("wineserver", "-k")
    for p in reversed(started):
        p.send_signal(signal.SIGTERM); p.wait()
    shutil.rmtree(top, ignore_errors=True)
print("\nall good" if not bad else f"\n{bad} wrong")
sys.exit(bool(bad))
