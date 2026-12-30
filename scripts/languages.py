"""Writes languages.json, the one list Popcan reads, from the lists in models/ and the files in samples/.

python3 -I scripts/languages.py [--check] [--without <model>]...
"""

import argparse
import hashlib
import json
import pathlib
import re
import tomllib
import urllib.parse

ROOT = pathlib.Path(__file__).resolve().parent.parent
RELEASES = "https://github.com/popcan-app/voice/releases/download"
MODELS = "models-1"
FIRST = {"en": ["en-ru-uk", "en-es-it-pt"]}
TERMS = {"OpenRAIL-M": ("BigScience Open RAIL-M License", "OpenRAIL-M.txt")}


def load(name):
    return json.loads((ROOT / name).read_text())


def digest(path):
    b = path.read_bytes()
    return {"bytes": len(b), "sha256": hashlib.sha256(b).hexdigest()}


def ours(file):
    return f"{RELEASES}/{MODELS}/{file.replace('/', '-')}"


def hearing():
    said, out = load("models/recognize.json"), []
    for f in said["files"]:
        p = f["packed"]
        asset = p["url"].rsplit("/", 1)[1]
        out.append({
            "name": f["name"], "engine": said["engine"], "kind": f["kind"], "licence": f["licence"], "author": f["author"],
            "link": "https://github.com/snakers4/silero-vad" if f["kind"] == "speech" else "https://huggingface.co/TelegramMessenger/TinyASR",
            "hosted": True,
            "files": [{"file": f["file"], "bytes": f["bytes"], "sha256": f["sha256"],
                       "packed": {"encoding": p["encoding"], "bytes": p["bytes"], "sha256": p["sha256"]}, "urls": [p["url"], ours(asset)]}],
            "codes": f.get("languages", []),
        })
    return out


def speaking(without):
    said, models, voices = load("models/voices.json"), [], []
    for m in said["models"]:
        if m["name"] in without:
            continue
        repository = said["repositories"][m["engine"]]
        files = []
        for f in m["files"]:
            urls = [f"{repository['url']}/resolve/{repository['revision']}/{urllib.parse.quote(f['from'])}"]
            files.append({k: f[k] for k in ("file", "bytes", "sha256")} | {"urls": urls + ([ours(f["file"])] if repository["ours"] else [])})
        model = {"name": m["name"], "engine": m["engine"], "kind": "voice", "licence": m["licence"], "author": m["author"], "link": m["link"],
                 "hosted": repository["ours"], "files": files}
        if "tuned_from" in m:
            model["tuned_from"] = said["bases"][m["tuned_from"]]
        if "terms" in m:
            model["terms"] = m["terms"]
        models.append(model)
        if m["engine"] == "supertonic":
            for language in m["languages"]:
                for style, name in m["styles"].items():
                    voices.append((language, language in m["second_in"], {
                        "id": f"{language}-super-{style.lower()}", "name": name, "model": m["name"],
                        "card": {"engine": m["engine"], "language": language, "name": name, "model": m["name"], "style": style}}))
        else:
            card = {"engine": m["engine"], "language": m["language"], "name": m["voice"], "model": m["files"][0]["file"]}
            if "sounds" in m:
                card["sounds"] = m["sounds"]
            voices.append((m["language"], False, {"id": m["name"], "name": m["voice"], "region": m["region"], "model": m["name"], "card": card}))
    return models, voices


def build(without=()):
    names = load("models/names.json")
    version = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["package"]["version"]
    hear = [m for m in hearing() if m["name"] not in without]
    speak, voices = speaking(without)
    languages = []
    for code, n in sorted(names.items(), key=lambda x: x[1]["name"]):
        fits = [(m["name"], [c for c in m["codes"] if re.split("[-_]", c)[0] == code], len(m["codes"])) for m in hear]
        fits = [f for f in fits if f[1]]
        liked = FIRST.get(code, [])
        fits.sort(key=lambda f: (liked.index(f[0]) if f[0] in liked else len(liked), f[2], f[0]))
        entry = {"code": code, "name": n["name"], "native": n["native"], "understood": None, "voices": []}
        if fits:
            entry["understood"] = {"models": [f[0] for f in fits], "codes": list(dict.fromkeys(c for f in fits for c in f[1]))}
        for _, voice in sorted(((late, v) for c, late, v in voices if c == code), key=lambda x: x[0]):
            sample = f"{voice['id']}.opus"
            entry["voices"].append(voice | {"sample": {"file": sample, "text": n["greeting"]} | digest(ROOT / "samples" / sample)})
        if entry["understood"] or entry["voices"]:
            languages.append(entry)
    models = []
    for m in hear + speak:
        m.pop("codes", None)
        m["bytes"] = sum(f["bytes"] for f in m["files"])
        m["download"] = sum(f.get("packed", f)["bytes"] for f in m["files"])
        models.append(m)
    terms = {}
    for t in sorted({m["terms"] for m in models if "terms" in m}):
        title, file = TERMS[t]
        terms[t] = {"title": title, "file": file, "url": f"{RELEASES}/v{version}/{file}"} | digest(ROOT / "licences/models" / file)
    return {"format": 1, "version": version, "samples": f"{RELEASES}/v{version}/", "always": [m["name"] for m in hear if m["kind"] in ("speech", "language")],
            "terms": terms, "models": models, "languages": languages}


