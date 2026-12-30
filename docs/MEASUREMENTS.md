# Measurements

Taken on 2026-12-30 with the engine at the commit in `models/recognize.json`, on an AMD EPYC 7763 (AVX2, no AVX-512). Compared with Speaches and its model `faster-whisper-small` in 8 bits, which Popcan used before.

## Wrong words

100 sentences a language from the test part of FLEURS, percent of wrong words, less is better; for Chinese and Japanese percent of wrong characters. Case and punctuation do not count. Both were told the language.

| | en | ru | uk | lt | de | es | fr | pl | tr | zh | ja | hi |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| tinyasr, clean | 7.4 | 6.2 | 6.6 | 11.6 | 8.2 | 5.2 | 8.7 | 7.6 | 8.6 | 10.3 | 6.8 | 11.8 |
| Whisper small, clean | 6.5 | 14.9 | 17.1 | 67.1 | 16.7 | 4.9 | 12.8 | 17.1 | 15.9 | 13.0 | 13.1 | 54.6 |
| tinyasr live, clean | 7.3 | 6.2 | 6.6 | 12.1 | 7.6 | 4.7 | 8.8 | 7.6 | 8.6 | 10.3 | 10.1 | 11.8 |
| tinyasr, telephone | 8.7 | 7.0 | 7.2 | 13.0 | 9.1 | 6.0 | 10.6 | 8.9 | 8.1 | 10.9 | 8.4 | 14.2 |
| Whisper small, telephone | 7.0 | 13.3 | 19.9 | 72.4 | 12.5 | - | - | - | - | - | - | - |
| tinyasr, noise | 16.2 | 16.2 | 15.7 | 22.9 | 19.9 | 10.6 | 20.8 | 14.8 | 13.4 | 15.3 | 9.1 | 15.5 |
| Whisper small, noise | 13.3 | 27.2 | 44.0 | 92.6 | 35.8 | - | - | - | - | - | - | - |
| tinyasr, telephone and noise | 26.2 | 25.9 | 26.4 | 33.6 | 30.8 | 15.6 | 34.8 | 25.1 | 18.9 | 19.5 | 13.2 | 19.6 |
| tinyasr, clean, without sentences that hold digits | 6.6 | 5.5 | 6.2 | 8.5 | 7.6 | 5.1 | 7.1 | 6.7 | 6.9 | 10.2 | 5.7 | 11.2 |
| Whisper small, the same | 5.9 | 11.8 | 17.5 | 67.0 | 10.0 | 4.8 | 11.8 | 15.7 | 14.6 | 12.8 | 11.9 | 55.6 |

- Telephone: 8 kHz, 300 to 3400 Hz, µ-law. Noise: pink, 10 dB under the voice. Both are made by a program, not recorded.
- `-` was not measured. Hindi with Whisper is 30 sentences.
- Better than Whisper small beyond chance (95 % of 4000 random redraws of the sentences) in ru, uk, lt, de, fr, pl, tr, zh, ja and hi. No difference that can be told in Spanish and in clean and noisy English. Worse in English by telephone, by 0.7 to 2.9 points.
- Live words are as good as whole phrases, except in Japanese. Live de, es, lt and uk are 86, 83, 67 and 98 sentences.
- Not tried: people who speak freely, children, accents, dialects, real telephone lines, and the languages outside this table.

## Codes read out

60 codes of 4 to 8 digits a language, read by synthetic voices at telephone quality: clean, noisy, or bad (noise and lost packets). Percent of codes that are right.

| | en | ru | uk | de | es | fr | pl |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| tinyasr | 76.7 | 80.0 | 78.3 | 78.3 | 78.3 | 61.7 | 80.0 |
| of these clean | 83.3 | 100.0 | 100.0 | 95.5 | 95.7 | 100.0 | 94.7 |
| bad | 53.3 | 56.5 | 47.4 | 47.1 | 50.0 | 34.5 | 63.2 |
| Whisper small | 91.7 | 70.0 | 41.7 | 83.3 | 73.3 | 63.3 | 71.7 |

One code in four or five is wrong, mostly because digits are missing. Do not act on a heard code without a second look.

## Which language

Percent of phrases whose language is guessed wrong, from the first seconds of speech:

| Candidates | 1 s | 2 s | 3 s | whole | whole, telephone | whole, noise |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| all 78 languages | 39.2 | 15.9 | 9.3 | 2.6 | 7.0 | 14.9 |
| the 12 above | 25.4 | 8.3 | 3.8 | 0.7 | 2.3 | 4.7 |
| en, ru, uk, lt | 24.8 | 9.8 | 3.8 | 0.7 | 1.2 | 7.5 |
| en, ru, uk | 12.7 | 3.0 | 1.3 | 1.0 | 0.0 | 2.3 |
| en and the spoken one | 8.5 | 3.1 | 1.5 | 0.2 | 1.5 | 1.5 |

After one second Lithuanian (64 %), German (47 %), Polish (39 %) and Russian (37 %) are the weakest of the 12. Offer only the languages somebody speaks, and trust a guess from less than two seconds little. A guess takes about 0.06 s for 3 s of speech.

Two sentences in English and Russian after each other: 26 to 28 % wrong words when it is told Russian, 52 to 53 % when it is told English, because the other half is then left out. Start a new recognition after each phrase.

## When nobody speaks

Recordings in which something was heard:

| | tinyasr | tinyasr live | Whisper small |
| --- | ---: | ---: | ---: |
| silence, hiss, pink noise (15) | 0 | 0 | 0 |
| ESC-50: animals, rain, engines, breath (100) | 0 | 0 | 18 |
| music, some of it sung (40) | 7 | 14 | 10 |

What tinyasr heard in music was in hip-hop and pop only. Whisper made up phrases such as "Thank you for watching!".

@SPEED@
## Review of the engine

Read by us at the pinned commit; about 16,900 lines, no dependencies.

- **Files and network:** no network, no other programs. It opens only files whose path it is given; we give it bytes that were checked against the manifest. On arm64 it reads from `/proc` and `/sys` which cores it may use, and everywhere a few variables that choose kernels.
- **Unsafe code:** in the kernels for matrices (`kernels.rs`, `lid/gemm.rs`), the pool of threads (`par.rs`) and the C interface, which is not built here. The kernels we read check the lengths with `assert!`, also in release builds, before they touch memory. This was a reading, not a proof.
- **Hostile sound:** 758 random inputs with broken numbers, clicks and cuts: no crash and no fault of memory. Not-a-number values can make it several times slower; they cannot come through our socket, which takes whole numbers.
- **Broken models:** 8,591 changed files of models, speech finder and language finder: refused, or run with nonsense. No fault of memory. 51 stopped in an integer overflow that our build checks for; the runner answers `internal` and goes on. The reader checks every size against the file. Models outside the manifest are never loaded.
- **Data:** by its author trained mainly on YODAS v3, videos published under Creative Commons. Whether single videos carried the right licence nobody can check. The code of the training and a full list of the data are not published.

Both were tried on x86-64 with AddressSanitizer and all assertions, on the kernels for AVX2, AVX and SSE2 (the last two with few inputs). The kernels for AVX-512, VNNI and arm64 were not. The arm64 program was only started under emulation, not on a real processor.
