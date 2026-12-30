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

### Serde, serde_json, itoa and zmij, by David Tolnay, Erick Tryzelaar and contributors

- **Links:** https://github.com/serde-rs/serde, https://github.com/serde-rs/json, https://github.com/dtolnay/itoa, https://github.com/dtolnay/zmij
- **Licence:** MIT or Apache-2.0; zmij MIT
- **We use them for:** the messages on the socket and the manifest.

Thank you for code one never has to think about.

### sha2, digest and the other crates of RustCrypto, by the RustCrypto developers

- **Links:** https://github.com/RustCrypto/hashes, https://github.com/RustCrypto/traits, https://github.com/RustCrypto/utils
- **Licence:** MIT or Apache-2.0
- **We use them for:** the checksums of the models.

They stand on **generic-array** by Bartłomiej Kamiński and Aaron Trent (https://github.com/fizyk20/generic-array, MIT) and **typenum** by Paho Lurie-Gregg and Andre Bogus (https://github.com/paholg/typenum, MIT or Apache-2.0). Thank you all for making the careful way the easy one.

### memchr, by Andrew Gallant

- **Link:** https://github.com/BurntSushi/memchr
- **Licence:** MIT or Unlicense
- **We use it for:** reading JSON quickly.

Thank you for the joy of fast and well explained code.

### Rust, by the Rust Project and its contributors

- **Link:** https://www.rust-lang.org, with the crates `libc` and `cfg-if`
- **Licence:** MIT or Apache-2.0
- **We use it for:** everything we wrote here.

Thank you for a language in which a program may listen to strangers and still let us sleep.

### musl, by Rich Felker and contributors

- **Link:** https://musl.libc.org
- **Licence:** MIT
- **We use it for:** programs that run on any Linux, without anything beside them.

Thank you for twenty years of saying no to what is not needed.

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

### The sounds that are not speech

- **ESC-50, by Karol J. Piczak:** https://github.com/karolpiczak/ESC-50, CC BY-NC 3.0. Rain, dogs, engines, keyboards: 100 of its recordings showed us that the program keeps quiet when nobody speaks.
- **GTZAN, by George Tzanetakis and Perry Cook:** 40 pieces of music for the same purpose. It is known without a clear licence.

We only listened to both while measuring. Nothing of them is in this repository or in the models.

### Piper and its voices, by Michael Hansen, the Open Home Foundation and the people who lent their voices

- **Link:** https://github.com/OHF-Voice/piper1-gpl
- **Licence:** GPL-3.0 for the program; each voice has its own
- **We use it for:** reading made-up codes aloud when we measure. It is not a part of the program.

Thank you to everybody who gave a voice to a machine so that others can be heard.

### faster-whisper, by SYSTRAN, and Speaches, by Fedir Zadniprovskyi

- **Links:** https://github.com/SYSTRAN/faster-whisper, https://github.com/speaches-ai/speaches
- **Licence:** MIT
- **We use them for:** something good to compare with. Popcan listened with them first.

Thank you for carrying us until here.
