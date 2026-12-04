//! Módulo `consulta_sat` (en construcción).

use thiserror::Error;

/// Error del módulo `consulta_sat`.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ConsultaSatError {
    /// Error genérico con mensaje.
    #[error("{0}")]
    Message(String),
}
