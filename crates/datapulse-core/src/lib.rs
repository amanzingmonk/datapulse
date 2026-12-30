pub mod driver;
pub mod error;
pub mod model;
pub mod sqlite;

pub use driver::DatabaseDriver;
pub use error::{DataPulseError, Result};
pub use model::{
    CellValue, ColumnInfo, ColumnMeta, ConnectionConfig, EngineKind, QueryResult, SchemaInfo,
    TableInfo, TableKind,
};
pub use sqlite::SqliteDriver;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_schema_introspection_returns_seeded_objects() {
        let driver = SqliteDriver::open_in_memory_demo().expect("demo db should open");
        let schema = driver
            .introspect_schema()
            .expect("introspection should succeed");

        let names: Vec<&str> = schema.tables.iter().map(|t| t.name.as_str()).collect();
        assert!(names.contains(&"users"));
        assert!(names.contains(&"projects"));
        assert!(names.contains(&"deployments"));
        assert!(names.contains(&"project_summary"));

        let users = schema
            .tables
            .iter()
            .find(|t| t.name == "users")
            .expect("users table should exist");
        assert!(
            users
                .columns
                .iter()
                .any(|c| c.name == "id" && c.is_primary_key)
        );
        assert!(
            users
                .columns
                .iter()
                .any(|c| c.name == "username" && !c.nullable)
        );
    }

    #[test]
    fn select_maps_typed_cell_values() {
        let driver = SqliteDriver::open_in_memory_demo().expect("demo db should open");
        let result = driver
            .execute("SELECT id, name, stars, NULL AS note FROM projects ORDER BY id LIMIT 2;")
            .expect("select should succeed");

        assert!(result.is_query);
        assert_eq!(result.columns.len(), 4);
        assert_eq!(result.rows.len(), 2);
        assert_eq!(result.rows[0][0], CellValue::Integer(1));
        assert_eq!(result.rows[0][1], CellValue::Text("datapulse".to_string()));
        assert_eq!(result.rows[0][3], CellValue::Null);
        assert_eq!(result.rows[0][3].to_string(), "NULL");
    }

    #[test]
    fn insert_and_update_report_affected_rows() {
        let driver = SqliteDriver::open_in_memory_demo().expect("demo db should open");
        let insert_res = driver
            .execute(
                "INSERT INTO users (username, email, role, created_at) \
                 VALUES ('eve', 'eve@example.org', 'developer', '2026-11-01 10:00:00');",
            )
            .expect("insert should succeed");
        assert!(!insert_res.is_query);
        assert_eq!(insert_res.affected_rows, 1);

        let update_res = driver
            .execute("UPDATE users SET role = 'admin' WHERE username = 'eve';")
            .expect("update should succeed");
        assert!(!update_res.is_query);
        assert_eq!(update_res.affected_rows, 1);

        let verify = driver
            .execute("SELECT role FROM users WHERE username = 'eve';")
            .expect("verify select should succeed");
        assert_eq!(verify.rows[0][0], CellValue::Text("admin".to_string()));
    }

    #[test]
    fn invalid_sql_returns_query_error() {
        let driver = SqliteDriver::open_in_memory_demo().expect("demo db should open");
        let err = driver
            .execute("SELECT * FROM nonexistent_table;")
            .expect_err("query should fail");
        assert!(matches!(err, DataPulseError::Query(_)));
    }
}
