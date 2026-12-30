# AGENTS.md

Project-local guidance for coding agents working inside `datapulse`. Overrides any parent workspace conventions where more specific.

## Project Overview

**DataPulse** is a clean-room, MIT-licensed, lightweight native database client built with **pure Rust + `egui`** (no JVM, no Electron/WebView).

- Repository: `https://github.com/amanzingmonk/datapulse` (`main` branch)
- Local path: `D:\document\workspace\AIProject\datapulse`
- Next-step plan & priorities: see [ROADMAP.md](ROADMAP.md)
- Design & crate boundaries: see [ARCHITECTURE.md](ARCHITECTURE.md)

## Crate Boundaries

Keep dependencies strictly layered:

```text
datapulse-app  ──►  datapulse-sql  ──►  datapulse-core
       └──────────────────────────────────────▲
```

- `datapulse-core`: driver traits, models, errors, database backends. **Must NOT depend on `egui` or `eframe`.**
- `datapulse-sql`: SQL syntax validation, splitting, completion, future `tree-sitter`/LSP engine. **Must NOT depend on `egui` or `eframe`.**
- `datapulse-app`: `eframe` / `egui` desktop UI (`[[bin]] name = "datapulse"`).

## Verified Dependency API Notes

- **Rust Edition 2024** (`resolver = "3"`), tested with `rustc 1.98.1`.
- **`eframe` / `egui` `0.38.1`:**
  - `eframe::App` uses `fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame)` (not legacy `update`).
  - Use unified `egui::Panel::top`, `Panel::bottom`, `Panel::left`, and `egui::CentralPanel` with `.show(ui, |ui| ...)` (`show_inside` is deprecated).
  - `TextEditOutput.cursor_range.primary.index` is `CharIndex`; convert via `let char_idx: usize = range.primary.index.into();`.
- **`rusqlite` `0.44.0`:**
  - Keep `features = ["bundled", "column_decltype"]` in workspace `Cargo.toml` so Windows builds need no external `sqlite3.lib` and `Statement::columns()` is available.
  - `stmt.columns()` returns an `impl Iterator` directly (do not call `.iter()`).
- **`sqlparser` `0.64.0`:** dialects live under `sqlparser::dialect::*`.

## UI & Licensing Conventions

- Keep MVP UI labels in English until optional CJK font loading is added (native `egui` default fonts lack CJK glyphs).
- Never copy or translate code from proprietary or GPL-incompatible database tools. Clean-room design only.

## Git Identity & Remote Rules

- Keep **repo-local** git identity configured to the personal account (do **not** alter global git config):
  - `user.name = amanzingmonk`
  - `user.email = 153571089+amanzingmonk@users.noreply.github.com`
- Remote `origin` points to `https://github.com/amanzingmonk/datapulse.git` (uses `gh` credential helper).

## Verification Commands

Run all three before committing code changes:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

On Windows PowerShell 5.1, chain commands with `;` and check `$LASTEXITCODE` (do not use `&&` / `||`).
