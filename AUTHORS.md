# Thank you

This repository is a thin shell. What makes it hear and speak was made by the people below, who gave years of work away for everybody to use. We are grateful to each of them. If something here works well, the praise is theirs; if it does not, the fault is probably ours.

If you are one of them and we got your name, link or licence wrong, or you want to be named differently, please open an issue. We will correct it at once. The same if you do not want your voice here: we will take it out.

## What runs in the program that hears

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

## What runs in the program that speaks

### eSpeak NG, by Jonathan Duddington, Reece H. Dunn and the eSpeak NG contributors

- **Link:** https://github.com/espeak-ng/espeak-ng
- **Licence:** GPL-3.0-or-later
- **We use it for:** turning text into sounds for most of the Piper voices. It is linked into `speak`, with small corrections for Assamese, Bengali, Odia, Uzbek and Kyrgyz that the Piper project wrote (`speak/espeak/letters.patch`).

Thank you for thirty years of teaching a computer to read a hundred languages, most of which nobody would have paid for.

### Piper, by Michael Hansen, the Open Home Foundation and contributors

- **Link:** https://github.com/OHF-Voice/piper1-gpl
- **Licence:** GPL-3.0-or-later
- **We use it for:** its voices, the order of sounds they expect and the tables they need.

Thank you for proving that a natural voice fits on a very small computer, and for writing down so carefully where every voice comes from.

### Supertonic 3, by Supertone Inc.

- **Links:** https://huggingface.co/supertone-oss-archive/supertonic-3, https://github.com/supertone-oss-archive/supertonic
- **Licence:** the model BigScience Open RAIL-M, with conditions of use that everybody who uses it has to accept; the example code MIT
- **We use it for:** ten voices in 31 languages. The order in which `speak` runs its networks follows the example code.

Thank you for one model that speaks so many languages so well, and for leaving it open when the project ended.

### ONNX Runtime, by Microsoft and contributors

- **Link:** https://github.com/microsoft/onnxruntime
- **Licence:** MIT
- **We use it for:** running every voice.

Thank you for making the same model run everywhere.

### ort, by pyke.io and contributors

- **Link:** https://github.com/pykeio/ort
- **Licence:** MIT or Apache-2.0
- **We use it for:** reaching ONNX Runtime from Rust.

Thank you for a bridge one can walk over without looking down.

### zyphra-textnorm, by Zyphra, with rules by NVIDIA (NeMo) and data by the Unicode CLDR project

- **Links:** https://github.com/Zyphra/zyphra-textnorm, https://github.com/NVIDIA/NeMo-text-processing, https://github.com/unicode-org/cldr
- **Licence:** MIT, Apache-2.0 and Unicode-3.0
- **We use it for:** numbers, dates and times as words in 43 languages.

Thank you for knowing how everybody counts.

### whatlang, by Sergey Potapov and contributors

- **Link:** https://github.com/greyblake/whatlang-rs
- **Licence:** MIT
- **We use it for:** finding the language of a text.

Thank you for an answer in microseconds.

### Tables of sounds

- **pinyin-data and phrase-pinyin-data, by mozillazg:** https://github.com/mozillazg/pinyin-data, https://github.com/mozillazg/phrase-pinyin-data, MIT. Chinese.
- **orthography2ipa, by TigreGotico:** https://github.com/TigreGotico/orthography2ipa, Apache-2.0. Xhosa, Sesotho and Setswana.
- **Epitran, by David R. Mortensen:** https://github.com/dmort27/epitran, MIT. Xhosa and Setswana.
- **The CLDR transform for Xhosa, by Martin Jansche and Unicode:** https://github.com/unicode-org/cldr, Unicode-3.0.

Thank you for writing down what others only hear.

### The other crates

`speak` also uses crates by the authors of rand, regex, unicode-normalization, serde and libc, and more that these stand on. `speak/THIRD-PARTY` names every one with its licence. Thank you to all of them.

### Debian and distroless, by the Debian Project and Google

- **Links:** https://www.debian.org, https://github.com/GoogleContainerTools/distroless
- **Licence:** each part its own; the texts are in the image under `/usr/share/doc`
- **We use them for:** the few system libraries in the container image, among them the GNU C Library and libstdc++.

Thank you for a system one can take almost everything out of.

## Who lent their voices

Every Piper voice was trained by Michael Hansen or by the people its model card names, on recordings that somebody made and gave away. Behind most of them is a person who read thousands of sentences aloud. Thank you, each of you.

