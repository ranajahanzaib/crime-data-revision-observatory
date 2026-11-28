//! Error types for the Crime Data Revision Observatory.

use thiserror::Error;

#[derive(Error, Debug)]
pub enum ObservatoryError {
    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error("Normalization error: {0}")]
    NormalizationError(String),

    #[error("Source error: {0}")]
    SourceError(String),

    #[error("Storage error: {0}")]
    StorageError(String),

    #[error("Metadata database error: {0}")]
    DatabaseError(String),

    #[error("Analytics query error: {0}")]
    AnalyticsError(String),

    #[error("Reconciliation error: {0}")]
    ReconciliationError(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Conflict: {0}")]
    Conflict(String),

    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("I/O error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, ObservatoryError>;
