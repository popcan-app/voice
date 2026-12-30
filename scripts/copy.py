"""Copies the hosted files of languages.json that a release lacks from their makers into it.

python3 -I scripts/copy.py <tag> [--dry-run]
"""

import argparse
import hashlib
import json
import pathlib
import subprocess
import tempfile
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent


def pull(url, want, at):
    sha, size = hashlib.sha256(), 0
    with urllib.request.urlopen(url, timeout=60) as r, at.open("wb") as out:
        while size <= want["bytes"] and (b := r.read(1 << 20)):
            size += len(b)
            sha.update(b)
            out.write(b)
    if size != want["bytes"] or sha.hexdigest() != want["sha256"]:
        raise SystemExit(f"{url} is not the file of the list")


def main():
    a = argparse.ArgumentParser()
    a.add_argument("tag")
    a.add_argument("--dry-run", action="store_true", help="download and compare, but print the uploads")
    o = a.parse_args()
    there = {}
    if not o.dry_run:
        said = subprocess.run(["gh", "release", "view", o.tag, "--json", "assets"], check=True, capture_output=True).stdout
        there = {x["name"]: x["size"] for x in json.loads(said)["assets"] if x["state"] == "uploaded"}
    for m in json.loads((ROOT / "languages.json").read_text())["models"]:
        with tempfile.TemporaryDirectory() as d:
            new = []
            for f in m["files"] if m["hosted"] else []:
                maker, own = f["urls"]
                folder, name = own.rsplit("/", 2)[1:]
                want = f.get("packed", f)
                if folder != o.tag:
                    raise SystemExit(f"{own} is not in {o.tag}")
                if name not in there:
                    new.append(pathlib.Path(d) / name)
                    pull(maker, want, new[-1])
                elif there[name] != want["bytes"]:
                    raise SystemExit(f"{name} is there with another size: take a new tag")
            if new:
                command = ["gh", "release", "upload", o.tag, "--clobber", *map(str, new)]
                if o.dry_run:
                    print(*command[:5], *(p.name for p in new), flush=True)
                else:
                    subprocess.run(command, check=True)
                    print("ok", m["name"], flush=True)


main()
