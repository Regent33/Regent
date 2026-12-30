# ADR-049: Parakeet hears English on this computer, Whisper the rest

Date: 2026-12-22 · Status: accepted · Extends: ADR-029

## Context

Local listening was Whisper small. It took about a second on a sentence and got
4 to 29% of words wrong on real recordings. The owner asked for accuracy and
speed, on computers unlike their own as well as on theirs.

`src/crates/regent-voice-server/tests/hearing.rs` plays the same clips to each
recognizer. Words wrong:

| Recordings | Whisper small | Parakeet v3 | Parakeet v2 | Parakeet unified |
| --- | --- | --- | --- | --- |
| LibriSpeech dev-clean, 400 clips, 40 speakers | 4.3% | 2.6% | 2.1% | **1.7%** |
| EdAcc, 360 clips of conversation, 26 accents | 28.8% | 21.8% | 23.9% | **21.4%** |
| FLEURS English, 200 clips | 7.1% (100 clips) | 5.4% | 5.1% | **4.8%** |

"Ultra" (2.7%) and the smaller "Redux" (3.4%) were behind on LibriSpeech. On
one-word answers to a permission card, unified got 43 of 50 right, the other two
40. v3 is the fastest: a sentence takes the voice server about 165 ms, against
260 ms for unified and 1,070 ms for Whisper.

## Decision

- **English goes to `parakeet-unified-en-0.6b` (int8).** It runs on the sherpa-onnx
  already shipped, so no installer changes. Its licence is the NVIDIA Open Model
  License; Regent downloads it from the sherpa-onnx release and doesn't
  redistribute it.
- **Long recordings are cut in their pauses**, at 28 seconds or less. Whisper hears
  only its first 30 seconds, and ten minutes at once ended the server with
  Parakeet.
- **Whisper keeps everything else**: other languages, auto-detect, and any
  English turn Parakeet returns empty. Parakeet did that on about 2% of accented
  clips, and Whisper never did.
- **Audio is raised to full level over a faint hiss first.** The App turns
  automatic gain off and suppresses noise. Without this step, v3 returned
  nothing for 3 of 400 clear sentences and got 188 words wrong instead of 131.

## On other computers

| Constraint | What happens |
| --- | --- |
| New or updated install | Nothing extra to install. Voice starts on Whisper; Parakeet (about 500 MB) downloads the first time someone speaks English and takes over when ready |
| Under 12 GB of memory | Whisper only, and no download. The voice server holds about 2.5 GB with Parakeet and 1.5 GB with Whisper |
| 12 GB or more | Whisper is unloaded when Parakeet takes over. It loads again, and stays, once a turn needs it |
| Nobody talks for 10 minutes | The models leave memory. Holding the keys or opening a call loads them again (`REGENT_VOICE_REST_MINUTES`, 0 = never) |
| Disk under 3 GB free, offline, or `REGENT_VOICE_AUTODOWNLOAD=0` | No download. Whisper listens, and the voice log says why |
| A damaged or replaced file | The archive must match a pinned SHA-256 before it is unpacked |
| A computer that can't load it | sherpa ends the whole process on such errors. After two such stops in a row Parakeet is left alone and Whisper listens |
| A metered connection, or a preference | Settings → Voice → Recognizer, or `regent voice stt set whisper --model whisper`. A chosen Whisper size, folder or language does the same |

## Costs

- About 1 GB more memory while the voice server runs, and 0.7 GB more disk. Whisper's files stay for the other languages.
- Only English was measured. Parakeet v3 covers 25 European languages and could
  hear them the same way once someone measures it on real recordings.
- If the release replaces the archive, the checksum stops new downloads until
  the new file is measured and pinned. Whisper covers that gap.
