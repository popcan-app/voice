"""Writes models/recognize.json from a folder with the packed files of the engine's models.

python3 -I scripts/manifest.py <folder> <engine commit> <models revision> > models/recognize.json
"""

import gzip
import hashlib
import json
import pathlib
import re
import struct
import sys

MOST = 256 << 20


def languages(b):
    if b[:4] not in (b"TZF3", b"TZF4", b"TZF5", b"TZF6", b"TZF7"):
        raise SystemExit("unknown model format")
    at = 4

    def u32():
        nonlocal at
        at += 4
        return struct.unpack_from("<I", b, at - 4)[0]

    def text():
        nonlocal at
        n = struct.unpack_from("<H", b, at)[0]
        at += 2 + n
        return b[at - n : at].decode()

    for _ in range(u32()):
        text()
        at += 4
    said = {}
    for _ in range(u32()):
        k = text()
        said[k] = text()
    found = {int(m[1]): v for k, v in said.items() if (m := re.fullmatch(r"lang\.(\d+)", k))}
    return [found[k] for k in sorted(found)]


def main():
    folder, commit, revision = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3]
    kinds = {"silero_vad.onnx": ("speech", "MIT", "Silero Team"), "tinylid.bin": ("language", "Apache-2.0", "dkaraush and Telegram Messenger")}
    files = []
    for p in sorted(folder.glob("*.gz"), key=lambda p: (p.name.split(".")[0] in ("silero_vad", "tinylid"), p.name)):
        name = p.name.removesuffix(".gz")
        if not name.endswith(".tzf") and name not in kinds:
            continue
        packed = p.read_bytes()
        with gzip.open(p) as f:
            raw = f.read(MOST + 1)
        if len(raw) > MOST:
            raise SystemExit(f"{name} is too large")
        kind, licence, author = kinds.get(name, ("recognizer", "Apache-2.0", "dkaraush and Telegram Messenger"))
        entry = {"name": name.split(".")[0], "kind": kind}
        if kind == "recognizer":
            entry["languages"] = languages(raw)
        files.append(entry | {
            "file": name,
            "bytes": len(raw),
            "sha256": hashlib.sha256(raw).hexdigest(),
            "packed": {
                "url": f"https://huggingface.co/TelegramMessenger/TinyASR/resolve/{revision}/models/{p.name}",
                "bytes": len(packed),
                "sha256": hashlib.sha256(packed).hexdigest(),
                "encoding": "gzip",
            },
            "licence": licence,
            "author": author,
        })
    print(json.dumps({"format": 1, "engine": "tinyasr", "engine_commit": commit, "files": files}, indent=2, ensure_ascii=False))


main()
