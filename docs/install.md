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
| EmbeddingGemma 2 (coming in a later version) | `ollama pull embeddinggemma-2:440m` | about 700 MB | image and audio features |

## 2. uv (required for `ingest-dump`)

uv runs Docling and downloads its own Python.

- **Windows:** download `uv-x86_64-pc-windows-msvc.zip` from https://github.com/astral-sh/uv/releases. Unzip `uv.exe` and `uvx.exe` into `%USERPROFILE%\bin`, then add that folder to your user PATH (Settings → "Edit environment variables for your account").
- **macOS:** download `uv-aarch64-apple-darwin.tar.gz` (Apple silicon) or `uv-x86_64-apple-darwin.tar.gz` (Intel) from https://github.com/astral-sh/uv/releases. Unpack it and move `uv` and `uvx` into `~/.local/bin`. Add that folder to your PATH the same way as Ollama: `echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.zshrc`.
- **Linux:** see the [uv install guide](https://docs.astral.sh/uv/getting-started/installation/).

Docling itself needs no install step. The first `ingest-dump` run downloads it.

## 3. ffmpeg (only for audio and video)

Download a build for your system linked from https://ffmpeg.org/download.html. On Windows, unzip it and add its `bin` folder to your user PATH. On macOS, move the `ffmpeg` program into `~/.local/bin`.

On macOS, a program downloaded through a browser may be stopped the first time it runs. `kit-check` clears that mark for programs in your own folders, which needs no administrator rights.

## 4. The `offload` program (optional)

The program lists, sorts, searches and checks (see the [README](../README.md#the-program-one-example-each)). It is one file. Nothing is installed, and nothing needs an administrator.

1. Open the latest release: https://github.com/mavis-studios/offload/releases/latest. Download the zip for your system:

   | System | File |
   |---|---|
   | Windows | `offload-x86_64-pc-windows-msvc.zip` |
   | Mac with an Apple chip (M1 or newer) | `offload-aarch64-apple-darwin.zip` |
   | Mac with an Intel chip | `offload-x86_64-apple-darwin.zip` |
   | Linux | `offload-x86_64-unknown-linux-gnu.zip` |

   Not sure which Mac you have? Apple menu → About This Mac. "Chip: Apple M..." means Apple chip. "Processor: Intel..." means Intel.
2. Unzip it into a new folder `offload` in your home folder: `%USERPROFILE%\offload` on Windows, `~/offload` on macOS. The zip holds one file: `offload.exe` on Windows, `offload` elsewhere.
3. Add that folder to your user PATH, so Claude Code and the compactor can find the program.
   - **Windows:** Settings → "Edit environment variables for your account" → Path → New → `%USERPROFILE%\offload`. Then open a new terminal.
   - **macOS:** open Terminal and run `echo 'export PATH="$HOME/offload:$PATH"' >> ~/.zshrc`, then open a new Terminal window.
4. Check it: `offload version` prints `offload 0.2.1`.

To check that the download is the real one (checksum and build record), or to build it yourself from source, see [for-it.md](for-it.md).

The commands `sort`, `find` and `check` talk to Ollama at `http://127.0.0.1:11434` and the `laya` model. To use another address or model, set `OFFLOAD_MODEL_URL` or `OFFLOAD_MODEL` in your user environment.

### macOS: the download mark

A file downloaded through a browser carries a mark ("quarantine"), and macOS may refuse to start the program with a message that it cannot check it for malicious software or that the developer cannot be verified. The program is not signed with an Apple developer certificate, so this is expected. You can clear the mark on files in your own folders without administrator rights. In Terminal:

```
xattr -dr com.apple.quarantine ~/offload
```

Then run `offload version` again. Do this only for files you downloaded yourself from the release page, and not for anything outside your own folders. If a company policy still blocks the program, stop there; Offload does not try to get around it. We have not yet run the macOS build on a Mac ourselves.

### Windows: the download warning

Windows may show "Windows protected your PC" the first time. Choose "More info", then "Run anyway". Or, before unzipping, right-click the zip, open Properties and tick "Unblock". If your company blocks the program, stop there. We have not yet run the Windows build on a Windows computer ourselves.

## 5. The compactor (optional)

Needs the program above. Two routes, one for each kind of account; see [plugin/README.md](../plugin/README.md). `offload kit-check` tells you which one fits.

## Old Office files

Docling needs LibreOffice for old `.doc`, `.xls` and `.ppt` files. The simpler route: open them in Office and save them in the modern format (`.docx`, `.xlsx`, `.pptx`).

## If something is blocked

Some company computers block programs they have not seen before. `kit-check` detects this and tells you which parts are off. It will not try to get around your company's rules.
