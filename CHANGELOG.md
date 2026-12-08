# Changelog

All notable changes to Offload (KIT-001) are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Planned
- Image and audio understanding with EmbeddingGemma 2
- A sample knowledge base for `graph-ask`
- Recorded end-to-end runs on Windows and macOS
- Trying the compactor in a live Enterprise session
- Viewer checks in Safari and Edge

## [0.2.1] - 2026-12-08

### Added
- `docs/for-it.md`: answers for IT and security reviewers (checksums, build records, building from source, what the compactor stores, network use).
- A `.sha256` checksum file beside each program zip on the release page.
- A signed build record (GitHub artifact attestation) for each program zip. Check one with `gh attestation verify <zip> --repo mavis-studios/offload`.
- `docs/releasing.md`: the release checklist.

### Changed
- The Rust compiler is pinned (`cli/rust-toolchain.toml`, 1.100.0), and builds use `--locked`, so a build from source uses the same versions as the release.
- The README shows the version and a download link under the title.

## [0.2.0] - 2026-12-07

### Added
- The `offload` program (Rust, prebuilt zips for Windows, macOS on Apple and Intel chips, and Linux). Commands: `census`, `sort`, `find`, `check`, `compact pre`, `compact restore`, `kit-check` and `version`. No administrator rights needed.
- `offload sort` places items in a category tree and leaves an item unsorted rather than misfile it (`--abstain`, default 1.5). `--html` writes a page you can open in a browser.
- The columns viewer (`viewer/columns.html`): one file, no network. It shows sorted output or any table as columns you click through. Drop a `.json` or `.jsonl` file on it to load your own data.
- The compactor in `plugin/`, with two routes: settings hooks that work on any account unless an administrator sets `allowManagedHooksOnly` (`offload kit-check` reports which), and a Claude Code mod for personal or API accounts or an organization plugin.
- A release workflow that builds the program for four targets when a `KIT-001-v*` tag is pushed.
- Docs: the program, the viewer and the compactor in the README, and install steps for the program on Windows and macOS, including clearing the macOS download mark on your own files.
- Evidence for the new tests in `docs/evidence.md`.

### Changed
- Mavis Studios logo at the top of the README.
- The planned image and audio work moved from 0.2.0 to 0.3.0.

### Known limits
- `sort` leaves some items unsorted, and in our test it left one item unsorted that had a right answer.
- The compactor has not been tried in a live Enterprise session. The mod route does not run on Team or Enterprise sign-ins unless an administrator installs it for the organization.
- The viewer was checked in headless Chrome only.

## [0.1.1] - 2026-12-07

### Added
- macOS install steps without admin rights: Ollama, uv and ffmpeg in your home folder.
- `kit-check` finds Ollama and uv in those folders, starts the Ollama server, and clears the macOS download mark on programs in the user's own folders.

### Fixed
- `laya-judge` used the Windows-only `curl.exe`. It now uses `curl`, with `curl.exe` on Windows.

## [0.1.0] - 2026-12-07

### Added
- `kit-check`: first-run check that records which parts work on this computer.
- `graph-ask`: factual answers by lookup in a knowledge base.
- `laya-judge`: local decisions with Laya in Ollama, behind a one-time accuracy check.
- `ingest-dump`: folders of mixed files converted to Markdown and JSON with Docling.
- Docs: how it works, evidence, and install without administrator rights.
- Apache-2.0 license.

[Unreleased]: https://github.com/mavis-studios/offload/compare/KIT-001-v0.2.1...HEAD
[0.2.1]: https://github.com/mavis-studios/offload/compare/KIT-001-v0.2.0...KIT-001-v0.2.1
[0.2.0]: https://github.com/mavis-studios/offload/releases/tag/KIT-001-v0.2.0
[0.1.1]: https://github.com/mavis-studios/offload/releases/tag/KIT-001-v0.1.1
[0.1.0]: https://github.com/mavis-studios/offload/releases/tag/KIT-001-v0.1.0
