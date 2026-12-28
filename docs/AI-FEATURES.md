# Umfa local AI features

Optional, on-device features. No chat bots. The lists below the rules were made from memory on 2026-12-24: their sizes and licences are **not verified or tested**.

## Chosen (28 December 2026)

Sizes are the download, read from each project's own listing that day. None is
downloaded, built or tested yet. MB is a million bytes.

| Job | Model | MB | Licence |
|---|---|---|---|
| Explain a tool's options | Qwen3 0.6B | 523 | Apache 2.0 |
| Search files and settings by meaning | multilingual-e5-small, 8-bit | 135 | MIT |
| Text from images | Tesseract: English, Hindi, Bengali, page direction | 7 | not checked |
| Voice typing, live captions | Whisper base, 5-bit (small is 190) | 60 | MIT |
| Search photos (English only) | CLIP ViT-B/32, 8-bit | 156 | MIT |
| Group photos by face | YuNet, SFace 8-bit | 10 | MIT, Apache 2.0 |
| Read aloud: English, Hindi | Kokoro 82M, 8-bit, two voices | 93 | Apache 2.0 |
| Read aloud: Bengali | Piper `bn_BD-google-medium` | 77 | data CC BY-SA 4.0 |
| Translate English with Hindi and Bengali | Firefox's models, four directions | 89 | MPL 2.0 |
| Cleaner microphone | DeepFilterNet's ready LADSPA plugin | 53 | not checked |
| Webcam background | MediaPipe selfie segmenter | 0.25 | not checked |
| Cut out a background | U²-Net small (full: 176) | 5 | Apache 2.0 |
| Enlarge a photo | Real-ESRGAN general x4 | 5 | not checked |
| Erase an object | LaMa | 208 | Apache 2.0 |

About 1.4 GB if everything is turned on. Engines from Ubuntu 26.04 (ONNX
Runtime, llama.cpp, whisper.cpp, Tesseract, eSpeak NG) add about 27 MB. Ollama
(1.76 GB) is not needed on a user's computer.

**Do not use these Piper voices:** `en_US-lessac` (research licence only),
`en_US-hfc_female`, `hi_IN-pratham` and `hi_IN-priyamvada` (non-commercial).

**Not packaged in Ubuntu, so to be built:** the translation engine (Bergamot)
and the webcam and enlarging engines. Real-ESRGAN's model needs converting to
ONNX first.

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
