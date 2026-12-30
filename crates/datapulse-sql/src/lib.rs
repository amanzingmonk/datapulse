pub mod analyzer;
pub mod completion;

pub use analyzer::{SqlDiagnostic, SqlDialectKind, split_statements, validate_sql};
pub use completion::{CompletionItem, CompletionKind, suggest_completions};

#[cfg(test)]
mod tests {
    use datapulse_core::{ColumnInfo, SchemaInfo, TableInfo, TableKind};

    use super::*;

    fn sample_schema() -> SchemaInfo {
        SchemaInfo {
            tables: vec![
                TableInfo {
                    name: "users".to_string(),
                    kind: TableKind::Table,
                    columns: vec![
                        ColumnInfo {
                            name: "id".to_string(),
                            data_type: "INTEGER".to_string(),
                            nullable: false,
                            is_primary_key: true,
                        },
                        ColumnInfo {
                            name: "username".to_string(),
                            data_type: "TEXT".to_string(),
                            nullable: false,
                            is_primary_key: false,
                        },
                    ],
                },
                TableInfo {
                    name: "projects".to_string(),
                    kind: TableKind::Table,
                    columns: vec![
                        ColumnInfo {
                            name: "id".to_string(),
                            data_type: "INTEGER".to_string(),
                            nullable: false,
                            is_primary_key: true,
                        },
                        ColumnInfo {
                            name: "owner_id".to_string(),
                            data_type: "INTEGER".to_string(),
                            nullable: false,
                            is_primary_key: false,
                        },
                    ],
                },
            ],
        }
    }

    #[test]
    fn validates_correct_and_invalid_sql() {
        let count = validate_sql("SELECT * FROM users; SELECT 1;", SqlDialectKind::Sqlite)
            .expect("valid sql should parse");
        assert_eq!(count, 2);

        let err = validate_sql("SELECT * FROM WHERE", SqlDialectKind::Sqlite)
            .expect_err("invalid sql should fail");
        assert!(!err.message.is_empty());
    }

    #[test]
    fn splits_statements_respecting_quotes_and_comments() {
        let sql = "SELECT 'a;b' FROM users; -- ignore; this\nSELECT \"c;d\" FROM projects;";
        let parts = split_statements(sql);
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0], "SELECT 'a;b' FROM users");
        assert!(parts[1].contains("SELECT \"c;d\" FROM projects"));
    }

    #[test]
    fn suggests_tables_keywords_and_dot_columns() {
        let schema = sample_schema();

        let table_hits = suggest_completions("SELECT * FROM us", 16, &schema);
        assert!(
            table_hits
                .iter()
                .any(|c| c.label == "users" && c.kind == CompletionKind::Table)
        );

        let col_hits = suggest_completions("SELECT users.us", 15, &schema);
        assert_eq!(col_hits.len(), 1);
        assert_eq!(col_hits[0].label, "username");
        assert_eq!(col_hits[0].kind, CompletionKind::Column);

        let kw_hits = suggest_completions("SEL", 3, &schema);
        assert!(
            kw_hits
                .iter()
                .any(|c| c.label == "SELECT" && c.kind == CompletionKind::Keyword)
        );
    }
}