| Recordings by | Language | Voices | Licence | Link |
| --- | --- | --- | --- | --- |
| AI4Bharat | Assamese, Odia | `as_IN-rasa_female-medium`, `as_IN-rasa_male-medium`, `or_IN-rasa_female-medium`, `or_IN-rasa_male-medium` | CC-BY-4.0 | https://huggingface.co/datasets/ai4bharat/Rasa |
| Bangor University, Techiaith | Welsh | `cy_GB-bu_tts-medium` | CC-BY-4.0 | https://huggingface.co/datasets/techiaith/bu-tts-cy-en |
| Cori Samuel, LibriVox reader; data set by Bryce Beattie | English | `en_GB-cori-high` | Public domain | https://librivox.org, https://brycebeattie.com/files/tts/ |
| LibriVox reader; data set by Bryce Beattie | English | `en_US-kristin-medium` | Public domain | https://librivox.org, https://brycebeattie.com/files/tts/ |
| Tux, LibriVox reader; data set by carlfm01 | Spanish | `es_ES-carlfm-medium` | Public domain | https://github.com/carlfm01/my-speech-datasets |
| ClArTTS, MBZUAI | Arabic | `ar_JO-clartts-medium` | CC-BY-4.0 | https://www.clartts.com/, https://huggingface.co/datasets/MBZUAI/ClArTTS |
| Marco Baccarani (Committa), serena-synthetic-it-27h; no person read it, the voice is a synthetic one of Qwen3-TTS | Italian | `it_IT-serena-medium`, `it_IT-serena-high` | CC-BY-4.0 | https://huggingface.co/datasets/committa/serena-synthetic-it-27h |
| czyzi0, The MC Speech Dataset | Polish | `pl_PL-mc_speech-medium` | CC0-1.0 | https://www.kaggle.com/datasets/czyzi0/the-mc-speech-dataset |
| Edresson Casanova | Portuguese | `pt_BR-edresson-medium` | CC-BY-4.0 | https://github.com/Edresson/TTS-Portuguese-Corpus |
| FestCat, UPC and Collectivat | Catalan | `ca_ES-upc_ona-medium` | CC-BY-SA-3.0-ES | https://collectivat.cat/asr#upc-festcat-tts-corpora ([archived](https://web.archive.org/web/20240418001030/https://collectivat.cat/asr)) |
| Google | Bengali | `bn_BD-google-medium` | CC-BY-SA-4.0 | https://www.openslr.org/37/ |
| Google | English | `en_GB-northern_english_male-medium` | CC-BY-SA-4.0 | https://www.openslr.org/83/ |
| Google | Gujarati | `gu_IN-google-medium` | CC-BY-SA-4.0 | https://openslr.org/78/ |
| Google | Kannada | `kn_IN-google-medium` | CC-BY-SA-4.0 | https://openslr.org/79/ |
| Google | Malayalam | `ml_IN-google-medium` | CC-BY-SA-4.0 | https://openslr.org/63/ |
| Google | Marathi | `mr_IN-google-medium` | CC-BY-SA-4.0 | https://openslr.org/64/ |
| Google | Nepali | `ne_NP-google-medium` | CC-BY-SA-4.0 | https://www.openslr.org/43/ |
| Google | Sinhala | `si_LK-google-medium` | CC-BY-SA-4.0 | https://openslr.org/30/ |
| Google | Tamil | `ta_IN-google-medium` | CC-BY-SA-4.0 | https://openslr.org/65/ |
| Google | Telugu | `te_IN-google-medium` | CC-BY-SA-4.0 | https://openslr.org/66/ |
| Google and North-West University | Afrikaans, Sesotho, Setswana, Xhosa | `af_ZA-google-medium`, `st_ZA-google-medium`, `tn_ZA-google-medium`, `xh_ZA-google-medium` | CC-BY-SA-4.0 | https://openslr.org/32/ |
| ISSAI | Kazakh | `kk_KZ-issai-high` | CC-BY-4.0 | https://github.com/IS2AI/Kazakh_TTS |
| ISSAI | Tatar | `tt_RU-issai_female-medium` | CC-BY-4.0 | https://github.com/IS2AI/TatarTTS |
| Itzune, HiTZ (Aholab) | Basque | `eu_ES-antton-medium` | CC-BY-4.0 | https://huggingface.co/datasets/itzune/antton-dataset |
| Itzune, HiTZ (Aholab) | Basque | `eu_ES-maider-medium` | CC-BY-4.0 | https://huggingface.co/datasets/itzune/maider-dataset |
| Kyubyong Park, LibriVox reader Gilles | French | `fr_FR-gilles-medium` | CC0-1.0 | https://www.kaggle.com/datasets/bryanpark/french-single-speaker-speech-dataset |
| Kyubyong Park, LibriVox reader Harri | Finnish | `fi_FI-harri-medium` | CC0-1.0 | https://www.kaggle.com/bryanpark/finnish-single-speaker-speech-dataset |
| Kyubyong Park, LibriVox reader Rapunzelina | Greek | `el_GR-rapunzelina-medium` | CC0-1.0 | https://www.kaggle.com/datasets/bryanpark/greek-single-speaker-speech-dataset |
| MaryTTS, UPMC | French | `fr_FR-upmc-medium` | CC-BY-SA-4.0 | https://github.com/marytts/upmc-jessica-data, https://github.com/marytts/upmc-pierre-data |
| National Library of Norway, Sprakbanken | Norwegian | `no_NO-talesyntese-medium` | CC0-1.0 | https://www.nb.no/sprakbanken/en/resource-catalogue/oai-nb-no-sbr-15/ ([archived](https://web.archive.org/web/20231129194817/https://www.nb.no/sprakbanken/en/resource-catalogue/oai-nb-no-sbr-15/)) |
| National Library of Norway, Sprakbanken | Swedish | `sv_SE-nst-medium` | CC0-1.0 | https://www.nb.no/sprakbanken/en/resource-catalogue/oai-nb-no-sbr-17/ |
| NVIDIA, reader Cori Samuel (LibriVox) | English | `en_GB-cori-medium`, `en_US-hifi_tts_92-medium` | CC-BY-4.0 | https://www.openslr.org/109/ |
| r-dh | Dutch | `nl_BE-rdh-medium` | CC0-1.0 | https://github.com/r-dh/dutch-vl-tts |
| Vincent Aubanel, Maria Luisa Garcia Lecumberri and Martin Cooke, Sharvard corpus | Spanish | `es_ES-sharvard-medium` | CC-BY-3.0 | https://datashare.ed.ac.uk/handle/10283/574 |
| Junichi Yamagishi, Pierre-Edouard Honnet, Philip Garner and Alexandros Lazaridis, SIWIS French corpus | French | `fr_FR-siwis-medium` | CC-BY-4.0 | https://datashare.is.ed.ac.uk/handle/10283/2353 |
| SOVA.ai, Virtual Assistant, LLC | Russian | `ru_RU-natasha-medium` | CC-BY-4.0 | http://dataset.sova.ai/SOVA-TTS/natasha, https://github.com/sovaai/sova-dataset |
| speech-uk, egorsmkv | Ukrainian | `uk_UA-lada-medium` | Apache-2.0 | https://huggingface.co/datasets/speech-uk/opentts-lada |
| Atli Þór Sigurgeirsson and others, Talrómur 1 | Icelandic | `is_IS-talromur-medium` | CC-BY-4.0 | http://hdl.handle.net/20.500.12537/104 |
| Thorsten Müller | German | `de_DE-thorsten-medium` | CC0-1.0 | https://github.com/thorstenMueller/Thorsten-Voice |
| Cassia Valentini-Botinhao and Junichi Yamagishi, University of Edinburgh, CSTR | English | `en_GB-alba-medium` | CC-BY-4.0 | https://datashare.ed.ac.uk/handle/10283/3270 |
| University of Tartu | Estonian | `et_EE-news-medium` | CC-BY-4.0 | https://metashare.ut.ee/repository/browse/speech-corpus-of-estonian-news-sentences/37b7c5d6a0d411eebb4773db10791bcfb0c0cf788d2d4030bfaf2f2e6e55dd8d/ |
| VAIS | Vietnamese | `vi_VN-vais1000-medium` | CC-BY-4.0 | https://ieee-dataport.org/documents/vais-1000-vietnamese-speech-synthesis-corpus |
| Volunteers of the voice data sets of Nabu Casa and the Open Home Foundation | Bulgarian, Chinese, Dutch, English, German, Hungarian, Italian, Nepali, Polish, Portuguese, Romanian, Russian, Slovak, Spanish | `bg_BG-dimitar-medium`, `zh_CN-chaowen-medium`, `nl_NL-ronnie-medium`, `nl_BE-flemishguy-medium`, `nl_NL-alex-medium`, `nl_BE-nathalie-medium`, `nl_NL-pim-medium`, `en_US-joe-medium`, `de_DE-kerstin-medium`, `hu_HU-berta-medium`, `hu_HU-imre-medium`, `hu_HU-anna-medium`, `it_IT-paola-medium`, `ne_NP-chitwan-medium`, `pl_PL-gosia-medium`, `pl_PL-darkman-medium`, `pt_BR-faber-medium`, `pt_PT-tugao-medium`, `pt_BR-cadu-medium`, `pt_BR-jeff-medium`, `ro_RO-mihai-medium`, `ru_RU-dmitri-medium`, `ru_RU-denis-medium`, `sk_SK-lili-medium`, `es_ES-davefx-medium` | CC0-1.0 | https://github.com/OHF-Voice/voice-datasets |

