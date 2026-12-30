# Talking to voice-recognize

A unix stream socket. Every message is one byte that names its kind, four bytes of length (little-endian) and that many bytes. A connection may hold several recognitions, one after another. The file permissions of the socket and of its folder are the only access control.

## To the server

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

## From the server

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
| `internal` | a bug. Other connections go on |

## The process

- It ends with 0 when nobody was connected for `--idle` seconds, and removes its socket. Whoever needs it starts it again and retries the connection.
- It ends with 70 when one step took longer than `--stuck` seconds.
- Models are loaded when a language is first needed. `--keep` says how many stay in memory.
