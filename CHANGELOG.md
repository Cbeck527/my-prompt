# Changelog

All notable changes are documented here. This project follows Semantic
Versioning while remaining pre-1.0, so breaking interface changes increment the
minor version.

## [Unreleased]

## [0.4.2] - 2026-12-07

### Changed

- Every native CI job now pushes to Cachix with the `cachix` CLI instead of
  `cachix-action`, and the self-hosted `x86_64-linux` job uses the runner's own
  Nix instead of running the Nix installer.

### Fixed

- Fixed the release smoke test, which still sent Claude Code input without
  `total_input_tokens` and failed every 0.4.1 release build.

## [0.4.1] - 2026-12-07

Tagged but never published: its release smoke test failed. Use 0.4.2, which
includes these changes.

### Changed

- Replaced the unmaintained `chrono` crate (RUSTSEC-2026-0543) with `jiff`
  for the time segment, which reads `/etc/localtime` directly when `TZ` is
  unset to keep prompt startup time unchanged.
- Replaced NixCI with a GitHub Actions job on a self-hosted `x86_64-linux`
  runner that runs every flake check and the security advisory audit. Tagged
  releases run it in their quality gate instead of waiting for NixCI.

### Fixed

- Updated `serde_json` to 1.0.157 for RUSTSEC-2026-0649 and RUSTSEC-2026-0650,
  and replaced the yanked `pin-project-lite` 0.2.17.

## [0.4.0] - 2026-12-07

Tagged but never published: its release workflow waited for NixCI, which no
longer runs for this repository. Use 0.4.2, which includes these changes.

### Added

- Added the reasoning effort level and the five-hour and seven-day rate-limit
  percentages to the Claude Code status line, as in
  `[Opus high 15k/200k (8%) 5h:24% 7d:41%]`. Each is omitted when Claude Code
  does not report it.

### Changed

- **Breaking:** the Claude Code status line now reads context usage from
  `context_window.total_input_tokens` and requires a Claude Code version that
  sends it; older input hides the Claude segment.
- The Claude Code status line renders the path and Git segments for Claude's
  `workspace.current_dir`, falling back to the process working directory.

## [0.3.1] - 2026-10-10

### Added

- Added a hostname segment after the username in SSH sessions, rendered as
  `chris@host` and detected from `SSH_CONNECTION`, `SSH_CLIENT`, or `SSH_TTY`.
- Added the static Astro portfolio site for `cmb.software/my-prompt/` and its
  path-scoped Cloudflare Workers deployment configuration.
- Added a public Cachix binary cache at `my-prompt.cachix.org` for every
  supported Nix system.

### Changed

- Moved `x86_64-linux` CI and quality checks to NixCI, with GitHub Actions
  retaining native `aarch64-linux`, `aarch64-darwin`, and release work.
- Refreshed Rust, website, and Nix dependencies, including `gix` 0.89, which
  drops the yanked `bisync` crate, and `dirs` 7.

## [0.3.0] - 2026-08-05

### Fixed

- Replaced machine-specific raw dependency metadata with a reproducible,
  human-readable third-party license report.
- Made GitHub build provenance conditional on public repository visibility so
  private releases do not require GitHub Enterprise Cloud.
- Made release candidates validate the assembled archives and checksums without
  publishing them.
- Used repository secrets for Apple signing so private repositories on GitHub
  Free can release.
- Added the temporary signing keychain to `codesign`'s search list before
  signing macOS release binaries.
- Verified standalone macOS binaries with `codesign`'s notarization requirement
  instead of an app-only Gatekeeper assessment.

### Changed

- **Breaking:** release archives contain `THIRD_PARTY_LICENSES.html` instead of
  `THIRD_PARTY_LICENSES.json`.

## [0.2.1] - 2026-08-05

### Changed

- Refreshed dependencies and removed a redundant Fish setup integration test.

## [0.2.0] - 2026-08-05

First supported public release.

### Added

- Nix package and Home Manager module with evaluation checks.
- Claude Code status-line rendering and canonical Fish initialization.
- Strict CI, Dependabot, dependency policy, release provenance, and
  signed/notarized Apple Silicon macOS builds.
- Project, vendored-source, and Rust dependency license notices in release
  archives.

### Changed

- **Breaking:** release assets are versioned target archives rather than raw,
  platform-named binaries.
- **Breaking:** an empty `NO_COLOR` value no longer disables color; the variable
  must be nonempty, matching the NO_COLOR convention.
- Git CLI status uses `--no-optional-locks` and streams output without buffering
  the entire child process result.
- Render-time environment state is captured once before parallel work begins.
- The built-in benchmark reports the direnv path actually selected.

### Removed

- Unused hostname module and unused benchmark/test dependencies.
- Unrelated vendored async-Rust skill.

## [0.1.0] - 2026-07-31

Private milestone before the supported public release.

[Unreleased]: https://github.com/cbeck527/my-prompt/compare/v0.4.2...HEAD
[0.4.2]: https://github.com/cbeck527/my-prompt/compare/v0.4.1...v0.4.2
[0.4.1]: https://github.com/cbeck527/my-prompt/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/cbeck527/my-prompt/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/cbeck527/my-prompt/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/cbeck527/my-prompt/compare/v0.2.1...v0.3.0
[0.2.1]: https://github.com/cbeck527/my-prompt/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/cbeck527/my-prompt/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/cbeck527/my-prompt/releases/tag/v0.1.0
