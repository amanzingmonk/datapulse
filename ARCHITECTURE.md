# Architecture

DataPulse is designed from scratch as a clean-room, lightweight alternative to heavy JVM- or Electron-based database IDEs.

## Why Pure Rust + `egui`?

- **Minimal runtime footprint:** No JVM heap, no JDBC bridge, and no embedded Chromium process.
- **Direct native drivers:** Each database engine communicates directly via native Rust libraries (starting with bundled `rusqlite` in MVP, with async drivers planned for PostgreSQL and MySQL).
- **Fast iteration & portability:** A single Cargo workspace compiles cleanly on Windows, macOS, and Linux.
- **Immediate-mode UI simplicity:** `egui` + `egui_extras::TableBuilder` renders large tabular results efficiently without DOM reconciliation overhead.

> Note: MVP UI labels intentionally stay in English so the binary runs cleanly without shipping large CJK font assets. Optional system/bundled font loading is planned on the roadmap.

## Workspace Crate Boundaries

```text
datapulse-app  ──►  datapulse-sql  ──►  datapulse-core
       └──────────────────────────────────────▲
```

### `datapulse-core`
Owns engine-agnostic abstractions and database backends:
- `DatabaseDriver` trait (`engine`, `display_name`, `introspect_schema`, `execute`)
- Unified data models (`CellValue`, `ColumnMeta`, `QueryResult`, `SchemaInfo`, `TableInfo`, `ColumnInfo`)
- `DataPulseError` unified error type
- `SqliteDriver` (bundled `rusqlite`, in-memory demo seeding + local file access)

### `datapulse-sql`
Owns SQL language intelligence independent of any UI framework:
- `validate_sql` syntax checker powered by `sqlparser` across selectable dialects
- `split_statements` splitter respecting quotes and line comments (`--`)
- `suggest_completions` schema-aware completion engine (table names, `table.column`, keywords)

### `datapulse-app`
Owns the native desktop UI (`eframe` / `egui` 0.38):
- Top toolbar: connection status, SQLite file dialog (`rfd`), demo reset, schema refresh, theme toggle
- Left sidebar: introspected tables/views and column metadata (`PK` marker + declared type)
- Central editor: monospace SQL editor, `Ctrl+Enter` shortcut, live syntax warnings, clickable completion chips
- Results grid: virtualized, striped, resizable table view via `egui_extras::TableBuilder`
- Bottom status bar: engine badge, syntax check summary, row counts, and execution latency

## Future Direction: SQL LSP & Async Execution

1. **Async background runner:** Move query execution off the UI thread using `tokio` + channels so long-running queries never block frame rendering and support cancellation.
2. **Fault-tolerant completion:** Complement `sqlparser` with `tree-sitter` incremental parsing so incomplete queries (`SELECT u. FROM users u`) resolve aliases accurately.
3. **Standalone SQL LSP:** Expose completion, diagnostics, and formatting behind a Language Server Protocol interface so the core engine can serve both the desktop UI and external editors.
