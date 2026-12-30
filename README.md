# voice

The ears and the voice of [Popcan](https://popcan.app): small programs that turn speech into text and text into speech on your own computer. They have no network and need no graphics card.

| Folder | What it is |
| --- | --- |
| `recognize/` | `voice-recognize`: speech to text behind a unix socket |
| `models/recognize.json` | which models exist, where they come from, their checksums and licences |
| `vendor/tinyasr/` | the recognition engine, unchanged, at a pinned commit |
| `docs/PROTOCOL.md` | how to talk to it |
| `docs/MEASUREMENTS.md` | how well it hears, how fast, and what a review of the engine found |

Speech will be a second crate beside `recognize/`, with its own manifest beside the first.

We stand on the work of others. [AUTHORS.md](AUTHORS.md) names them.

## Run

```sh
make image
docker run --rm --network none --read-only --cap-drop ALL --security-opt no-new-privileges \
  --memory 768m --pids-limit 64 -v /srv/voice/run:/run/voice -v /srv/voice/models:/models:ro voice
```

The folder of the socket must be writable for the user 65532. `voice-recognize check --models <folder>` compares the installed files with the manifest, and `voice-recognize ask --socket <path> --among en,ru <file>` sends a file of raw samples.

## Models

A model is a file in the folder of the models, unpacked, under the name in `file`. The server never downloads. Whoever installs one:

1. downloads `packed.url` and compares its size and SHA-256 with `packed`,
2. unpacks it, stops at `bytes`, and compares the result with `bytes` and `sha256`,
3. moves it into the folder under the name `file`.

`silero_vad.onnx` and `tinylid.bin` are always needed, and at least one recognizer. The manifest is built into the program, and each file is compared with it again when it is loaded.

## Build

`make check` runs everything; it needs Rust, Python 3 and Git. With `VOICE_MODELS` set to a folder that has `en-ru-uk`, `silero_vad` and `tinylid`, the tests with real speech run too; without it they are skipped. `make static` builds static programs with musl for x86-64 and arm64 into `dist/`.

To move to another version of the engine: replace `vendor/tinyasr`, write `vendor/tinyasr.blobs` from the tree of the new commit, read the difference, and write the manifest anew with `scripts/manifest.py`.

## Licence

Apache-2.0, see [LICENSE](LICENSE). The models and `vendor/` keep the licences of their authors. [THIRD-PARTY](THIRD-PARTY) holds the licence texts of all that is linked into the program; `python3 -I scripts/third-party.py` writes it anew.
