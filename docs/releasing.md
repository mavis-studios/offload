# Releasing a new version

Every release changes the version in the same places, so a reader sees the same number everywhere.

1. Add an entry to `CHANGELOG.md` under a new `## [X.Y.Z] - YYYY-MM-DD` heading. Move the items from `Unreleased` into it.
2. Set `"version"` in `KIT.json` to `X.Y.Z`.
3. Update the version line under the README title: `**Version X.Y.Z** (YYYY-MM-DD)`.
4. Update the README status line: `**Status: alpha (vX.Y.Z).**`.
5. If the kit has a program or plugin with its own version (for example `Cargo.toml` or `.claude-plugin/plugin.json`), set it to `X.Y.Z` too.
6. Publish the release with the tag `KIT-NNN-vX.Y.Z`. Use the changelog entry as the release notes and mark it as latest.
7. Update the kit's row in the organization's kits table (`profile/README.md` in the `.github` repository): set **Latest version** to `vX.Y.Z (YYYY-MM-DD)`, linked to the release.
8. Download the release zip without signing in, and check that it opens.

Version numbers follow [Semantic Versioning](https://semver.org/): a fix is a patch (0.1.0 to 0.1.1), a new part or a changed skill is a minor version (0.1.1 to 0.2.0).
