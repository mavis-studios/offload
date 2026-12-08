# Install without administrator rights

Everything below installs into your own user folder. Nothing goes into `Program Files` or `/Applications`, and nothing needs an administrator.

## 1. Ollama (required for `laya-judge`)

- **Windows:** download from https://ollama.com/download and run the installer. It installs for your user only ([Ollama docs](https://docs.ollama.com/windows)).
- **macOS:** download `ollama-darwin.tgz` from the [latest Ollama release](https://github.com/ollama/ollama/releases/latest). Make a folder `ollama` in your home folder, and double-click the download to unpack it there. Then add it to your PATH: open Terminal and run `echo 'export PATH="$HOME/ollama:$PATH"' >> ~/.zshrc`, then open a new Terminal window. `kit-check` starts the Ollama server when it is not running. The program is signed by Ollama's developer, so macOS lets it run. (If Ollama.app is already installed, that works too.)

Check the version with `ollama --version`. Laya needs **0.40.4 or newer**. If yours is older, run the installer again to update.

Then download the models (Ollama does this; there is nothing else to install):

| Model | Command | Size | Used by |
|---|---|---|---|
| Laya | `ollama pull laya` | 844 MB | `laya-judge` |
| EmbeddingGemma 2 (coming in 0.2.0) | `ollama pull embeddinggemma-2:440m` | about 700 MB | image and audio features |

## 2. uv (required for `ingest-dump`)

uv runs Docling and downloads its own Python.

- **Windows:** download `uv-x86_64-pc-windows-msvc.zip` from https://github.com/astral-sh/uv/releases. Unzip `uv.exe` and `uvx.exe` into `%USERPROFILE%\bin`, then add that folder to your user PATH (Settings → "Edit environment variables for your account").
- **macOS:** download `uv-aarch64-apple-darwin.tar.gz` (Apple silicon) or `uv-x86_64-apple-darwin.tar.gz` (Intel) from https://github.com/astral-sh/uv/releases. Unpack it and move `uv` and `uvx` into `~/.local/bin`. Add that folder to your PATH the same way as Ollama: `echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.zshrc`.
- **Linux:** see the [uv install guide](https://docs.astral.sh/uv/getting-started/installation/).

Docling itself needs no install step. The first `ingest-dump` run downloads it.

## 3. ffmpeg (only for audio and video)

Download a build for your system linked from https://ffmpeg.org/download.html. On Windows, unzip it and add its `bin` folder to your user PATH. On macOS, move the `ffmpeg` program into `~/.local/bin`.

On macOS, a program downloaded through a browser may be stopped the first time it runs. `kit-check` clears that mark for programs in your own folders, which needs no administrator rights.

## Old Office files

Docling needs LibreOffice for old `.doc`, `.xls` and `.ppt` files. The simpler route: open them in Office and save them in the modern format (`.docx`, `.xlsx`, `.pptx`).

## If something is blocked

Some company computers block programs they have not seen before. `kit-check` detects this and tells you which parts are off. It will not try to get around your company's rules.
