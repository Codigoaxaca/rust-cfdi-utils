//! Nodos XML genéricos (en construcción).

use thiserror::Error;

/// Error al leer o escribir XML.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum XmlError {
    /// Error genérico con mensaje.
    #[error("{0}")]
    Message(String),
}
