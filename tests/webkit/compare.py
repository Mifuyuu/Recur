"""Compares the boxes WebKit made with the ones Recur made. usage: compare.py web.json recur.tsv"""
import json, sys

web = json.loads(next(l for l in open(sys.argv[1]) if l.startswith("[[")))
recur = [l.rstrip("\n").split("\t") for l in open(sys.argv[2])][1:]
for r in recur:
    r[0] = "input" if r[0] == "checkbox" else r[0]
assert len(web) == len(recur), f"{len(web)} boxes in WebKit, {len(recur)} in Recur"
diffs = []
for w, r in zip(web, recur):
    assert w[0] == r[0], (w, r)
    if w[4] == w[5] == 0 or w[0] == "br":
        continue  # display: none has no place on the page, and a line break shows nothing
    diffs.append((max(abs(float(a) - b) for a, b in zip(r[1:5], w[2:6])), w, r[1:5]))
diffs.sort(key=lambda d: -d[0])
near = sum(d[0] <= 1.5 for d in diffs)
print(f"{near} of {len(diffs)} boxes within 1.5 px, largest difference {diffs[0][0]:.1f} px")
for d, w, r in diffs[:5]:
    if d > 1.5:
        print(f"  {d:.1f} px: <{w[0]} class={w[1]!r}> WebKit {w[2:6]} Recur {r}")
