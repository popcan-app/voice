# Architecture

## Programs

| Program | Folder | Job |
| --- | --- | --- |
| `voice` | `start/` | Opens both sockets, starts a program when somebody connects and hands the open socket over, ends when nobody needs it |
| `voice-recognize` | `recognize/` | Sound in, words out, with the engine in `vendor/tinyasr` |
| `speak` | `speak/` | Text in, sound out. Links eSpeak NG and loads ONNX Runtime |

`browser/` builds the recognition once more, as WebAssembly for a page that wants to hear by itself ([BROWSER.md](BROWSER.md)). It is not a program of the container: the files only lie in the image, beside `languages.json`.

`voice` knows the others only as files to start. `voice-recognize` and `voice` are static binaries; `speak` needs the C library of the base image.

## Data flow

1. A client installs models: it reads `languages.json`, downloads, compares and writes cards (README, "The list").
2. It connects to a socket. `voice` starts the program behind it.
3. The program reads the models and cards from the folder and answers. It ends when it has been idle.

## Trust boundaries

- The two sockets. Their permissions are the only access control. Every limit is in [PROTOCOL.md](PROTOCOL.md).
- The folder of the models. It is mounted read-only. The client compares checksums before it puts a file there.
- The worker in a browser. It gets program, models and sound from its page, which compares the checksums. It fetches nothing itself.
- The container has no network, no writable root and no capabilities.

## Lists

`models/*.json` and `samples/` give `languages.json` (`scripts/languages.py`), checked against `languages.schema.json`. Samples and licence texts of models are files of the release `v<version>`, copies of the models those of the release `models-1`.

`browser.json` is written when the image is built (`scripts/browser.py`), because it has the checksums of the programs built there. Two builds of one commit give the same bytes on every machine; the release compares those made on x86-64 and on arm64. Cargo mixes the name of the building machine into the names of crates with a build script, and those decide the order of the functions, so `scripts/rustc.sh` tells Cargo the same machine everywhere.
