"""Copies the hosted files of languages.json that a release lacks from their makers into it.

python3 -I scripts/copy.py <tag>
"""

import hashlib
import json
import pathlib
import subprocess
import sys
import tempfile
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent


def main():
    tag = sys.argv[1]
    said = subprocess.run(["gh", "release", "view", tag, "--json", "assets"], check=True, capture_output=True).stdout
    there = {a["name"]: a["size"] for a in json.loads(said)["assets"]}
    for m in json.loads((ROOT / "languages.json").read_text())["models"]:
        for f in m["files"] if m["hosted"] else []:
            maker, own = f["urls"]
            folder, name = own.rsplit("/", 2)[1:]
            want = f.get("packed", f)
            if folder != tag:
                raise SystemExit(f"{own} is not in {tag}")
            if name in there:
                if there[name] != want["bytes"]:
                    raise SystemExit(f"{name} is there with another size: take a new tag")
                continue
            with tempfile.TemporaryDirectory() as d:
                at, sha, size = pathlib.Path(d) / name, hashlib.sha256(), 0
                with urllib.request.urlopen(maker, timeout=60) as r, at.open("wb") as out:
                    while size <= want["bytes"] and (b := r.read(1 << 20)):
                        size += len(b)
                        sha.update(b)
                        out.write(b)
                if size != want["bytes"] or sha.hexdigest() != want["sha256"]:
                    raise SystemExit(f"{maker} is not the file of the list")
                subprocess.run(["gh", "release", "upload", tag, str(at)], check=True)
            print("ok", name, flush=True)


main()
