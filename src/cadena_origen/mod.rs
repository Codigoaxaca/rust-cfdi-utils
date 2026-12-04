//! Módulo `cadena_origen` (en construcción).

use thiserror::Error;

/// Error del módulo `cadena_origen`.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum CadenaOrigenError {
    /// Error genérico con mensaje.
    #[error("{0}")]
    Message(String),
}
