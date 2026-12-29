"""Prints the licenses of the libraries inside `recur`, which have to come with the program."""
import json, pathlib, re, subprocess

def run(*a):
    return subprocess.run(a, check=True, capture_output=True, encoding="utf8").stdout

host = re.search("host: (.+)", run("rustc", "-vV"))[1]
meta = json.loads(run("cargo", "metadata", "--locked", "--format-version=1", "--filter-platform", host))
packages = {p["id"]: p for p in meta["packages"]}
needs = {n["id"]: [d["pkg"] for d in n["deps"] if any(k["kind"] is None for k in d["dep_kinds"])] for n in meta["resolve"]["nodes"]}
todo, seen = [i for i, p in packages.items() if p["name"] == "recur-cli"], set()
while todo:
    i = todo.pop()
    if i not in seen:
        seen.add(i)
        todo += needs[i]

texts = {}
print("Recur uses the Rust standard library (MIT OR Apache-2.0, the Rust Project contributors) and these libraries:\n")
for p in sorted((packages[i] for i in seen), key=lambda p: p["name"]):
    if not p["source"]:
        continue
    name = f'{p["name"]} {p["version"]}'
    own = [f for f in sorted(pathlib.Path(p["manifest_path"]).parent.iterdir()) if f.is_file() and re.match("(licen[sc]e|copying|notice|copyright|unlicense)", f.name, re.I)]
    # Some come without a text. The terms are then those of LICENSE-MIT or LICENSE-APACHE, with their names on it.
    by = re.sub(r"\s*<[^>]*>", "", ", ".join(p["authors"])) or f'the {p["name"]} contributors'
    print(f'{name}: {p["license"] or "see its text below"}, {p["repository"] or "https://crates.io/crates/" + p["name"]}' + ("" if own else f", copyright {by}"))
    for f in own:
        texts.setdefault(f.read_text("utf8", "replace").strip(), []).append(name)
assert texts
for text, names in texts.items():
    print(f'\n{"=" * 80}\n{", ".join(dict.fromkeys(names))}\n{"=" * 80}\n{text}')
