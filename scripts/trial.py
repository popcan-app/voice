"""Speaks sentences, listens to them and sends nonsense, against a running container.

python3 -I scripts/trial.py <folder of the sockets> <folder of the models>
"""

import array
import json
import pathlib
import re
import socket
import struct
import sys
import time

RUN, MODELS = map(pathlib.Path, sys.argv[1:3])
SAY = {
    "ru": ("Сегодня хорошая погода, и дети играют в парке возле реки.", "погода"),
    "en": ("The weather is lovely today and the children are playing near the river.", "weather"),
    "uk": ("Сьогодні гарна погода, і діти граються в парку біля річки.", "погода"),
    "lt": ("Šiandien graži diena, vaikai žaidžia parke prie upės.", "vaikai"),
    "no": ("I dag er det fint vær, og barna leker i parken ved elva.", "barna"),
    "xh": ("Molo! Ndililizwi lakho elitsha.", None),
    "zh": ("今天天气很好，孩子们在河边的公园里玩。", None),
}
bad = []


def check(ok, what):
    print("ok " if ok else "BAD", what, flush=True)
    if not ok:
        bad.append(what)


def connect(name):
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(120)
    s.connect(str(RUN / name))
    return s


def everything(s):
    out = b""
    try:
        while b := s.recv(1 << 16):
            out += b
    except ConnectionResetError:
        pass
    return out


def speak(raw):
    s = connect("speak.sock")
    began = time.time()
    s.sendall(raw if isinstance(raw, bytes) else json.dumps(raw).encode() + b"\n")
    if isinstance(raw, bytes):
        s.shutdown(socket.SHUT_WR)
    out = everything(s)
    head, _, rest = out.partition(b"\n")
    head = json.loads(head)
    sound = b""
    while "rate" in head and len(rest) >= 4 and (n := struct.unpack("<I", rest[:4])[0]):
        sound, rest = sound + rest[4 : 4 + n], rest[4 + n :]
    return head, sound, json.loads(rest[4:]) if "rate" in head and len(rest) > 4 else None, time.time() - began


def slower(pcm, rate, to=16000):
    a = array.array("h", pcm)
    out = array.array("h")
    for i in range(len(a) * to // rate):
        lo, hi = i * rate // to, max(i * rate // to + 1, (i + 1) * rate // to)
        out.append(sum(a[lo:hi]) // len(a[lo:hi]))
    return out.tobytes()


def frame(kind, body=b""):
    return kind + struct.pack("<I", len(body)) + body


def replies(s):
    out, b = [], everything_until_end(s)
    while b:
        n = struct.unpack("<I", b[1:5])[0]
        out.append(json.loads(b[5 : 5 + n]))
        b = b[5 + n :]
    return out


def everything_until_end(s):
    b = b""
    while True:
        more = s.recv(1 << 16)
        b += more
        if not more or b'"type":"done"' in b or b'"type":"error"' in b:
            return b


def hear(pcm, **start):
    s = connect("recognize.sock")
    s.sendall(frame(b"S", json.dumps(start).encode()))
    for i in range(0, len(pcm), 6400):
        s.sendall(frame(b"A", pcm[i : i + 6400]))
    s.sendall(frame(b"E"))
    return replies(s)


def main():
    cards = [json.loads(p.read_text()) for p in MODELS.glob("*.voice.json")]
    languages = {c["language"] for c in cards}
    for language, (text, word) in SAY.items():
        if language not in languages:
            continue
        head, sound, end, spent = speak({"text": text, "prefer": [language]})
        check(head.get("language") == language and end == {} and len(sound) > 20000, f"speaks {language}: {head} {len(sound) / 2 / head.get('rate', 1):.1f} s in {spent:.1f} s")
        if word and sound:
            r = hear(slower(sound, head["rate"]), among=["ru", "en", "uk", "lt", "no"])[-1]
            same = re.findall(r"\w+", text.lower()), re.findall(r"\w+", r.get("text", "").lower())
            check(word in r.get("text", "").lower() and r["language"].split("-")[0] == language, f"hears {language}: {r}")
            print("    words of the sentence that came back:", len(set(same[0]) & set(same[1])), "of", len(set(same[0])))
    head = json.loads(everything_line({"list": True}))
    check(len(head["voices"]) == len(cards), "lists its voices")
    for raw, code in [
        (b"x\n", "request"), (b"", "request"), (b"\x00" * 70000, "request"), (b"[]\n", "request"), (b"[" * 60000 + b"\n", "request"),
        ({"text": "a", "speed": 99}, "request"), ({"text": "a", "other": 1}, "request"), ({"text": " "}, "empty"), ({"text": "a" * 8001}, "length"),
        ({"text": "a", "voice": "../../etc/passwd"}, "voice"), ({"text": "สวัสดีครับ"}, "language"), ({"text": "a", "language": "zz"}, "language"),
    ]:
        got = speak(raw)[0].get("error")
        check(got == code, f"speak refuses {str(raw)[:40]!r} with {code}: {got}")
    for text in ["\u0000\u0001<en></en>{}%s%n", "🙂🙂🙂", "a" * 600, "\u202e\ufeff" + "́" * 500, "1" * 600, "-" * 7000 + ".", "<ru>" * 500]:
        for voice in [p.name[: -len(".voice.json")] for p in sorted(MODELS.glob("*.voice.json"))][:: max(1, len(cards) // 4)]:
            head, sound, end, spent = speak({"text": text, "voice": voice})
            check("rate" in head and end is not None and end.get("error") in (None, "length"), f"{voice} survives {text[:12]!r}: {end} {len(sound)} bytes, {spent:.1f} s")
    start = frame(b"S", b"{}")
    for raw, code in [
        (b"GET / HTTP/1.1\r\n\r\n", "input"), (b"A\xff\xff\xff\xff", "input"), (frame(b"S", b"[]"), "input"), (frame(b"S", b'{"x":1}'), "input"),
        (frame(b"S", b'{"language":"zz"}'), "language"), (frame(b"S", b'{"rate":7}'), "input"), (start + frame(b"A", b"x"), "input"), (start + start, "input"),
    ]:
        s = connect("recognize.sock")
        s.sendall(raw)
        r = replies(s)
        check(r and r[-1].get("code") == code, f"voice-recognize refuses {raw[:24]!r} with {code}")
    noise = array.array("h", [((i * 7919) ^ (i << 3)) % 65536 - 32768 for i in range(16000 * 10)]).tobytes()
    check(hear(noise)[-1]["type"] == "done", "voice-recognize survives noise")
    check(hear(bytes(32000 * 121), language="en")[-1].get("code") == "limit", "voice-recognize stops after two minutes")
    many = [connect("recognize.sock") for _ in range(4)]
    for s in many:
        s.sendall(start)
        s.recv(100)
    s = connect("recognize.sock")
    check(replies(s)[-1].get("code") == "busy", "the fifth who speaks is told to wait")
    for s in many:
        s.close()
    print(f"{len(bad)} bad")
    sys.exit(bool(bad))


def everything_line(request):
    s = connect("speak.sock")
    s.sendall(json.dumps(request).encode() + b"\n")
    return everything(s)


main()
