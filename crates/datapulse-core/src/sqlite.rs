use std::path::Path;
use std::time::Instant;

use rusqlite::Connection;
use rusqlite::types::ValueRef;
use tracing::debug;

use crate::driver::DatabaseDriver;
use crate::error::{DataPulseError, Result};
use crate::model::{
    CellValue, ColumnInfo, ColumnMeta, EngineKind, QueryResult, SchemaInfo, TableInfo, TableKind,
};

const DEMO_SEED_SQL: &str = r#"
CREATE TABLE users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    username TEXT NOT NULL UNIQUE,
    email TEXT NOT NULL,
    role TEXT NOT NULL DEFAULT 'developer',
    created_at TEXT NOT NULL
);

CREATE TABLE projects (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE,
    owner_id INTEGER NOT NULL,
    language TEXT NOT NULL,
    stars INTEGER NOT NULL DEFAULT 0,
    is_active INTEGER NOT NULL DEFAULT 1,
    FOREIGN KEY (owner_id) REFERENCES users(id)
);

CREATE TABLE deployments (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id INTEGER NOT NULL,
    version TEXT NOT NULL,
    environment TEXT NOT NULL,
    status TEXT NOT NULL,
    duration_ms INTEGER NOT NULL,
    deployed_at TEXT NOT NULL,
    FOREIGN KEY (project_id) REFERENCES projects(id)
);

INSERT INTO users (username, email, role, created_at) VALUES
    ('alice', 'alice@example.org', 'maintainer', '2026-01-12 09:15:00'),
    ('bob', 'bob@example.org', 'developer', '2026-02-03 14:40:00'),
    ('carol', 'carol@example.org', 'dba', '2026-03-19 11:05:00'),
    ('dave', 'dave@example.org', 'developer', '2026-05-28 16:22:00');

INSERT INTO projects (name, owner_id, language, stars, is_active) VALUES
    ('datapulse', 1, 'Rust', 1280, 1),
    ('sql-bench', 3, 'Rust', 430, 1),
    ('pg-inspector', 2, 'Go', 215, 1),
    ('legacy-importer', 4, 'Python', 42, 0);

INSERT INTO deployments (project_id, version, environment, status, duration_ms, deployed_at) VALUES
    (1, 'v0.1.0', 'staging', 'success', 4820, '2026-10-01 08:30:00'),
    (1, 'v0.1.0', 'production', 'success', 5120, '2026-10-02 10:00:00'),
    (2, 'v0.4.2', 'staging', 'success', 3190, '2026-10-05 15:10:00'),
    (3, 'v1.2.0', 'production', 'failed', 8940, '2026-10-08 21:45:00'),
    (3, 'v1.2.1', 'production', 'success', 4410, '2026-10-09 09:12:00');

CREATE VIEW project_summary AS
SELECT
    p.id,
    p.name AS project_name,
    u.username AS owner,
    p.language,
    p.stars,
    COUNT(d.id) AS deployment_count
FROM projects p
JOIN users u ON u.id = p.owner_id
LEFT JOIN deployments d ON d.project_id = p.id
GROUP BY p.id, p.name, u.username, p.language, p.stars;
"#;

/// Local SQLite database driver powered by bundled `rusqlite`.
pub struct SqliteDriver {
    conn: Connection,
    display_name: String,
}

impl SqliteDriver {
    /// Opens an in-memory SQLite database populated with sample tables and rows.
    pub fn open_in_memory_demo() -> Result<Self> {
        let conn =
            Connection::open_in_memory().map_err(|e| DataPulseError::Connection(e.to_string()))?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .map_err(|e| DataPulseError::Connection(e.to_string()))?;
        conn.execute_batch(DEMO_SEED_SQL)
            .map_err(|e| DataPulseError::Query(e.to_string()))?;

        debug!("Opened in-memory SQLite demo database");
        Ok(Self {
            conn,
            display_name: "SQLite Demo (:memory:)".to_string(),
        })
    }

    /// Opens a local SQLite database file.
    pub fn open_file(path: impl AsRef<Path>) -> Result<Self> {
        let path_ref = path.as_ref();
        let conn =
            Connection::open(path_ref).map_err(|e| DataPulseError::Connection(e.to_string()))?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")
            .map_err(|e| DataPulseError::Connection(e.to_string()))?;

        let file_label = path_ref
            .file_name()
            .and_then(|n| n.to_str())
            .map_or_else(|| path_ref.display().to_string(), str::to_string);

        debug!("Opened SQLite database file: {}", path_ref.display());
        Ok(Self {
            conn,
            display_name: file_label,
        })
    }
}

fn quote_sqlite_identifier(ident: &str) -> String {
    let escaped = ident.replace('"', "\"\"");
    format!("\"{escaped}\"")
}

