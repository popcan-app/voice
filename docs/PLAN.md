# Plan

## Goals

- Hear and speak many languages on an ordinary processor, without a network and without a graphics card.
- One list from which a client can install any language by itself, with checksums, licences and credits.
- Take no memory while nobody speaks.

## Non-goals

- Downloading models, keeping recordings or deciding who may use the sockets.
- Cloning voices.

## Phases

1. The three programs, the list, the samples and the image: done.
2. Mirror `models-1` and the first release: open.

## Follow-ups

- Fuzz targets for both protocols, run at night. Today hostile input is covered by tests and `make trial`.
