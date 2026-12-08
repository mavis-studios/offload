# For IT and security reviewers

Short answers to the questions an IT team asks before allowing Offload on a work computer. Every claim here can be checked against the files in this repository.

## Are the release builds checksummed or signed?

**Checksummed and attested: yes. Code-signed: no.**

- **Checksums.** Each program zip on the release page has a matching `.sha256` file, made by the same build job. GitHub also shows the SHA-256 of every release file on the release page. Check a download:
  - Windows (PowerShell): `Get-FileHash offload-x86_64-pc-windows-msvc.zip -Algorithm SHA256`
  - macOS: `shasum -a 256 offload-aarch64-apple-darwin.zip`

  Compare the result with the `.sha256` file.
- **Build provenance (attestation).** From v0.2.1, each zip has a signed record, made with GitHub's artifact attestations (Sigstore), that it was built by this repository's [release workflow](../.github/workflows/release.yml) from a named commit. Check it with the GitHub CLI:

  ```
  gh attestation verify offload-x86_64-pc-windows-msvc.zip --repo mavis-studios/offload
  ```

  A pass means the file came from this repository's own build, not from someone's laptop.
- **Code signing.** The programs are **not** signed with an Apple Developer ID or a Windows Authenticode certificate. macOS and Windows show a warning the first time; see [install.md](install.md). If your policy requires signed programs, build from source (next section) and sign the result with your own certificate.

## Can IT build from source with pinned versions?

**Yes.** Everything that goes into the build is pinned:

| What | Pinned by |
|---|---|
| Rust compiler | `cli/rust-toolchain.toml` (1.100.0) |
| Every library and its exact version | `cli/Cargo.lock`, used with `--locked`, so the build fails rather than pick a different version |
| The decision-model library (RDM) | one git commit in `cli/Cargo.toml` (`3af8ffc41e64463c612ca99b55e16cdfb69e4d2f`) |
| The source itself | the release tag, for example `KIT-001-v0.2.1` |

Build steps, on a machine with [rustup](https://rustup.rs) installed:

```
git clone --branch KIT-001-v0.2.1 https://github.com/mavis-studios/offload
cd offload/cli
cargo build --release --locked
```

The program is at `cli/target/release/offload` (`offload.exe` on Windows). The release workflow runs these same commands on GitHub's machines.

## The compactor: what is stored, and where?

There are two routes ([plugin/README.md](../plugin/README.md)). Neither sends anything off the computer: the only network address either one uses is Ollama on `127.0.0.1`.

- **Route A (settings hooks, the one that works on Team and Enterprise accounts).** Removes nothing. Before Claude Code shortens a conversation, `offload compact pre` copies the messages the user typed into a small file beside Claude Code's own conversation log, in the user's `~/.claude/projects/` folder. Afterward, `offload compact restore` puts them back into the conversation. Claude Code's built-in summary still does the shortening. There is no drawer.
- **Route B (a Claude Code mod; personal or API accounts, or installed by an administrator).** Replaces the built-in summary. Old tool results it removes from the conversation are first written in full to a **drawer** file: `~/.claude/offload/drawer/<session>.jsonl` (`%USERPROFILE%\.claude\offload\drawer\` on Windows). One JSON line per item, each with an id, so it can be read back with `/offload-recall`. Files rotate at about 3 MiB. If the drawer cannot be written, nothing is removed.

**Handle the drawer like Claude Code's own logs.** It holds the same content Claude Code already keeps in plain text under `~/.claude/projects/`, which can include file contents and command output. It stays in the user's profile, is never uploaded, and is not deleted automatically. To clear it, delete the folder. To keep it out of backups or sync, exclude `~/.claude/` as you would for Claude Code itself.

## Network use, in one list

- **Ollama** at `127.0.0.1:11434`, on the same computer.
- **Downloads** the user makes on purpose: the release page, Ollama, uv, Docling and its models on first use.
- **Nothing else.** No telemetry, no account and no remote server.

## Report a security problem

Use this repository's private vulnerability reporting (Security tab → "Report a vulnerability"). See [SECURITY.md](https://github.com/mavis-studios/.github/blob/main/SECURITY.md).
