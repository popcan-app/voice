# Hearing in a browser

The recognition of `voice-recognize` as WebAssembly, for a page that writes speech down on the device of the listener. Same engine, same models, same words.

## Files

They lie in `/opt/voice/share/voice/browser/` of the image, in `share/voice/browser/` of the archives, and each is a file of the release.

| File | What it is |
| --- | --- |
| `browser.json` | the list: names, sizes and SHA-256 of the others |
| `hear.js` | the worker, a classic script without imports |
| `hear.d.ts` | the types of its messages |
| `hear-relaxed.wasm`, `hear-simd.wasm` | the program, with relaxed and with plain SIMD |
| `clip-<model>.s16` | a recording of 4.5 to 5.5 s for each recognizer: signed 16-bit little-endian samples, 16 kHz, one channel |

`browser.json`:

| Field | Meaning |
| --- | --- |
| `format`, `version` | 1, and the version of the release |
| `worker` | `file`, `bytes`, `sha256` |
| `programs` | the best first: `file`, `bytes`, `sha256` and `probe`, a tiny WebAssembly module in Base64 with the instructions the program needs. Take the first whose `probe` passes `WebAssembly.validate` |
| `clips` | `model` (the `name` in `languages.json`), `language`, `text` (what the native program writes for it), `file`, `bytes`, `sha256` |

The models are the unpacked files of `languages.json`: `silero_vad`, `tinylid` and one recognizer.

## Policy of the page

The worker needs `'wasm-unsafe-eval'` in `script-src`. Loaded from its address it has the policy of the answer that carries `hear.js`, so the page needs nothing but a `worker-src` (or `script-src`) that allows this address; only a worker from a `blob:` takes the policy of the page. No threads, so no isolation headers.

## Messages

The page fetches everything, compares the checksums and hands over bytes. The worker fetches nothing. Exact types are in `hear.d.ts`.

To the worker:

| `type` | Fields | What happens |
| --- | --- | --- |
| `load` | `program`, `speech` (silero_vad), `guess` (tinylid), `model`: `ArrayBuffer` each | once in the life of a worker. Another model needs another worker, because the memory of WebAssembly never shrinks. Without `guess` every `start` has to name a language |
| `start` | `phrase`, a number of the page's choice; `language`, or `among`, languages to choose from; `live` | begins a phrase. An open one is forgotten. Without both, all languages of the model are candidates |
| `push` | `phrase`, `sound`: `Int16Array`, 16 kHz, one channel | without `live` it is only kept |
| `end` | `phrase` | the phrase is written down |
| `cancel` | `phrase` | it is forgotten, nothing more is answered for it. Work already begun is finished first; to stop at once, end the worker |

`push`, `end` and `cancel` for a phrase that is not open are ignored.

From the worker:

| `type` | Fields | When |
| --- | --- | --- |
| `loaded` | `languages`, `memory` in bytes, `spent` in ms | after `load` |
| `words` | `phrase`, `text` | only with `live`: all words so far, not final, replacing those before |
| `phrase` | `phrase`, `text`, `language`, `spent`: ms of work for the whole phrase | after `end`, final. No speech: an empty `text`, and no `language` unless one was given |
| `failed` | `phrase`, `code`, `message` | the phrase is over |

| `code` | Meaning |
| --- | --- |
| `input` | a message at the wrong time |
| `language` | the model does not have the language, or it cannot be guessed |
| `limit` | more than 120 s in one phrase |
| `model` | a file is not a model of this version |
| `engine` | the program did not start or crashed. Every later message fails too: end the worker |

## Is a device fast enough

`load` the model, write the clip of the model down once without counting, then again, and divide `spent` by the length of the clip. The text must be that of the list.

## Tests

`make browser` compares the words of every clip whose model is in `VOICE_MODELS` in node, `make browsers` in Chromium and WebKit. A release is built only when all clips agree in both browsers and the native program still writes what the list says.
