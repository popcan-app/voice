# speak

Text in, speech out, piece by piece, on a unix socket. One process, one voice in memory, no network.

    speak --socket /run/voice/speak.sock --voices /models --share share/voice [--threads 4] [--steps 8] [--idle 300]

`--socket -` takes a listening socket from the standard input. `--share` is a folder with `libonnxruntime.so`,
`espeak-ng-data` and `sounds`.
`--steps` is how often Supertonic refines the sound: 5 is about a third quicker than 8.
It ends by itself after `--idle` seconds without a request (0: never).

## Voices

A voice is a card `<id>.voice.json` in the voices folder:

    {"engine": "piper", "language": "kk", "name": "Issai", "model": "kk_KZ-issai-high.onnx"}
    {"engine": "piper", "language": "zh", "name": "Chaowen", "model": "zh_CN-chaowen-medium.onnx", "sounds": "zh.pinyin"}
    {"engine": "supertonic", "language": "ru", "name": "Female 1", "model": "supertonic", "style": "F1"}

`model` of Supertonic is a folder with its four networks, `tts.json`, `unicode_indexer.json` and the style files.
Cards are read at every request, so a voice can be added or removed while the program runs.

A file in `sounds` belongs to the program and lies in its own folder, not beside the voices.

## Protocol

`docs/PROTOCOL.md` in the folder above.

## Build

`cargo build --release --features espeak` needs `ESPEAK_DIR` with `libespeak-ng.a` and `libucd.a`. `scripts/espeak.sh` in
the folder above builds them from the pinned commit of eSpeak NG and `espeak/letters.patch`, the corrections to its rules
that Piper's `libpiper/CMakeLists.txt` makes. Without the feature Supertonic, Chinese, Xhosa,
Sesotho and Setswana still work. ONNX Runtime 1.22 or newer is loaded at start.

## Licence

GPL-3.0-or-later, because eSpeak NG is linked in. Other parts: `NOTICE`.
