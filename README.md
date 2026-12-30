# DataPulse

[![CI](https://github.com/amanzingmonk/datapulse/actions/workflows/ci.yml/badge.svg)](https://github.com/amanzingmonk/datapulse/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

English | [简体中文](README_zh.md)

A lightweight, native **Rust + egui** open-source database client built for instant startup, low memory usage, and clean modular architecture—without JVM or WebView overhead.

> **Status:** Early MVP scaffold (`v0.1.0`). SQLite (built-in in-memory demo + local `.db` / `.sqlite` files), schema introspection, live SQL syntax checks, schema-aware completion chips, and virtualized query result tables are implemented.

## Highlights

- **Native & Lightweight:** Pure Rust desktop binary powered by [`eframe`](https://github.com/emilk/egui) / `egui`—no JVM, no Electron, no embedded browser.
- **Runs Out of the Box:** Launches with a pre-seeded in-memory SQLite demo database (`users`, `projects`, `deployments`, and a `project_summary` view).
- **Modular Workspace:** Cleanly separates database drivers (`datapulse-core`), SQL analysis/completion (`datapulse-sql`), and GUI presentation (`datapulse-app`).
- **Live SQL Feedback:** Real-time syntax validation via [`sqlparser`](https://github.com/apache/datafusion-sqlparser-rs) and clickable schema-aware autocomplete suggestions (tables, `table.column`, and SQL keywords).
- **MIT Licensed:** Clean-room, fully open-source design with zero proprietary code.

## Quick Start

### Prerequisites

- Rust (Edition 2024; tested with `rustc 1.98.1`)
- On Linux, native windowing & file dialog dev headers are required (see `.github/workflows/ci.yml`).

### Run the Desktop App

```bash
cargo run
```

### Run Checks & Tests

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Workspace Structure

```text
datapulse/
├── Cargo.toml                  # Cargo workspace manifest
├── crates/
│   ├── datapulse-core/         # Driver trait, models, errors, SQLite backend
│   ├── datapulse-sql/          # SQL syntax diagnostics, splitter, completion
│   └── datapulse-app/          # Native egui desktop frontend
├── .github/
│   ├── workflows/ci.yml        # Multi-OS CI (Ubuntu + Windows)
│   └── ISSUE_TEMPLATE/         # Bug report & feature request templates
├── ARCHITECTURE.md             # Design decisions & crate boundaries
└── CONTRIBUTING.md             # Contributor guide
```

## Roadmap

- [ ] Asynchronous runtime & native drivers for **PostgreSQL** and **MySQL / MariaDB**
- [ ] Fault-tolerant SQL parsing (`tree-sitter`) and a standalone **SQL LSP** for IDE-grade completion
- [ ] Multi-tab SQL workspace with query history and saved connections
- [ ] Inline row editing, filtering, and CSV/JSON export
- [ ] SSH tunneling and TLS configuration
- [ ] Optional CJK font loading for localized UI and data display

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request.

## License

Licensed under the [MIT License](LICENSE).
