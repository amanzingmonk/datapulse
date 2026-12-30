# DataPulse Roadmap & Next Steps

This document captures the current MVP baseline (`v0.1.0`), design recommendations, and prioritized phases for evolving DataPulse into a lightweight, daily-driver open-source alternative to DataGrip.

## Current Baseline (`v0.1.0`)

- **Workspace:** 3-crate Cargo workspace (`Edition 2024`, tested on `rustc 1.98.1`):
  - `datapulse-core`: `DatabaseDriver` trait, unified models/errors, and `SqliteDriver` (bundled `rusqlite`, pre-seeded in-memory demo DB with `users`, `projects`, `deployments`, `project_summary` view, plus local `.db` / `.sqlite` file loading).
  - `datapulse-sql`: `sqlparser`-based syntax validation, quote/comment-aware statement splitting, and basic schema-aware completion (tables, `table.column`, keywords).
  - `datapulse-app`: native `eframe` / `egui 0.38.1` desktop UI with top toolbar, schema explorer sidebar, monospace SQL editor (`Ctrl+Enter`), clickable completion chips, `egui_extras::TableBuilder` virtualized grid, and dark/light theme toggle.
- **Tooling & CI:** MIT license, dual-OS GitHub Actions workflow (`ubuntu-latest` + `windows-latest`) running `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo test`.
- **Verification Status:** Format, Clippy (zero warnings), 7 unit tests (`datapulse-core`: 4, `datapulse-sql`: 3), and debug build all pass.

---

## Prioritized Development Phases

### Phase 1 — Async Query Execution & Cancellable Runner (Highest Priority)

**Goal:** Ensure long-running queries and schema introspection never block the `egui` UI thread.

- **Target crates:** `datapulse-core`, `datapulse-app`
- **Key tasks:**
  1. Introduce a `tokio` background runtime (or worker thread + `tokio::sync::mpsc` / `std::sync::mpsc` channels) owned by `DataPulseApp`.
  2. Dispatch `execute` and `introspect_schema` requests asynchronously; poll results each frame and call `ctx.request_repaint()` when a job completes or updates.
  3. Add cancellation support (cancel token / `sqlite3_interrupt` for SQLite; backend cancel handle for future network drivers).
  4. Show running indicator, elapsed timer, and a **Cancel** button in the toolbar/status bar.
- **Done criteria:**
  - Running a slow query (e.g., recursive CTE in SQLite) keeps window resizing, theme toggling, and sidebar scrolling completely responsive.
  - Clicking **Cancel** stops the active query and resets UI state cleanly.

### Phase 2 — Native PostgreSQL & MySQL Drivers + Connection Manager

**Goal:** Expand beyond local SQLite to the relational databases covering 80%+ of everyday workloads.

- **Target crates:** `datapulse-core`, `datapulse-app`
- **Key tasks:**
  1. Adapt `DatabaseDriver` to an async-friendly interface (or uniform worker-backed `DriverSession`).
  2. Implement native Rust drivers behind optional Cargo features (e.g., `postgres` via `tokio-postgres` + TLS, `mysql` via `mysql_async` or `sqlx`).
  3. Add a **Connections** modal and sidebar switcher for creating, editing, testing, and deleting connections.
  4. Persist connection profiles in the OS config directory (TOML/JSON) and store passwords/tokens in the OS keyring (`keyring` crate)—never in plaintext inside the repo.
- **Done criteria:**
  - Can connect to local/remote SQLite, PostgreSQL, and MySQL instances, introspect schemas/tables/columns, and run queries without blocking the UI.

### Phase 3 — IDE-Grade SQL Intelligence (`tree-sitter` + SQL LSP)

**Goal:** Close the core authoring gap with DataGrip by handling incomplete, mid-typing SQL gracefully.

- **Target crates:** `datapulse-sql`, `datapulse-app`
- **Key tasks:**
  1. Add fault-tolerant incremental parsing (`tree-sitter` SQL grammar(s)) alongside `sqlparser` so queries like `SELECT u. FROM users u` still parse cleanly enough to resolve alias `u` → `users`.
  2. Resolve table aliases, `JOIN` targets, CTE column projections, and subquery scopes inside `suggest_completions`.
  3. Add **Run statement at cursor** (using quote/comment-aware statement ranges) and basic SQL formatting.
  4. Keep the analyzer/completion API decoupled so it can later be exposed as a standalone **SQL LSP** binary serving both DataPulse and external editors.
- **Done criteria:**
  - Typing `SELECT u.` after `FROM users u` accurately suggests `users` columns.
  - Cursor-scoped execution runs only the active statement in multi-statement scripts.

### Phase 4 — Daily-Driver UX, Safety & Productivity

**Goal:** Polish workflows for sustained daily engineering use.

- **Target crates:** `datapulse-app`, `datapulse-core`
- **Key tasks:**
  1. Multi-tab SQL workspace with tab renaming and persisted query history.
  2. Inline row editing with staged diff preview (`INSERT` / `UPDATE` / `DELETE` SQL generated and reviewed before committing).
  3. Client-side/server-side column filtering, sorting, pagination for huge result sets, and CSV / JSON / SQL export.
  4. SSH tunneling (e.g., `russh`) and SSL/TLS client configuration.
  5. Optional CJK font loading (system font fallback or opt-in bundled font) and UI localization.
  6. Add GUI smoke/integration tests (and verify interactive launch manually on Windows/Linux/macOS).

---

## Quick Handoff Checklist for Next Session

When opening `D:\document\workspace\AIProject\datapulse` in a fresh workspace/session:

1. Read `AGENTS.md` (crate rules, verified `egui 0.38.1` / `rusqlite 0.44.0` API quirks, git identity).
2. Read `ARCHITECTURE.md` for current module boundaries.
3. Run the baseline check:
   ```bash
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```
4. Launch the desktop app once to inspect the current `v0.1.0` UI interactively:
   ```bash
   cargo run
   ```
5. Start with **Phase 1 (Async Query Execution & Cancellable Runner)** before adding network drivers in Phase 2.
