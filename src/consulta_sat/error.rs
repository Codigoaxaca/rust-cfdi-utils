//! Error del módulo de consulta de estado.

use thiserror::Error;

/// Error en la consulta del estado de un CFDI en el SAT.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ConsultaSatError {
    /// La versión de CFDI no es 3.2, 3.3 ni 4.0.
    #[error("versión de CFDI no soportada: {0:?} (se admiten 3.2, 3.3 y 4.0)")]
    VersionNoSoportada(String),

    /// El total no es un número decimal válido para la expresión impresa.
    #[error(
        "total no válido: {0:?} (se espera un número no negativo con hasta 18 dígitos enteros)"
    )]
    TotalInvalido(String),

    /// El contenido XML del CFDI no está bien formado.
    #[error("XML no válido: {0}")]
    XmlInvalido(#[from] roxmltree::Error),

    /// El documento XML no es un CFDI.
    #[error(
        "el documento no es un CFDI: elemento raíz {raiz:?} con espacio de nombres {espacio:?}"
    )]
    NoEsCfdi {
        /// Nombre local del elemento raíz.
        raiz: String,
        /// Espacio de nombres del elemento raíz.
        espacio: String,
    },

    /// Al CFDI le falta un dato necesario para construir la expresión impresa.
    #[error("al CFDI le falta el dato {0}")]
    DatoFaltante(&'static str),

    /// El texto no es una expresión impresa reconocible.
    #[error("expresión impresa no válida: {0}")]
    ExpresionInvalida(String),

    /// El servicio respondió con un error SOAP (`Fault`).
    #[error("el servicio del SAT respondió con un error SOAP: {codigo}: {mensaje}")]
    SoapFault {
        /// Código del error (`faultcode`).
        codigo: String,
        /// Descripción del error (`faultstring`).
        mensaje: String,
    },

    /// La respuesta del servicio no tiene la estructura esperada.
    #[error("respuesta del servicio del SAT no válida: {0}")]
    RespuestaInvalida(String),

    /// El servicio respondió con un estado HTTP que no es exitoso.
    #[error("el servicio del SAT respondió con el estado HTTP {0}")]
    EstadoHttp(u16),

    /// No fue posible comunicarse con el servicio (red, TLS, tiempo de espera).
    #[error("no fue posible comunicarse con el servicio del SAT: {0}")]
    Transporte(#[source] Box<dyn std::error::Error + Send + Sync + 'static>),
}