Most of these voices did not start from nothing. They were tuned from one of two others:

| Recordings by | Voice | Licence | Link |
| --- | --- | --- | --- |
| NVIDIA, Hi-Fi Multi-Speaker English TTS, read by Cori Samuel for LibriVox | `hifi_tts_92` | CC-BY-4.0 | https://www.openslr.org/109/ |
| r-dh, dutch-vl-tts | `rdh` | CC0-1.0 | https://github.com/r-dh/dutch-vl-tts |

The Bengali voice also learned from CMU INDIC (http://festvox.org/cmu_indic/index.html), Copyright (c) 2009-2017 Carnegie Mellon University; its notice is in the model card.

The Swedish voice was trained by KBLab at the National Library of Sweden.

The texts of the licences:

- CC0-1.0: https://creativecommons.org/publicdomain/zero/1.0/legalcode
- CC-BY-3.0: https://creativecommons.org/licenses/by/3.0/legalcode
- CC-BY-4.0: https://creativecommons.org/licenses/by/4.0/legalcode
- CC-BY-SA-3.0-ES: https://creativecommons.org/licenses/by-sa/3.0/es/legalcode.es
- CC-BY-SA-4.0: https://creativecommons.org/licenses/by-sa/4.0/legalcode
- Apache-2.0: https://www.apache.org/licenses/LICENSE-2.0

A licence for recordings is not a permission to speak in the name of a person. The moral and personal rights of the readers stay with them, and the University of Edinburgh says so expressly for the voice of Alba: any use derogatory to her is prohibited.

The authors of the recordings do not endorse Popcan. Their recordings were turned into voices by those who trained them.

The voices were changed by us in no way. The samples in `samples/` were made with `speak`: they are machine speech, not recordings of people.

## What the models that hear learned from, and how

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
- **We use it for:** measuring every language. The two recordings in `recognize/tests/sound` come from it, and 36 of the 38 in `browser/clips`, with which a browser finds out whether it is fast enough. They were converted to raw samples and are otherwise unchanged. `browser/clips.json` names each one.

Thank you to the authors, and to everybody who sat down and read the sentences aloud.

### Common Voice, by Mozilla and its volunteers

- **Links:** https://commonvoice.mozilla.org, read from the copy at https://huggingface.co/datasets/fsicoli/common_voice_17_0
- **Licence:** CC0-1.0
- **We use it for:** the clips in Turkmen and Tatar in `browser/clips`, two languages FLEURS does not have. Converted to raw samples and otherwise unchanged. We do not know who speaks and nobody should try to find out.

Thank you to everybody who gave a sentence, and to those who listened to it.

### The sounds that are not speech

- **ESC-50, by Karol J. Piczak:** https://github.com/karolpiczak/ESC-50, CC BY-NC 3.0. Rain, dogs, engines, keyboards: 100 of its recordings showed us that the program keeps quiet when nobody speaks.
- **GTZAN, by George Tzanetakis and Perry Cook:** 40 pieces of music for the same purpose. It is known without a clear licence.

We only listened to both while measuring. Nothing of them is in this repository or in the models.

### faster-whisper, by SYSTRAN, and Speaches, by Fedir Zadniprovskyi

- **Links:** https://github.com/SYSTRAN/faster-whisper, https://github.com/speaches-ai/speaches
- **Licence:** MIT
- **We use them for:** something good to compare with. Popcan listened with them first.

Thank you for carrying us until here.
