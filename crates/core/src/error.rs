//! Erreurs typées du core (thiserror), partagées par tous les modules.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),

    #[error("json: {0}")]
    Json(#[from] serde_json::Error),

    #[error("http: {0}")]
    Http(#[from] reqwest::Error),

    #[error("parse: {0}")]
    Parse(String),

    #[error("pipewire: {0}")]
    PipeWire(String),

    #[error("not found: {0}")]
    NotFound(String),

    #[error("offline: {0}")]
    Offline(String),
}

pub type Result<T> = std::result::Result<T, CoreError>;
