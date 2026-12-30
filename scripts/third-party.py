"""Writes THIRD-PARTY and speak/THIRD-PARTY: the licences of everything that ends up inside the programs.

python3 -I scripts/third-party.py [--check]
"""

import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
FILES = ("LICENSE-MIT", "LICENSE-MIT.txt", "LICENSE", "LICENSE.md", "LICENSE.txt", "LICENCE", "COPYING")
RUST = ("The Rust standard library", "MIT OR Apache-2.0", "https://github.com/rust-lang/rust", ROOT / "licences/rust.txt")
MUSL = ("musl", "MIT", "https://musl.libc.org", ROOT / "licences/musl.txt")


def texts(folder, name):
    found = [folder / f for f in FILES if (folder / f).is_file()][:1]
    found += sorted(p for p in folder.glob("LICENSE*") if p not in found and not p.name.startswith("LICENSE-APACHE") and p.is_file())
    found += sorted(p for p in folder.glob("NOTICE*") if p.is_file()) + sorted((folder / "licenses").glob("*"))
    own = ROOT / "licences/crates" / f"{name}.txt"
    if not found and own.is_file():
        found = [own]
    if not found:
        raise SystemExit(f"{name} has no licence text")
    return "\n\n".join(p.read_text().strip() for p in found)


def collect(folder, features, more):
    said = json.loads(subprocess.run(
        ["cargo", "metadata", "--locked", "--format-version", "1", *features, "--filter-platform", "x86_64-unknown-linux-gnu"],
        cwd=ROOT / folder, check=True, capture_output=True).stdout)
    packages = {p["id"]: p for p in said["packages"]}
    nodes = {n["id"]: n for n in said["resolve"]["nodes"]}
    found, todo = set(), list(said["workspace_members"])
    while todo:
        one = todo.pop()
        if one in found or any("proc-macro" in t["kind"] for t in packages[one]["targets"]):
            continue
        found.add(one)
        todo += [d["pkg"] for d in nodes[one]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
    parts = []
    for p in sorted((packages[i] for i in found if packages[i]["source"]), key=lambda p: (p["name"], p["version"])):
        parts.append((f"{p['name']} {p['version']}", p["license"], p["repository"], texts(pathlib.Path(p["manifest_path"]).parent, p["name"])))
    parts += [(n, l, u, t.read_text()) for n, l, u, t in more]
    return "".join(f"{'=' * 80}\n{n}\n{l}\n{u}\n\n{t.strip()}\n\n" for n, l, u, t in parts)


def main():
    for folder, features, more in ((".", [], [RUST, MUSL]), ("speak", ["--features", "espeak"], [RUST])):
        at, out = ROOT / folder / "THIRD-PARTY", collect(folder, features, more)
        if sys.argv[1:] != ["--check"]:
            at.write_text(out)
        elif not at.is_file() or at.read_text() != out:
            raise SystemExit(f"{at.relative_to(ROOT)} is out of date: run python3 -I scripts/third-party.py")


main()
