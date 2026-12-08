# offload

One small program that moves routine work off Claude onto a local decision model (Laya, served by Ollama). It prints JSON on stdout and a short human summary on stderr.

The decision model comes from [rawwerks/rdm](https://github.com/rawwerks/rdm) (MIT), pinned to one commit in `Cargo.toml`. Download a prebuilt zip from the releases page; nothing needs to be compiled and no admin rights are needed.

## Setup

Start Ollama, then run any command. The defaults are `OFFLOAD_MODEL_URL=http://127.0.0.1:11434` and `OFFLOAD_MODEL=laya`. If Ollama is not answering, the program says so and tells you to start it.

## Commands

### `offload census <folder> --out census.jsonl`

No model. Lists every file as one record: `path, name, ext, bytes, modified, sha256_16, kind` (kind is document, sheet, slides, image, audio, video, mail, text, archive or other). Dropped files go to `census.jsonl.dropped.jsonl` with a `reason`: `duplicate`, `empty`, `temp`, or a `filter:...` reason.

Filters: `--include-ext pdf,docx`, `--exclude-ext tmp`, `--min-bytes N`, `--max-bytes N`, `--newer 2026-01-01`, `--older 2026-06-30` (dates are UTC).

### `offload sort --items items.jsonl --tree tree.txt --field name [--out sorted.json] [--html view.html]`

Sorts each item into a category tree. The tree is one path per line with ` > ` between levels (or a nested JSON object). Each item is walked down the tree, following every category at least half as likely as the likeliest, and each placement is then checked once more. An item that fits nowhere goes to `Unsorted`. `--html` writes a viewer page you can open in a browser.

### `offload find --text file.md --question "..." [--min-lines 1]`

Halves the text again and again and keeps the smallest passage that answers the question. It returns `{passage, start_line, end_line, calls}`. Claude reads the passage; no language model writes anything.

### `offload check --items items.jsonl --field name --rule "mentions equipment failure" [--threshold 0.7]`

One yes/no decision per item against a rule in plain words. Each item comes back as `pass`, `fail` or `unsure` (unsure means the probability fell between `1 - threshold` and `threshold`).

### `offload compact pre` and `offload compact restore`

Hooks that keep every order you typed across Claude Code's compaction. `pre` reads the PreCompact hook JSON on stdin, writes `<session>.offload-pins.json` beside the session file, and prints summary instructions under 10,000 characters. `restore` is a SessionStart hook (matcher `compact`) that prints the saved orders back as context. Merge `plugin/settings-hooks.json` (`plugin/settings-hooks.windows.json` on Windows, which calls `offload.exe`) into `~/.claude/settings.json`. See [plugin/README.md](../plugin/README.md) for the two ways to install the compactor.

### `offload kit-check`

Reads the managed settings the user can read and reports whether `allowManagedHooksOnly` is set. If it is, user hooks do not run and an administrator has to install the two hooks.

### `offload version`

## Items file

JSON Lines, one object per line, for example `{"id": 1, "name": "Hiking backpack"}`. `--field` names the key to read. `id` (or `path`) is carried through to the output.

## Build from source

`cargo build --release` in this folder (Rust 1.96 or newer). The viewer page for `--html` is copied in from `../viewer/columns.html` at build time; a release build stops if that file is missing, and a debug build skips `--html` with a note.