fn map_value_ref(value: ValueRef<'_>) -> CellValue {
    match value {
        ValueRef::Null => CellValue::Null,
        ValueRef::Integer(v) => CellValue::Integer(v),
        ValueRef::Real(v) => CellValue::Real(v),
        ValueRef::Text(bytes) => CellValue::Text(String::from_utf8_lossy(bytes).into_owned()),
        ValueRef::Blob(bytes) => CellValue::Blob(bytes.to_vec()),
    }
}

impl DatabaseDriver for SqliteDriver {
    fn engine(&self) -> EngineKind {
        EngineKind::Sqlite
    }

    fn display_name(&self) -> &str {
        &self.display_name
    }

    fn introspect_schema(&self) -> Result<SchemaInfo> {
        let mut tables_stmt = self
            .conn
            .prepare(
                "SELECT name, type FROM sqlite_master \
                 WHERE type IN ('table', 'view') AND name NOT LIKE 'sqlite_%' \
                 ORDER BY type ASC, name ASC",
            )
            .map_err(|e| DataPulseError::Query(e.to_string()))?;

        let table_rows = tables_stmt
            .query_map([], |row| {
                let name: String = row.get(0)?;
                let kind_str: String = row.get(1)?;
                Ok((name, kind_str))
            })
            .map_err(|e| DataPulseError::Query(e.to_string()))?;

        let mut tables = Vec::new();
        for entry in table_rows {
            let (name, kind_str) = entry.map_err(|e| DataPulseError::Query(e.to_string()))?;
            let kind = if kind_str == "view" {
                TableKind::View
            } else {
                TableKind::Table
            };

            let pragma_sql = format!("PRAGMA table_info({})", quote_sqlite_identifier(&name));
            let mut cols_stmt = self
                .conn
                .prepare(&pragma_sql)
                .map_err(|e| DataPulseError::Query(e.to_string()))?;

            let col_rows = cols_stmt
                .query_map([], |row| {
                    let col_name: String = row.get(1)?;
                    let data_type: String = row.get(2)?;
                    let not_null: i64 = row.get(3)?;
                    let pk: i64 = row.get(5)?;
                    Ok(ColumnInfo {
                        name: col_name,
                        data_type: if data_type.is_empty() {
                            "ANY".to_string()
                        } else {
                            data_type
                        },
                        nullable: not_null == 0,
                        is_primary_key: pk > 0,
                    })
                })
                .map_err(|e| DataPulseError::Query(e.to_string()))?;

            let mut columns = Vec::new();
            for col in col_rows {
                columns.push(col.map_err(|e| DataPulseError::Query(e.to_string()))?);
            }

            tables.push(TableInfo {
                name,
                kind,
                columns,
            });
        }

        Ok(SchemaInfo { tables })
    }

    fn execute(&self, sql: &str) -> Result<QueryResult> {
        let trimmed = sql.trim();
        if trimmed.is_empty() {
            return Err(DataPulseError::Query("SQL statement is empty".to_string()));
        }

        let start = Instant::now();
        let mut stmt = self
            .conn
            .prepare(trimmed)
            .map_err(|e| DataPulseError::Query(e.to_string()))?;

        let column_count = stmt.column_count();
        if column_count > 0 {
            let columns: Vec<ColumnMeta> = stmt
                .columns()
                .map(|c| ColumnMeta {
                    name: c.name().to_string(),
                    type_name: c.decl_type().unwrap_or("ANY").to_string(),
                })
                .collect();

            let mut rows = Vec::new();
            let mut raw_rows = stmt
                .query([])
                .map_err(|e| DataPulseError::Query(e.to_string()))?;

            while let Some(row) = raw_rows
                .next()
                .map_err(|e| DataPulseError::Query(e.to_string()))?
            {
                let mut cells = Vec::with_capacity(column_count);
                for idx in 0..column_count {
                    let value = row
                        .get_ref(idx)
                        .map_err(|e| DataPulseError::Query(e.to_string()))?;
                    cells.push(map_value_ref(value));
                }
                rows.push(cells);
            }

            let elapsed_ms = start.elapsed().as_millis();
            Ok(QueryResult {
                columns,
                rows,
                affected_rows: 0,
                elapsed_ms,
                is_query: true,
            })
        } else {
            drop(stmt);
            let affected = self
                .conn
                .execute(trimmed, [])
                .map_err(|e| DataPulseError::Query(e.to_string()))?;
            let elapsed_ms = start.elapsed().as_millis();
            Ok(QueryResult {
                columns: Vec::new(),
                rows: Vec::new(),
                affected_rows: affected as u64,
                elapsed_ms,
                is_query: false,
            })
        }
    }
}
