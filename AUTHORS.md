# Thank you

This repository is a thin shell. What makes it hear was made by the people below, who gave years of work away for everybody to use. We are grateful to each of them. If something here works well, the praise is theirs; if it does not, the fault is probably ours.

If you are one of them and we got your name, link or licence wrong, or you want to be named differently, please open an issue. We will correct it at once.

## What runs in the program

### tinyasr, by dkaraush

- **Link:** https://github.com/dkaraush/tinyasr
- **Licence:** Apache-2.0
- **We use it for:** all of the recognition. It turns sound into words, finds the end of a phrase and writes the punctuation, without a single dependency, on a processor nobody would call fast. The source is in `vendor/tinyasr`, unchanged.

Thank you for a program so small and so clear that it can be read from beginning to end.

### The TinyASR models, by dkaraush and Telegram Messenger

- **Link:** https://huggingface.co/TelegramMessenger/TinyASR
- **Licence:** Apache-2.0
- **We use them for:** 38 models for speech in 75 languages, and `tinylid`, which hears which language is spoken.

Thank you for not stopping at the large languages. The Uzbek model was made together with [kotib.ai](https://kotib.ai/), who helped to collect the speech and to measure it. Thank you as well.

### Silero VAD, by the Silero Team

- **Link:** https://github.com/snakers4/silero-vad
- **Licence:** MIT
- **We use it for:** telling speech from silence, noise and music, before anything else listens.

Thank you for the small model that half of the world's voice programs quietly rely on.

### Whisper, by Alec Radford, Jong Wook Kim, Tao Xu, Greg Brockman, Christine McLeavey and Ilya Sutskever (OpenAI)

- **Link:** https://github.com/openai/whisper
- **Licence:** MIT
- **We use it for:** `tinylid` is built on the encoder of Whisper tiny.

Thank you for opening the weights and showing how far one model can go.

### Serde, serde_json, and RustCrypto

- **Links:** https://github.com/serde-rs/serde and https://github.com/serde-rs/json, by David Tolnay, Erick Tryzelaar and contributors; https://github.com/RustCrypto/hashes, by the RustCrypto developers
- **Licence:** MIT or Apache-2.0
- **We use them for:** the messages on the socket and the manifest; the checksums of the models.

Thank you for code one never has to think about.

## What the models learned from, and how

### YODAS v3, by the ESPnet community

- **Link:** https://huggingface.co/datasets/espnet/yodas3
- **Licence:** CC BY 4.0 for the dataset; the recordings in it were published under CC BY 3.0
- **Used for:** the main source of speech for the TinyASR models, according to their author.

Thank you for collecting more than a million hours, and thank you to every person who published a video under a Creative Commons licence. Your voices taught these models.

### Zipformer, icefall and k2, by Daniel Povey, Zengwei Yao and the k2-fsa community

- **Link:** https://github.com/k2-fsa/icefall
- **Licence:** Apache-2.0
- **Used for:** the shape of the recognizers and the recipes they were trained with.

Thank you for years of open research that made small models good.

### NeMo, by NVIDIA

- **Link:** https://github.com/NVIDIA-NeMo/NeMo
- **Licence:** Apache-2.0
- **Used for:** a part of the training of the models (the transducer loss).

Thank you for sharing the tools of the trade.

## What we test with

### FLEURS, by Alexis Conneau, Min Ma, Simran Khanuja, Yu Zhang, Vera Axelrod, Siddharth Dalmia, Jason Riesa, Clara Rivera and Ankur Bapna (Google)

- **Link:** https://huggingface.co/datasets/google/fleurs
- **Licence:** CC BY 4.0
- **We use it for:** measuring every language. The two recordings in `recognize/tests/sound` come from it, converted to raw samples and otherwise unchanged.

Thank you to the authors, and to everybody who sat down and read the sentences aloud.
