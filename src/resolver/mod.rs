//! Módulo `resolver` (en construcción).

use thiserror::Error;

/// Error del módulo `resolver`.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ResolverError {
    /// Error genérico con mensaje.
    #[error("{0}")]
    Message(String),
}
