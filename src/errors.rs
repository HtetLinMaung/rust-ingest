use thiserror::Error;

#[derive(Debug, Error)]
pub enum IngestError {
    #[error("invalid payload: {0}")]
    InvalidPayload(#[from] serde_json::Error),

    #[error("queue error: {0}")]
    Queue(String),

    #[error("database error: {0}")]
    Database(String),
}
