# speak

Text in, speech out, piece by piece, on a unix socket. One process, one voice in memory, no network.

    speak --socket /run/speak/speak.sock --voices /voices [--threads 4] [--steps 8] [--idle 300]
          [--runtime lib/libonnxruntime.so] [--espeak espeak-ng-data]

`--steps` is how often Supertonic refines the sound: 5 is about a third quicker than 8.
It ends by itself after `--idle` seconds without a request (0: never).

## Voices

A voice is a card `<id>.voice.json` in the voices folder:

    {"engine": "piper", "language": "kk", "name": "Issai", "model": "kk_KZ-issai-high.onnx"}
    {"engine": "piper", "language": "zh", "name": "Chaowen", "model": "zh_CN-chaowen-medium.onnx", "sounds": "zh.pinyin"}
    {"engine": "supertonic", "language": "ru", "name": "Female 1", "model": "supertonic", "style": "F1"}

`model` of Supertonic is a folder with its four networks, `tts.json`, `unicode_indexer.json` and the style files.
Cards are read at every request, so a voice can be added or removed while the program runs.

## Protocol

The client sends one line of JSON:

    {"text": "...", "voice": "", "language": "", "prefer": ["ru", "en"], "speed": 1.0}

`voice` wins over `language`; with neither the language is found in the text, and `prefer` decides when it is unsure.
`{"list": true}` lists the voices.

The answer is one line, `{"language": "ru", "voice": "...", "rate": 44100}` or `{"error": "..."}`, then pieces of
sound: a length in bytes (u32, little endian) and that many bytes of 16 bit mono PCM. A length of 0 ends the sound; one
more line follows, `{}` or `{"error": "..."}`. A client that hangs up stops the work.

Errors a caller should know: `no voice for this language`, `no such voice`, `busy`, `the text is too long`.

Limits: 8000 characters, 64 KiB a request, 8 requests at a time, 15 minutes of sound, 10 s to send, 30 s to read.

## Build

`cargo build --release --features espeak` needs `ESPEAK_DIR` with `libespeak-ng.a` and `libucd.a`, built from the
eSpeak NG commit and patches in Piper's `libpiper/CMakeLists.txt`. Without the feature Supertonic, Chinese, Xhosa,
Sesotho and Setswana still work. ONNX Runtime 1.22 or newer is loaded at start.

## Licence

GPL-3.0-or-later, because eSpeak NG is linked in. Other parts: `NOTICE`.
