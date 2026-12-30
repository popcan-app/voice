"""Puts languages into a folder of models the way Popcan does it: reads languages.json, downloads, compares, writes the cards.

python3 -I scripts/install.py <folder> [--voice <id>]... [--understand <model>]... [--accept <terms>]...
"""

import argparse
import hashlib
import json
import os
import pathlib
import urllib.request
import zlib

ROOT = pathlib.Path(__file__).resolve().parent.parent


def pull(url, want, to, packed):
    sent, whole = hashlib.sha256(), hashlib.sha256()
    arrived = size = 0
    plain = zlib.decompressobj(31) if packed else None
    limit = (packed or want)["bytes"]
    with urllib.request.urlopen(url, timeout=60) as r, open(to, "wb") as f:
        while b := r.read(min(1 << 20, limit + 1 - arrived)):
            arrived += len(b)
            sent.update(b)
            if arrived > limit:
                raise ValueError("more arrives than the list says")
            while b:
                out = plain.decompress(b, 1 << 20) if plain else b
                size += len(out)
                if size > want["bytes"]:
                    raise ValueError("it unpacks to more than the list says")
                whole.update(out)
                f.write(out)
                b = plain.unconsumed_tail if plain else b""
    if arrived != limit or size != want["bytes"] or whole.hexdigest() != want["sha256"] or sent.hexdigest() != (packed or want)["sha256"]:
        raise ValueError("it is not the file of the list")


def main():
    a = argparse.ArgumentParser()
    a.add_argument("folder", type=pathlib.Path)
    a.add_argument("--voice", action="append", default=[])
    a.add_argument("--understand", action="append", default=[])
    a.add_argument("--accept", action="append", default=[], help="terms that were read and accepted")
    o = a.parse_args()
    d = json.loads((ROOT / "languages.json").read_text())
    voices = {v["id"]: v for l in d["languages"] for v in l["voices"]}
    wanted = {voices[v]["model"] for v in o.voice} | (set(o.understand) | set(d["always"]) if o.understand else set())
    for m in d["models"]:
        if m["name"] not in wanted:
            continue
        if m.get("terms") and m["terms"] not in o.accept:
            raise SystemExit(f"{m['name']} needs --accept {m['terms']}: {d['terms'][m['terms']]['url']}")
        for f in m["files"]:
            at = o.folder / f["file"]
            if at.exists():
                continue
            at.parent.mkdir(parents=True, exist_ok=True)
            part = at.with_name(at.name + ".part")
            for url in f["urls"]:
                try:
                    pull(url, f, part, f.get("packed"))
                    break
                except (ValueError, OSError, zlib.error) as e:
                    print(f"{url}: {e}")
            else:
                raise SystemExit(f"{f['file']} could not be downloaded")
            os.replace(part, at)
            print("ok", f["file"])
    for v in o.voice:
        (o.folder / f"{v}.voice.json").write_text(json.dumps(voices[v]["card"], ensure_ascii=False))


main()
