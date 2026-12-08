# Changelog

All notable changes to Offload (KIT-001) are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed
- Mavis Studios logo at the top of the README.

### Planned
- Image and audio understanding with EmbeddingGemma 2
- A sample knowledge base for `graph-ask`
- Recorded end-to-end runs on Windows and macOS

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

[Unreleased]: https://github.com/mavis-studios/offload/compare/KIT-001-v0.1.1...HEAD
[0.1.1]: https://github.com/mavis-studios/offload/releases/tag/KIT-001-v0.1.1
[0.1.0]: https://github.com/mavis-studios/offload/releases/tag/KIT-001-v0.1.0
