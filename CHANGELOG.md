# Changelog

Notable changes to Tomatui are recorded here.

## [Unreleased]

## [0.2.4] - 2026-12-24

### Security

- Updated rustix to 1.1.6 for RUSTSEC-2026-0486.

### Changed

- Replaced the unmaintained chrono crate with jiff for local dates. The statistics file and its date format stay the same.

## [0.2.3] - 2026-12-12

### Fixed

- Kept the timer running while the computer sleeps on macOS and Linux. Closing a laptop lid used to pause the current phase until the computer woke up. Changing the system clock does not affect the timer.
- Saved settings and statistics through a temporary file, so a crash, power loss, or full disk during a save no longer leaves a broken file that blocks later sessions. Symlinked settings files, such as ones managed in a dotfiles repository, keep pointing at their target.

### Security

- Updated serde_json to 1.0.157 for RUSTSEC-2026-0649, RUSTSEC-2026-0650, and RUSTSEC-2026-0659.

### Changed

- Updated the development and release toolchain to Rust 1.100.1. The minimum supported Rust version stays at 1.93.
- Documented how release versions are chosen.

## [0.2.2] - 2026-09-28

### Added

- Desktop notifications with the bundled tomato icon on macOS, Linux, and Windows.
- Default notification sounds on macOS and Windows, and desktop theme notification sounds on supported Linux desktops.
- Native notification sound checks on macOS and Windows, plus Linux completion sound-hint coverage.

## [0.2.1] - 2026-09-16

### Changed

- Wait until the next visible timer change instead of polling every 100 milliseconds. Keyboard input still wakes the event loop immediately.
- Avoid redraws for ignored keys and per-character string allocations in minimal mode.
- Keep the READMEs short and move detailed instructions to linked user guides.

### Fixed

- Account for elapsed time before handling pause and phase-switch input, and exit promptly when a phase finishes in `quit` mode.

### Added

- CLI process tests on all supported CI platforms and real-terminal E2E tests on Linux and macOS, including completion, persistence, resize, and terminal restoration.

## [0.2.0] - 2026-09-16

### Added

- Set durations directly with `tomatui 30m` or `tomatui 45m 10m`. Duration options also accept whole minutes and hours, and help includes common examples.

- Launch the full timer with `tomatui` or one-line mode with `tomatui -m`. Existing `start` commands remain supported.
- Choose `ask`, `start`, or `quit` when a phase ends, with `--on-end` when launching or saving configuration. Existing settings keep automatic transitions.
- Add one minute to the current phase with `+` or the up arrow.
- Show a summary of completed work when the timer exits.

### Changed

- Simplified the full timer display and added a compact layout for smaller terminals.
- Use a thick block progress bar while preserving the original red, green, and blue phase colors.
- Refreshed both READMEs with a full timer demo, a standalone one-line demo, a statistics example, and clearer installation paths.

### Fixed

- Center the visible clock glyphs, labels, and controls consistently.
- Keep statistics errors visible and report them after restoring the terminal.

## [0.1.5] - 2026-09-12

### Changed

- Added a recording of the one-line timer, including pause, resume, and quit, to both READMEs.
- Documented the Linux binary's glibc 2.39 requirement and the Cargo installation alternative.

## [0.1.4] - 2026-09-12

### Added

- Prebuilt binaries for macOS (Apple Silicon and Intel), Linux (x86-64), and Windows (x86-64), with SHA256 checksums.

### Changed

- Put the editor-side timer workflow and Rust-free installation instructions at the start of both READMEs.

## [0.1.3] - 2026-09-12

### Changed

- Updated the development and release toolchain to Rust 1.98.1.

## [0.1.2] - 2026-08-30

### Fixed

- Limited statistics history requests to a safe ten-year range.
- Restored minimal-mode terminal settings before reporting an unexpected panic.

### Changed

- Updated all direct dependencies, including Ratatui 0.30, Crossterm 0.29, dirs 6, and tui-big-text 0.8.
- Migrated the crate to Rust 2024 while keeping Rust 1.93 as the tested minimum version.
- Pinned development and release checks to Rust 1.98.0 and updated GitHub Actions.
- Replaced duplicated application values with named constants without changing the CLI or configuration format.
- Standardized GitHub Releases with installation instructions, curated highlights, and generated change lists.

## [0.1.1] - 2026-08-30

### Fixed

- Corrected skip, pause, resume, manual phase switching, and session count transitions.
- Prevented invalid timer values and corrupt statistics from causing data loss or excessive work.
- Restored terminal state after normal I/O failures.

### Changed

- Reduced unnecessary TUI redraws and safely reaped notification processes.
- Added isolated persistence tests and expanded the test suite to 51 cases.
- Added Linux, macOS, and Windows CI coverage.
- Documented supported platforms, configuration, statistics, and development commands.

## [0.1.0]

- Initial crates.io release.

[Unreleased]: https://github.com/Hiro-Chiba/tomatui/compare/v0.2.4...HEAD
[0.2.4]: https://github.com/Hiro-Chiba/tomatui/releases/tag/v0.2.4
[0.2.3]: https://github.com/Hiro-Chiba/tomatui/releases/tag/v0.2.3
[0.2.2]: https://github.com/Hiro-Chiba/tomatui/releases/tag/v0.2.2
[0.2.1]: https://github.com/Hiro-Chiba/tomatui/releases/tag/v0.2.1
[0.2.0]: https://github.com/Hiro-Chiba/tomatui/releases/tag/v0.2.0
[0.1.5]: https://github.com/Hiro-Chiba/tomatui/releases/tag/v0.1.5
[0.1.4]: https://github.com/Hiro-Chiba/tomatui/releases/tag/v0.1.4
[0.1.3]: https://github.com/Hiro-Chiba/tomatui/releases/tag/v0.1.3
[0.1.2]: https://github.com/Hiro-Chiba/tomatui/releases/tag/v0.1.2
[0.1.1]: https://github.com/Hiro-Chiba/tomatui/releases/tag/v0.1.1
