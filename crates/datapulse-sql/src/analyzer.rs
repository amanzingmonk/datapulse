use sqlparser::dialect::{Dialect, GenericDialect, MySqlDialect, PostgreSqlDialect, SQLiteDialect};
use sqlparser::parser::Parser;

/// SQL dialect selector for parsing and diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SqlDialectKind {
    Generic,
    #[default]
    Sqlite,
    PostgreSql,
    MySql,
}

/// Syntax diagnostic reported when SQL parsing fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SqlDiagnostic {
    pub message: String,
}

fn dialect_impl(kind: SqlDialectKind) -> Box<dyn Dialect> {
    match kind {
        SqlDialectKind::Generic => Box::new(GenericDialect {}),
        SqlDialectKind::Sqlite => Box::new(SQLiteDialect {}),
        SqlDialectKind::PostgreSql => Box::new(PostgreSqlDialect {}),
        SqlDialectKind::MySql => Box::new(MySqlDialect {}),
    }
}

/// Validates SQL syntax and returns the number of parsed statements on success.
pub fn validate_sql(sql: &str, dialect: SqlDialectKind) -> Result<usize, SqlDiagnostic> {
    let trimmed = sql.trim();
    if trimmed.is_empty() {
        return Ok(0);
    }

    let dialect = dialect_impl(dialect);
    Parser::parse_sql(dialect.as_ref(), trimmed)
        .map(|stmts| stmts.len())
        .map_err(|err| SqlDiagnostic {
            message: err.to_string(),
        })
}

/// Splits semicolon-delimited SQL statements while respecting quotes and `--` comments.
pub fn split_statements(sql: &str) -> Vec<String> {
    let mut statements = Vec::new();
    let mut current = String::new();
    let mut chars = sql.chars().peekable();
    let mut in_single_quote = false;
    let mut in_double_quote = false;
    let mut in_line_comment = false;

    while let Some(ch) = chars.next() {
        if in_line_comment {
            current.push(ch);
            if ch == '\n' {
                in_line_comment = false;
            }
            continue;
        }

        if in_single_quote {
            current.push(ch);
            if ch == '\'' {
                if chars.peek() == Some(&'\'') {
                    if let Some(escaped) = chars.next() {
                        current.push(escaped);
                    }
                } else {
                    in_single_quote = false;
                }
            }
            continue;
        }

        if in_double_quote {
            current.push(ch);
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    if let Some(escaped) = chars.next() {
                        current.push(escaped);
                    }
                } else {
                    in_double_quote = false;
                }
            }
            continue;
        }

        match ch {
            '-' if chars.peek() == Some(&'-') => {
                current.push(ch);
                if let Some(second) = chars.next() {
                    current.push(second);
                }
                in_line_comment = true;
            }
            '\'' => {
                in_single_quote = true;
                current.push(ch);
            }
            '"' => {
                in_double_quote = true;
                current.push(ch);
            }
            ';' => {
                let stmt = current.trim();
                if !stmt.is_empty() {
                    statements.push(stmt.to_string());
                }
                current.clear();
            }
            _ => current.push(ch),
        }
    }

    let trailing = current.trim();
    if !trailing.is_empty() {
        statements.push(trailing.to_string());
    }

    statements
}
