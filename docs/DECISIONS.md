# Decisions

Numbered and dated; a later decision supersedes an earlier one by number, never by silent edit (docs/RULES.md WORK-6).

## 1. One repository, two licences (2026-12-30)

`speak/` links eSpeak NG and is therefore GPL-3.0-or-later as a whole. Everything else is Apache-2.0. The two sides are separate programs that talk over sockets, so they may lie in one image and one repository. The source of `speak`, complete and buildable without network, is a file of every release (formula DECISIONS 41).

## 2. Models in a release of their own (2026-12-30)

`models-1` holds copies of the models we may host, apart from the versions of the programs, because they are 6.6 GB and rarely change. The maker's address comes first in the list. A changed file needs a new tag: a file that is in the release is never replaced.

## 3. Uploads go in portions (2026-12-30)

GitHub allows 80 requests a minute and 500 an hour that create content. A release has about 400 files, so its workflow uploads 40 at a time with a pause, into a draft that becomes visible when it is complete. A failed run is started again and goes on with the same draft.

## 4. A list of its own for the browser (2026-12-30)

`browser.json` names the worker, the two WebAssembly programs and a clip for every recognizer. It is not part of `languages.json`: that list is in the repository and says what can be installed, this one has checksums of files that exist only after a build. Whoever hears in a browser needs both, and takes them from the same version.

## 5. Two programs, no threads (2026-12-30)

Relaxed SIMD roughly halves the work of the slower models but not every browser has it, so there is one program with it and one without. Threads would need headers that break pages framed by others, so there are none.
