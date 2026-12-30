use crate::error::Result;
use crate::model::{EngineKind, QueryResult, SchemaInfo};

/// Abstraction implemented by each database engine backend.
pub trait DatabaseDriver: Send {
    fn engine(&self) -> EngineKind;
    fn display_name(&self) -> &str;
    fn introspect_schema(&self) -> Result<SchemaInfo>;
    fn execute(&self, sql: &str) -> Result<QueryResult>;
}
