# Contributing to DataPulse

Thank you for your interest in contributing to DataPulse!

## Development Setup

1. Install the latest stable Rust toolchain (Edition 2024; currently tested with `1.98.1`).
2. Clone the repository:
   ```bash
   git clone https://github.com/amanzingmonk/datapulse.git
   cd datapulse
   ```
3. Run the application:
   ```bash
   cargo run
   ```

## Before Opening a Pull Request

Please make sure all checks pass locally:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Guidelines

- Keep crate boundaries clean (`datapulse-core` and `datapulse-sql` must not depend on `egui` or `eframe`).
- Prefer small, focused commits with clear messages (Conventional Commits style is appreciated, e.g. `feat:`, `fix:`, `docs:`, `chore:`).
- Add unit tests for new driver, parser, or completion behavior.
- Do not copy code from proprietary or GPL-incompatible database tools.
