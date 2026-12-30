"""Finds one short recording for every recognizer and writes browser/clips and browser/clips.json.

python3 -I scripts/clips.py [--check] <voice-recognize> <folder of all models> [model]...

It reads FLEURS and Common Voice at pinned commits, takes recordings of 4.5 to 5.5 s in the order of their archive,
lets the native program write them down and keeps the one closest to what was read aloud. UNSURE are recordings where one letter or full stop hangs on the last bit of a sum, so that the native
program and those of the browser differ: no measure for a device. It needs ffmpeg.

With --check it only compares what the native program writes with browser/clips.json.
"""

import concurrent.futures
import contextlib
import csv
import io
import json
import pathlib
import subprocess
import sys
import tarfile
import tempfile
import time
import unicodedata
import urllib.parse
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
FLEURS = "https://huggingface.co/datasets/google/fleurs/resolve/70bb2e84b976b7e960aa89f1c648e09c59f894dd/data"
COMMON = "https://huggingface.co/datasets/fsicoli/common_voice_17_0/resolve/8262c16bf297c87a9cd88c51997c4758ed7a8ba2"
READ = {
    "am": "am_et", "ar": "ar_eg", "be": "be_by", "bg": "bg_bg", "bn": "bn_in", "el": "el_gr", "es": "es_419", "fa": "fa_ir", "km": "km_kh",
    "ru": "ru_ru", "fr": "fr_fr", "gu": "gu_in", "he": "he_il", "hi": "hi_in", "hu": "hu_hu", "id": "id_id", "ja": "ja_jp", "ka": "ka_ge",
    "kk": "kk_kz", "ko": "ko_kr", "ku-Sorani": "ckb_iq", "lt": "lt_lt", "mn": "mn_mn", "my": "my_mm", "nl": "nl_nl", "pl": "pl_pl",
    "ro": "ro_ro", "ta": "ta_in", "tg": "tg_tj", "th": "th_th", "tr": "tr_tr", "uz-Latn": "uz_uz", "vi": "vi_vn", "yue": "yue_hant_hk",
    "zh-Hans": "cmn_hans_cn",
}
COMMON_VOICE = ("tk", "tt")
UNSURE = ("5319887885770092037.wav", "common_voice_tt_17348238.mp3")
RATE, SHORT, LONG, TRIED = 16_000, 4.5, 5.5, 6


def get(url):
    return urllib.request.urlopen(url, timeout=120)


def convert(b, name):
    with tempfile.NamedTemporaryFile(suffix=pathlib.Path(name).suffix) as f:
        f.write(b)
        f.flush()
        return subprocess.run(["ffmpeg", "-v", "error", "-i", f.name, "-ac", "1", "-ar", str(RATE), "-f", "s16le", "-"], check=True, capture_output=True).stdout


def candidates(code):
    for part in ("test",) if code in COMMON_VOICE else ("dev", "test", "train"):
        some = list(recordings(code, part))
        if some:
            return some
    raise SystemExit(f"no recording of {code} is short enough")


def recordings(code, part):
    if code in COMMON_VOICE:
        rows = csv.DictReader(io.TextIOWrapper(get(f"{COMMON}/transcript/{code}/{part}.tsv"), "utf-8"), delimiter="\t", quoting=csv.QUOTE_NONE)
        said, address, how = {r["path"]: r["sentence"] for r in rows}, f"{COMMON}/audio/{code}/{part}/{code}_{part}_0.tar", "r|"
    else:
        folder = f"{FLEURS}/{READ[code]}"
        rows = [line.split("\t") for line in get(f"{folder}/{part}.tsv").read().decode().splitlines()]
        said = {r[1]: r[2] for r in rows if SHORT * RATE <= int(r[5]) <= LONG * RATE}
        address, how = f"{folder}/audio/{part}.tar.gz", "r|gz"
    found = 0
    with get(address) as r, tarfile.open(fileobj=r, mode=how) as t:
        for m in t:
            name = pathlib.PurePosixPath(m.name).name
            if not m.isfile() or name not in said or name in UNSURE or m.size > 1 << 22:
                continue
            pcm = convert(t.extractfile(m).read(), name)
            if SHORT <= len(pcm) / 2 / RATE <= LONG:
                yield name, said[name], pcm, address
                found += 1
                if found == TRIED:
                    return


