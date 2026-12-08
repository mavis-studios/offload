# Install without administrator rights

Everything below installs into your own user folder. Nothing goes into `Program Files` or needs an administrator.

## 1. Ollama (required for `laya-judge`)

Download from https://ollama.com/download and run the installer. On Windows it installs for your user only ([Ollama docs](https://docs.ollama.com/windows)).

Check the version with `ollama --version`. Laya needs **0.40.4 or newer**. If yours is older, run the installer again to update.

Then download the models (Ollama does this; there is nothing else to install):

| Model | Command | Size | Used by |
|---|---|---|---|
| Laya | `ollama pull laya` | 844 MB | `laya-judge` |
| EmbeddingGemma 2 (coming in 0.2.0) | `ollama pull embeddinggemma-2:440m` | about 700 MB | image and audio features |

## 2. uv (required for `ingest-dump`)

uv runs Docling and downloads its own Python.

- **Windows:** download `uv-x86_64-pc-windows-msvc.zip` from https://github.com/astral-sh/uv/releases. Unzip `uv.exe` and `uvx.exe` into `%USERPROFILE%\bin`, then add that folder to your user PATH (Settings → "Edit environment variables for your account").
- **macOS and Linux:** see the [uv install guide](https://docs.astral.sh/uv/getting-started/installation/).

Docling itself needs no install step. The first `ingest-dump` run downloads it.

## 3. ffmpeg (only for audio and video)

Download a build linked from https://ffmpeg.org/download.html, unzip it, and add its `bin` folder to your user PATH.

## Old Office files

Docling needs LibreOffice for old `.doc`, `.xls` and `.ppt` files. The simpler route: open them in Office and save them in the modern format (`.docx`, `.xlsx`, `.pptx`).

## If something is blocked

Some company computers block programs they have not seen before. `kit-check` detects this and tells you which parts are off. It will not try to get around your company's rules.
