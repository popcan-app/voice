# Talking to the container

Two unix stream sockets in the folder mounted at `/run/voice`:

| Socket | Program | What it does |
| --- | --- | --- |
| `recognize.sock` | `voice-recognize` | sound in, words out |
| `speak.sock` | `speak` | text in, sound out |

The permissions of the sockets (`--mode`, 660) and of their folder are the only access control. The two protocols have nothing in common but the sockets.

## Life

1. `voice` runs first and opens both sockets. Nothing else runs yet; it takes less than 1 MB.
2. When somebody connects, it starts the program behind that socket and hands the open socket over. The connection waits meanwhile, so the client does nothing special.
3. A program ends after `--idle` seconds without a connection and gives its memory back. `voice` keeps the socket and starts the program again for the next connection.
4. When the last program has ended because it was idle, or nobody came for `--idle` seconds, `voice` removes both sockets and ends with 0, and the container stops. `--idle 0` keeps everything running.

What a client does:

- The socket is missing or refuses: start the container, wait until `connect` succeeds, go on.
- The connection closes without an answer: the container was just ending, or the program crashed. Try again once. If it happens again, say that it failed and show the log of the container.
- The code `start`: do not try again before something in the folder of the models has changed.

A program that crashes takes only its own connections along. `voice` writes its exit status to the log and starts it again for the next connection.

Languages and voices may be added while everything runs. A model is written under another name and renamed when it is complete; the card of a voice comes last. Before a model is removed, its cards are removed first.

## recognize.sock

Every message is one byte that names its kind, four bytes of length (little-endian) and that many bytes. A connection may hold several recognitions, one after another.

### To the server

| Kind | Content | Limit |
| --- | --- | --- |
| `S` | JSON, starts a recognition | 16 KiB |
| `A` | sound: signed 16-bit little-endian samples, one channel | 64 KiB |
| `E` | empty: the sound is over | |
| `C` | empty: forget this recognition, nothing more is answered for it | |

Fields of `S`, all optional; an unknown field is an error:

| Field | Meaning |
| --- | --- |
| `language` | the language spoken, for example `ru` |
| `among` | the languages to choose from. Languages that are not installed are left out. Without `language` and `among` every installed language is a candidate |
| `rate` | 16000 (default) or 8000 |
| `partial` | `true`: words while somebody speaks. `false` (default): the whole sound is heard first, which reads slightly better and costs less |
| `hints` | up to 32 names or words, of 64 characters each, that are likely |

The language is fixed for one recognition. To follow somebody who changes the language, start a new recognition after each phrase.

### From the server

Every message has the kind `J` and holds JSON with a `type`:

| `type` | Fields | When |
| --- | --- | --- |
| `ready` | | after `S` |
| `language` | `language`, `probability` | the language was chosen; with `partial` after about 3 s of speech, or at the first pause |
| `partial` | `text` | not final, replaces the `partial` before it |
| `pause` | `at`, `ended` | a pause at this second, and how likely the speaker has finished (over 0.5: yes) |
| `phrase` | `text`, `start`, `end` | final words, in seconds from the start of the sound |
| `done` | `text`, `language`, `seconds`, `spent` | the end: all phrases, the length of the sound, seconds of work. No speech: an empty `text` without a `language` |
| `error` | `code`, `message` | the end of the connection |

| `code` | Meaning |
| --- | --- |
| `busy` | more connections than `--peers` |
| `input` | a message that does not follow this page |
| `language` | the language is not installed |
| `limit` | more sound than `--longest` |
| `timeout` | nothing came for `--silent` seconds, or the recognition took more than twice `--longest` |
| `model` | the file of a model is missing or not the one of the manifest |
| `start` | the program does not start, usually because no recognizer or one of the two files in `always` is missing |
| `internal` | a bug. Other connections go on |

`voice-recognize` compares each model with the checksum built into it and refuses any other file. It ends with 70 when one step took longer than 60 s.

## speak.sock

One connection is one request. The client sends one line of JSON, at most 64 KiB, ended by a line feed. An unknown field is an error.

| Field | Meaning |
| --- | --- |
| `text` | up to 8000 characters |
| `voice` | the `id` of a voice. It wins over `language` |
| `language` | speak this language, for example `ru`, with the first voice installed for it |
| `prefer` | languages the listener reads, the most liked first. Without `voice` and `language` the language is found in the text; where that is unsure, `prefer` decides |
| `speed` | 0.5 to 2, default 1 |
| `list` | `true`: only list the voices |

The answer to `list` is `{"voices": [{"voice": "...", "language": "ru", "name": "..."}]}`. A card that is broken or whose model is missing is left out and named in the log.

The answer to `text`:

1. One line of JSON: `{"language": "ru", "voice": "...", "rate": 22050}`, or an error, and nothing follows it.
2. Pieces of sound: four bytes of length (little-endian), then so many bytes of signed 16-bit little-endian samples, one channel, `rate` in a second. A piece is one sentence or a pause. Play the first while the next is made.
3. A length of 0, then one more line: `{}`, or an error that came up on the way. What was sent before is good.

A client that hangs up stops the work after the current sentence. One text is spoken at a time, others wait.

An error is `{"error": "<code>", "message": "..."}`:

| `error` | Meaning |
| --- | --- |
| `busy` | eight requests are here already |
| `request` | not one line of JSON as described here, longer than 64 KiB, or a `speed` out of range |
| `timeout` | the request did not arrive within 10 s, or paused for 5 s |
| `empty` | no text |
| `length` | more than 8000 characters, more than 15 minutes of sound, or a piece without a pause of more than 40 s |
| `voice` | no such voice |
| `language` | no voice for this language. For a script that no installed voice reads, this is the moment to offer one |
| `model` | a file of the voice is missing or damaged |
| `start` | the program does not start |
| `internal` | a bug. The voice is loaded again for the next request |

`message` is for the log and not for people. `speak` does not compare checksums: whoever installs a voice has to.

A client that stops reading is given up after 30 s.

## Options

    voice --run DIR --models DIR [--idle 300] [--threads N] [--steps 8] [--mode 660]

| Option | Meaning |
| --- | --- |
| `--threads` | threads of each program, by default the number of processors, at most 4 |
| `--steps` | how often a Supertonic voice is refined, 2 to 16. 5 is a third quicker and reads slightly worse in some languages |

`voice` ends with 2 when an option is wrong or a socket cannot be opened.
