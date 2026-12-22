use thiserror::Error;

#[derive(Debug, Clone, Error)]
pub enum RepositoryError {
    #[error("сan't get item/s")]
    NotFound,

    #[error("сan't create item/s")]
    Duplicate,

    #[error("сan't connect to database")]
    Connection,

    #[error("сan't seriazlie obj")]
    Serialization,

    #[error("{0}")]
    Other(String),
}
