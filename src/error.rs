//! Error general de la librería.
//!
//! Cada módulo define su propio tipo de error y este tipo los agrupa para que
//! sea sencillo usar `?` en código de aplicación.

use thiserror::Error;

/// Resultado con el error general de la librería.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Error general de la librería.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    /// Error al leer o escribir XML.
    #[error(transparent)]
    Xml(#[from] crate::nodes::XmlError),

    /// Error relacionado con certificados o llaves privadas.
    #[error(transparent)]
    Certificado(#[from] crate::certificado::CertificadoError),

    /// Error al construir la cadena de origen.
    #[error(transparent)]
    CadenaOrigen(#[from] crate::cadena_origen::CadenaOrigenError),

    /// Error al obtener recursos del SAT (XSD, XSLT, certificados).
    #[error(transparent)]
    Resolver(#[from] crate::resolver::ResolverError),

    /// Error al preparar la validación contra esquemas XSD.
    #[cfg(feature = "xsd")]
    #[error(transparent)]
    Xsd(#[from] crate::xsd::XsdError),

    /// Error al crear o sellar un comprobante.
    #[error(transparent)]
    Creator(#[from] crate::creator::CreatorError),

    /// Error en la consulta del estado de un CFDI en el SAT.
    #[error(transparent)]
    ConsultaSat(#[from] crate::consulta_sat::ConsultaSatError),

    /// Error de entrada/salida.
    #[error(transparent)]
    Io(#[from] std::io::Error),

    /// Otro error con mensaje descriptivo.
    #[error("{0}")]
    Other(String),
}
