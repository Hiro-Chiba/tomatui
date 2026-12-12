# Tomatui

## Overview

Tomatui is a small terminal Pomodoro timer written in Rust. It provides a full TUI, a minimal one-line mode, and local statistics.

## Docs

- [Architecture](docs/architecture.md)
- [Releasing](docs/releasing.md)
- [Testing](docs/testing.md)
- [User guide](docs/usage.md) and its [Japanese version](docs/usage_ja.md)

## Rules

- Keep the application small and avoid speculative features or abstractions.
- Preserve the CLI and JSON file formats whenever possible.
- Add dependencies only when the standard library and current crates are insufficient.
- Run formatting, linting, and tests before completing a change.
- Keep both READMEs brief and led by demos and command examples. Put detailed explanations in the user guides under `docs/`.