def plain(s):
    return "".join(c for c in unicodedata.normalize("NFKC", s).lower() if unicodedata.category(c)[0] in "LMN")


def off(a, b):
    d = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        before, d[0] = d[0], i
        for j, y in enumerate(b, 1):
            before, d[j] = d[j], min(d[j] + 1, d[j - 1] + 1, before + (x != y))
    return d[-1] / max(1, len(b))


@contextlib.contextmanager
def listening(program, models, name):
    with tempfile.TemporaryDirectory() as d:
        for f in (f"{name}.tzf", "silero_vad.onnx", "tinylid.bin"):
            (pathlib.Path(d) / f).symlink_to((models / f).resolve())
        server = subprocess.Popen([program, "serve", "--socket", f"{d}/s", "--models", d, "--threads", "1"])

        def hear(code, pcm):
            sound = pathlib.Path(d) / "sound"
            sound.write_bytes(pcm)
            out = subprocess.run([program, "ask", "--socket", f"{d}/s", "--language", code, sound], check=True, capture_output=True, text=True).stdout
            return json.loads(out.splitlines()[-1])["text"]

        try:
            while not pathlib.Path(d, "s").exists():
                if server.poll() is not None:
                    raise SystemExit(f"{program} does not start")
                time.sleep(0.05)
            yield hear
        finally:
            server.kill()
            server.wait()


def one(program, models, model):
    code = next(c for c in model["languages"] if c in READ or c in COMMON_VOICE)
    best = None
    with listening(program, models, model["name"]) as hear:
        for name, said, pcm, address in candidates(code):
            text = hear(code, pcm)
            far = off(plain(text), plain(said))
            if best is None or far < best[0]:
                best = (far, name, said, pcm, text, address)
    far, name, said, pcm, text, address = best
    print(f"{model['name']} {code} {far:.2f} {len(pcm) / 2 / RATE:.2f} s | {said} | {text}", flush=True)
    (ROOT / "browser/clips" / f"{model['name']}.s16").write_bytes(pcm)
    source = "Common Voice 17" if code in COMMON_VOICE else "FLEURS"
    return {"model": model["name"], "language": code, "text": text, "source": source, "archive": address, "recording": name,
            "licence": "CC0-1.0" if code in COMMON_VOICE else "CC-BY-4.0"}


def same(program, models, clip):
    with listening(program, models, clip["model"]) as hear:
        text = hear(clip["language"], (ROOT / "browser/clips" / f"{clip['model']}.s16").read_bytes())
    if text != clip["text"]:
        print(f"{clip['model']}: {text!r} instead of {clip['text']!r}")
    return text == clip["text"]


def main():
    check = "--check" in sys.argv
    program, models, *only = [a for a in sys.argv[1:] if a != "--check"]
    models = pathlib.Path(models)
    at = ROOT / "browser/clips.json"
    had = {c["model"]: c for c in json.loads(at.read_text())} if at.exists() else {}
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        if check:
            if not all(list(pool.map(lambda c: same(program, models, c), had.values()))):
                raise SystemExit("the native program writes something else")
            print(len(had), "clips, all as in the list")
            return
        (ROOT / "browser/clips").mkdir(exist_ok=True)
        wanted = [f for f in json.loads((ROOT / "models/recognize.json").read_text())["files"] if f["kind"] == "recognizer" and (not only or f["name"] in only)]
        had |= {c["model"]: c for c in pool.map(lambda m: one(program, models, m), wanted)}
    at.write_text(json.dumps([had[k] for k in sorted(had)], ensure_ascii=False, indent=1) + "\n")


main()