def fits(v, s, root, at="list"):
    if "$ref" in s:
        s = root["$defs"][s["$ref"].rsplit("/", 1)[1]]
    kinds = {"object": dict, "array": list, "string": str, "integer": int, "boolean": bool, "null": type(None)}
    allowed = s.get("type", list(kinds))
    allowed = [allowed] if isinstance(allowed, str) else allowed
    if not any(isinstance(v, kinds[k]) and not (k == "integer" and isinstance(v, bool)) for k in allowed):
        raise SystemExit(f"{at}: wrong type")
    if ("const" in s and v != s["const"]) or ("enum" in s and v not in s["enum"]):
        raise SystemExit(f"{at}: {v!r} is not allowed")
    if isinstance(v, str) and (not re.search(s.get("pattern", ""), v) or len(v) < s.get("minLength", 0)):
        raise SystemExit(f"{at}: {v!r} is not well formed")
    if isinstance(v, int) and v < s.get("minimum", v):
        raise SystemExit(f"{at}: {v} is too small")
    if isinstance(v, list):
        if len(v) < s.get("minItems", 0):
            raise SystemExit(f"{at}: too few")
        for i, x in enumerate(v):
            fits(x, s.get("items", {}), root, f"{at}[{i}]")
    if isinstance(v, dict):
        known, other = s.get("properties", {}), s.get("additionalProperties", {})
        if missing := set(s.get("required", [])) - set(v):
            raise SystemExit(f"{at}: {sorted(missing)} missing")
        for k, x in v.items():
            if k not in known and other is False:
                raise SystemExit(f"{at}: {k} is not known")
            fits(x, known.get(k, other or {}), root, f"{at}.{k}")


def sound(d):
    fits(d, load("languages.schema.json"), load("languages.schema.json"))
    models = {m["name"]: m for m in d["models"]}
    files = [f["file"] for m in d["models"] for f in m["files"]]
    voices = [v for l in d["languages"] for v in l["voices"]]
    ids = [v["id"] for v in voices]
    for what in (files, ids, [m["name"] for m in d["models"]], [l["code"] for l in d["languages"]]):
        if len(what) != len(set(what)):
            raise SystemExit("something is named twice")
    if {m["terms"] for m in d["models"] if "terms" in m} != set(d["terms"]):
        raise SystemExit("terms and models do not fit")
    used = set(d["always"]) | {v["model"] for v in voices} | {n for l in d["languages"] if l["understood"] for n in l["understood"]["models"]}
    if used != set(models):
        raise SystemExit(f"models without a use, or missing: {sorted(used ^ set(models))}")
    for m in d["models"]:
        for f in m["files"]:
            if not re.match(r"https://huggingface\.co/[^/]+/[^/]+/resolve/[0-9a-f]{40}/", f["urls"][0]):
                raise SystemExit(f"{f['file']}: the address at the maker is not pinned")
            if (len(f["urls"]) == 2) != m["hosted"]:
                raise SystemExit(f"{f['file']}: hosted by us or not?")
    authors = (ROOT / "AUTHORS.md").read_text()
    for m in d["models"]:
        for link in [m["link"], *([m["tuned_from"]["link"]] if "tuned_from" in m else [])]:
            if link not in authors:
                raise SystemExit(f"AUTHORS.md does not name {link}")
    return ids


def main():
    a = argparse.ArgumentParser()
    a.add_argument("--check", action="store_true")
    a.add_argument("--without", action="append", default=[])
    o = a.parse_args()
    d = build(o.without)
    ids = sound(d)
    text = json.dumps(d, ensure_ascii=False, indent=1) + "\n"
    at = ROOT / "languages.json"
    if not o.check:
        at.write_text(text)
    else:
        if at.read_text() != text:
            raise SystemExit("languages.json is out of date: run python3 -I scripts/languages.py")
        if {p.stem for p in (ROOT / "samples").glob("*.opus")} != set(ids):
            raise SystemExit("samples/ and the voices do not fit")
        for m in {v["model"] for l in d["languages"] for v in l["voices"]}:
            if m == "supertonic":
                sound(build([m]))
    print(len(d["languages"]), "languages,", sum(bool(l["understood"]) for l in d["languages"]), "understood,",
          sum(bool(l["voices"]) for l in d["languages"]), "spoken,", len(ids), "voices,", len(d["models"]), "models")


main()
