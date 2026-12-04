//! Módulo `certificado` (en construcción).

use thiserror::Error;

/// Error del módulo `certificado`.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum CertificadoError {
    /// Error genérico con mensaje.
    #[error("{0}")]
    Message(String),
}
