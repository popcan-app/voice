"""Writes browser.json beside the built files of the browser: names, sizes, checksums and what each clip says.

python3 -I scripts/browser.py <folder>
"""

import hashlib
import json
import pathlib
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
PROBE = {"hear-relaxed.wasm": "AGFzbQEAAAABBQFgAAF7AwIBAAoqASgAQQD9EUEA/RFBAP0R/ZMCQQD9Ef2SAhpBAP0RQQD9EUEA/RH9hQIL", "hear-simd.wasm": "AGFzbQEAAAABBQFgAAF7AwIBAAoIAQYAQQD9EQs="}


def about(path):
    b = path.read_bytes()
    return {"file": path.name, "bytes": len(b), "sha256": hashlib.sha256(b).hexdigest()}


def main():
    at = pathlib.Path(sys.argv[1])
    said = json.loads((ROOT / "browser/clips.json").read_text())
    known = {f["name"] for f in json.loads((ROOT / "models/recognize.json").read_text())["files"] if f["kind"] == "recognizer"}
    if [c["model"] for c in said] != sorted(known) or {p.stem for p in at.glob("*.s16")} != {f"clip-{k}" for k in known}:
        raise SystemExit("every recognizer needs one clip: scripts/clips.py")
    out = {
        "format": 1,
        "version": tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["package"]["version"],
        "worker": about(at / "hear.js"),
        "programs": [about(at / name) | {"probe": probe} for name, probe in PROBE.items()],
        "clips": [{"model": c["model"], "language": c["language"], "text": c["text"]} | about(at / f"clip-{c['model']}.s16") for c in said],
    }
    (at / "browser.json").write_text(json.dumps(out, ensure_ascii=False, indent=1) + "\n")


main()
