# Umfa local AI features

Optional, on-device features. No chat bots. Listed from memory on 2026-12-24: candidates, sizes and licences are **not yet verified or tested**.

## Rules
- Off by default. Each model is downloaded only when the user turns the feature on.
- Runs locally on an ordinary CPU. No GPU required.
- On 4 GB machines, load one model at a time and unload it when idle.
- Models suggest; the user confirms. Nothing changes settings or deletes files on its own.
- Easy to remove, with the download size shown before install.
- System health (full disk, failing drive, broken updates) uses ordinary rules, not AI.

## Build first

| # | Feature | Candidate | Approx. size |
|---|---|---|---|
| 1 | Search files by meaning | all-MiniLM-L6-v2, multilingual-e5-small, EmbeddingGemma | 100–500 MB |
| 2 | Find settings by plain words | Same model as 1 | no extra |
| 3 | Copy and search text in images and scans | Tesseract, PaddleOCR | 5–30 MB per language |
| 4 | Voice typing | Whisper (whisper.cpp), Vosk | 75–500 MB |

## Later

| # | Feature | Candidate |
|---|---|---|
| 5 | Search photos by description | CLIP, SigLIP |
| 6 | Group photos by face | YuNet, SFace |
| 7 | Read text aloud | Piper, Kokoro |
| 8 | Live captions | Whisper, Vosk |
| 9 | "Hey Umfa" wake word | openWakeWord |
| 10 | Describe images for blind users | SmolVLM, Moondream |
| 11 | Offline translation | Bergamot, Argos Translate |
| 12 | Spelling and grammar | Harper, LanguageTool (rule-based) |
| 13 | Summarise or rewrite selected text | Small Qwen, Gemma or SmolLM |
| 14 | Turn plain sentences into actions | FunctionGemma, small Qwen |
| 15 | Remove microphone noise | RNNoise, DeepFilterNet |
| 16 | Blur or replace webcam background | MediaPipe Selfie Segmentation |
| 17 | Remove photo backgrounds | U²-Net |
| 18 | Sharpen or enlarge old photos | Real-ESRGAN |
| 19 | Erase unwanted objects from photos | LaMa |
| 20 | Generate video subtitles | Whisper |
| 21 | Suggest folders for Downloads | Model from 1 |
| 22 | Find duplicate photos | CLIP, or image fingerprints |

## Needs research

| # | Feature | Note |
|---|---|---|
| 23 | Warn about suspicious links or files | No model identified that can be trusted for this |

## Hardware note
Features 10, 13 and 19 are likely too slow or too large for a 4 GB machine. Offer them only where the hardware can run them.
