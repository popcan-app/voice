"""Writes THIRD-PARTY: the licences of everything that ends up inside the programs.

python3 -I scripts/third-party.py [--check]
"""

import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
FILES = ("LICENSE-MIT", "LICENSE", "COPYING")


def main():
    said = json.loads(subprocess.run(["cargo", "metadata", "--locked", "--format-version", "1"], cwd=ROOT, check=True, capture_output=True).stdout)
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
    for p in sorted((packages[i] for i in found if packages[i]["source"]), key=lambda p: p["name"]):
        folder = pathlib.Path(p["manifest_path"]).parent
        text = next((folder / f for f in FILES if (folder / f).is_file()), None)
        if text is None:
            raise SystemExit(f"{p['name']} has no licence text")
        parts.append((f"{p['name']} {p['version']}", p["license"], p["repository"], text.read_text()))
    parts.append(("The Rust standard library", "MIT OR Apache-2.0", "https://github.com/rust-lang/rust", (ROOT / "licences/rust.txt").read_text()))
    parts.append(("musl", "MIT", "https://musl.libc.org", (ROOT / "licences/musl.txt").read_text()))
    out = "".join(f"{'=' * 80}\n{n}\n{l}\n{u}\n\n{t.strip()}\n\n" for n, l, u, t in parts)
    at = ROOT / "THIRD-PARTY"
    if sys.argv[1:] == ["--check"]:
        if at.read_text() != out:
            raise SystemExit("THIRD-PARTY is out of date: run python3 -I scripts/third-party.py")
    else:
        at.write_text(out)


main()
