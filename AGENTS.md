# Agent guide

Read [docs/RULES.md](docs/RULES.md) first: the rules of every popcan-app repository, synced from formula. Then [docs/PLAN.md](docs/PLAN.md) and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md). [docs/DECISIONS.md](docs/DECISIONS.md) records what was decided and why; [docs/QUESTIONS.md](docs/QUESTIONS.md) lists what the maintainer still has to decide, each with a recommended answer.

voice is the ears and the voice of Popcan: speech to text and text to speech behind two unix sockets, in one image without network, and `languages.json`, the list of every language, voice and model with addresses and checksums. It never downloads anything while it runs, never decides who may talk to it (the permissions of the sockets do) and keeps nothing it hears or says. Its first user is `popcan`, which runs the image as a container of its own and installs models from the list.

Status: the three programs, the program for browsers, the lists, the samples, the image and the workflows exist. Run `make check` before considering a change done.

## Layout

- `recognize/`: `voice-recognize`, speech to text; `start/`: `voice`, which starts the other two when somebody connects. Apache-2.0
- `browser/`: the same recognition as a WebAssembly program with its worker, `hear.js`, and a clip for every recognizer. Apache-2.0
- `speak/`: `speak`, text to speech. A separate program under GPL-3.0-or-later with its own `Cargo.lock`, `LICENSE` and `NOTICE`
- `vendor/tinyasr/`: the recognition engine, unchanged at the commit in `models/recognize.json`; `vendor/tinyasr.blobs` proves it
- `models/`: what `languages.json` is made from; `samples/`: how each voice sounds
- `licences/`: texts for `THIRD-PARTY`, `speak/THIRD-PARTY` and the image
- `scripts/`: builds, the list, the installer, the trial; `check-cla.sh` and `siblings-refs.sh` are written by `formula sync`
- `docs/PROTOCOL.md`: both protocols with every limit and error; `docs/BROWSER.md`: files and messages of the browser; `docs/MEASUREMENTS.md`: quality and speed

Image `ghcr.io/popcan-app/voice`.

## Commands

- `make check`: the gate (vendored engine, licences, list, format, clippy, tests, `formula check`)
- `make list`: writes `languages.json` after a change in `models/`; `python3 -I scripts/third-party.py`: writes the licence lists after a change of crates
- `make image`, `make trial RUN=<sockets> MODELS=<models>`: builds the image; speaks, listens and attacks in a running one
- `make browser`: builds the files of the browser into `dist/browser` and compares their words with the native program in node; `make browsers MODELS=<models>`: the same in Chromium and WebKit, needs Docker
- `make source`: packs the source of `speak` as a release does; needs Linux

## Rules for this repository

- Nothing moves between `speak/` and the rest, in either direction: no shared crate, no `path` dependency, no copied code. They talk over sockets and are started as processes.
- What `speak` links or needs to be built is in `scripts/source.sh`. A new library or build script goes there in the same change, and the archive is built once without network.
- Untrusted input (SEC-2) is every byte on the two sockets and every file in the folder of the models. It is parsed in `recognize/src/wire.rs`, `recognize/src/manifest.rs`, the engine, `speak/src/protocol.rs` and `speak/src/voices.rs`, with the limits in `docs/PROTOCOL.md`.
- What the native program hears, the browser hears: both use `recognize/` and the engine. After a change of either, or of Rust, `scripts/clips.py --check` with all models, then `make browsers`. When the native words change, write the clips anew with `scripts/clips.py`.
- `browser/hear.js` fetches nothing, and the program may ask the page for nothing but a clock. No threads.
- `languages.json`, `THIRD-PARTY` and `speak/THIRD-PARTY` are generated; `make check` compares them.
- A voice enters the list only when its recordings, and those of the voice it was tuned from, allow commercial use and copies, and `AUTHORS.md` thanks its people. A model with terms of its own is never hosted here.
- A release is the version in `Cargo.toml`, so the addresses in `languages.json` exist only after the tag `v<version>` is pushed.
