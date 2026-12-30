use thiserror::Error;

/// Unified error type for database connections, queries, and driver operations.
#[derive(Debug, Error)]
pub enum DataPulseError {
    #[error("Connection error: {0}")]
    Connection(String),

    #[error("Query error: {0}")]
    Query(String),

    #[error("Driver error: {0}")]
    Driver(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, DataPulseError>;
