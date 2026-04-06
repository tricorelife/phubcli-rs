# Contributing to phub-cli

Thanks for your interest in contributing!

## Development Setup

```bash
git clone https://github.com/curtosis-org/phub-cli.git
cd phub-cli
cargo build
```

Dependencies for testing: `mpv`, `fzf`, `yt-dlp`

## Running Tests

```bash
# Unit tests (no network required)
cargo test

# Integration tests (requires network)
cargo test -- --ignored --nocapture
```

## Code Style

```bash
cargo fmt
cargo clippy -- -D warnings
```

Both are enforced in CI. Run them before submitting a PR.

## Project Structure

```
crates/phubcli/   # lib crate — core logic, HTTP, scraping
crates/phub-cli/  # bin crate — TUI, fzf, main loop
```

Keep the lib crate free of TUI dependencies. Any feature that other Rust
projects might want to embed should go in `phubcli`, not `phub-cli`.

## Submitting a PR

1. Fork the repo
2. Create a branch: `git checkout -b feat/your-feature`
3. Make your changes, add tests where relevant
4. Run `cargo fmt && cargo clippy && cargo test`
5. Open a PR against `main`

## Reporting Bugs

Use the [Bug Report](.github/ISSUE_TEMPLATE/bug_report.md) template.
Include your OS, tool versions, and terminal output.
