# voice

The ears and the voice of [Popcan](https://popcan.app): small programs that turn speech into text and text into speech on your own computer. They have no network and need no graphics card. 73 languages are understood, 54 are spoken.

| Folder | What it is | Licence |
| --- | --- | --- |
| `recognize/` | `voice-recognize`: speech to text behind a unix socket | Apache-2.0 |
| `speak/` | `speak`: text to speech behind a unix socket | **GPL-3.0-or-later** |
| `start/` | `voice`: starts the two when somebody needs them, ends when nobody does | Apache-2.0 |
| `browser/` | the recognition of `recognize/` as WebAssembly for a browser worker | Apache-2.0; the clips in it that of `browser/clips.json` |
| `languages.json` | every language, voice and model: files, checksums, addresses, authors, licences | Apache-2.0 |
| `models/` | what `languages.json` is made from | Apache-2.0 |
| `samples/` | how each voice sounds. Machine speech, made with `speak` | that of the voice, see `languages.json` |
| `vendor/tinyasr/` | the recognition engine, unchanged, at a pinned commit | Apache-2.0 |
| `docs/PROTOCOL.md` | how to talk to both programs, with every error | |
| `docs/BROWSER.md` | how to hear in a browser: files, messages, choice of the program | |
| `docs/MEASUREMENTS.md` | how well and how fast it hears | |

We stand on the work of others. [AUTHORS.md](AUTHORS.md) names them and thanks them.

## Two licences

`speak` links [eSpeak NG](https://github.com/espeak-ng/espeak-ng), which is GPL-3.0-or-later, so `speak` as a whole is GPL-3.0-or-later: [speak/LICENSE](speak/LICENSE), [speak/NOTICE](speak/NOTICE). Everything else we wrote is Apache-2.0: [LICENSE](LICENSE). [NOTICE](NOTICE) lists the parts of others.

They are separate programs. They lie side by side in one image, share no code and never load each other; `voice` starts `speak` as a process of its own. Each release carries the complete source of `speak`, with eSpeak NG, our corrections to it and every crate, as `speak-source.tar.gz`.

Models and voices are not part of the programs. Each has the licence of its author, named in `languages.json`.

## Run

```sh
make image
python3 -I scripts/install.py /srv/voice/models --understand en-ru-uk --voice en_US-kristin-medium --voice uk_UA-lada-medium
docker run --rm --network none --read-only --cap-drop ALL --security-opt no-new-privileges \
  --memory 1200m --pids-limit 128 -v /srv/voice/run:/run/voice -v /srv/voice/models:/models:ro voice
```

The folder of the sockets must be writable for the user 65532, or for the one named with `--user`. The image runs on x86-64 and arm64. Published images are `ghcr.io/popcan-app/voice`.

## The list

`languages.json` follows `languages.schema.json`. Whoever installs a language

1. takes `understood.models[0]`, or another of them that covers more of the wanted languages, together with the models in `always`; and the `model` of the chosen voice,
2. shows the text in `terms` and asks for agreement, if the model names `terms`,
3. downloads each file from the first of its `urls` that answers, and compares size and SHA-256: of `packed` before unpacking, if there is one, and of the file itself after it; unpacking stops at `bytes`,
4. moves it to `file` in the folder of the models,
5. writes `card` unchanged to `<id>.voice.json` there.

`scripts/install.py` does exactly this. Samples are at `samples` + `sample.file`.

The first address is always the maker's, pinned to one commit. `hosted` models also have a copy in our release `models-1`, for the day the first one is gone. Which are hosted:

| Models | Hosted by us | Why |
| --- | --- | --- |
| tinyasr, tinylid, Silero VAD | yes | Apache-2.0 and MIT; the texts are beside them in `models-1` |
| Piper voices | yes | only voices are listed whose recordings, and those of the voice they were tuned from, allow commercial use and copies. Their model card with the credit is one of the files |
| Supertonic 3 | no | copies are allowed, but only with its conditions of use passed on as a binding term. They are downloaded from its maker after the user has accepted them |

This is how we read the licences, not legal advice.

To leave a model out, remove its entry from `models/voices.json` and its files from `samples/`, and run `make list`. All voices of Supertonic are one entry.

## Security

Sound, text and models are treated as hostile: `docs/PROTOCOL.md` has every limit. Report a vulnerability with the private report form of the Security tab, never in a public issue.

## Build

`make check` runs everything; it needs Rust, Node.js, Python 3, Git and a checkout of [formula](https://github.com/popcan-app/formula) beside this one. With `VOICE_MODELS` set to a folder that has `en-ru-uk`, `silero_vad` and `tinylid`, the tests with real speech run too; without it they are skipped. `make image` builds the container, `make trial` speaks and listens in a running one, `make source` packs the source of `speak`.

To move to another version of the recognition engine: replace `vendor/tinyasr`, write `vendor/tinyasr.blobs` from the tree of the new commit, read the difference, and write the manifest anew with `scripts/manifest.py`, then `make list`.
