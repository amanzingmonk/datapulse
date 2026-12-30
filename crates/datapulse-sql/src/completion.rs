use std::collections::HashSet;

use datapulse_core::SchemaInfo;

/// Category of an autocomplete candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CompletionKind {
    Table,
    Column,
    Keyword,
}

/// A single schema-aware or keyword completion suggestion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletionItem {
    pub label: String,
    pub detail: String,
    pub kind: CompletionKind,
}

const SQL_KEYWORDS: &[&str] = &[
    "SELECT",
    "FROM",
    "WHERE",
    "JOIN",
    "LEFT JOIN",
    "INNER JOIN",
    "ON",
    "GROUP BY",
    "ORDER BY",
    "HAVING",
    "LIMIT",
    "OFFSET",
    "INSERT INTO",
    "VALUES",
    "UPDATE",
    "SET",
    "DELETE FROM",
    "CREATE TABLE",
    "DROP TABLE",
    "ALTER TABLE",
    "WITH",
    "AS",
    "AND",
    "OR",
    "NOT",
    "NULL",
    "IS NULL",
    "IS NOT NULL",
    "DISTINCT",
    "COUNT",
    "SUM",
    "AVG",
    "MIN",
    "MAX",
    "EXPLAIN",
];

fn extract_token_before_cursor(sql: &str, cursor_byte: usize) -> &str {
    let clamped = cursor_byte.min(sql.len());
    let mut safe_end = clamped;
    while safe_end > 0 && !sql.is_char_boundary(safe_end) {
        safe_end -= 1;
    }

    let prefix = &sql[..safe_end];
    let start = prefix
        .rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.'))
        .map_or(0, |idx| idx + 1);
    &prefix[start..]
}

/// Returns deduplicated, relevance-sorted completions for the cursor position.
pub fn suggest_completions(
    sql: &str,
    cursor_byte: usize,
    schema: &SchemaInfo,
) -> Vec<CompletionItem> {
    let token = extract_token_before_cursor(sql, cursor_byte);
    let mut items = Vec::new();
    let mut seen = HashSet::new();

    if let Some((table_prefix, col_prefix)) = token.rsplit_once('.') {
        let col_lower = col_prefix.to_ascii_lowercase();
        if let Some(table) = schema
            .tables
            .iter()
            .find(|t| t.name.eq_ignore_ascii_case(table_prefix))
        {
            for col in &table.columns {
                if col.name.to_ascii_lowercase().starts_with(&col_lower)
                    && seen.insert(col.name.to_ascii_lowercase())
                {
                    items.push(CompletionItem {
                        label: col.name.clone(),
                        detail: format!("{}.{} ({})", table.name, col.name, col.data_type),
                        kind: CompletionKind::Column,
                    });
                }
            }
        }
        items.sort_by(|a, b| a.label.cmp(&b.label));
        return items;
    }

    let needle = token.to_ascii_lowercase();

    for table in &schema.tables {
        if table.name.to_ascii_lowercase().starts_with(&needle)
            && seen.insert(format!("t:{}", table.name.to_ascii_lowercase()))
        {
            items.push(CompletionItem {
                label: table.name.clone(),
                detail: format!("{}", table.kind),
                kind: CompletionKind::Table,
            });
        }
    }

    for table in &schema.tables {
        for col in &table.columns {
            if col.name.to_ascii_lowercase().starts_with(&needle)
                && seen.insert(format!("c:{}", col.name.to_ascii_lowercase()))
            {
                items.push(CompletionItem {
                    label: col.name.clone(),
                    detail: format!("{} ({})", table.name, col.data_type),
                    kind: CompletionKind::Column,
                });
            }
        }
    }

    for keyword in SQL_KEYWORDS {
        if keyword.to_ascii_lowercase().starts_with(&needle)
            && seen.insert(format!("k:{}", keyword.to_ascii_lowercase()))
        {
            items.push(CompletionItem {
                label: (*keyword).to_string(),
                detail: "keyword".to_string(),
                kind: CompletionKind::Keyword,
            });
        }
    }

    items.sort_by(|a, b| a.kind.cmp(&b.kind).then_with(|| a.label.cmp(&b.label)));
    items
}
