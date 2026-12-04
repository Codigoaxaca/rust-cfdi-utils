//! Configuración de la consulta.

use std::time::Duration;

/// URL del servicio productivo de consulta del SAT.
pub const DEFAULT_SERVICE_URL: &str =
    "https://consultaqr.facturaelectronica.sat.gob.mx/ConsultaCFDIService.svc";

/// Tiempo máximo de espera predeterminado.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(10);

/// Configuración del servicio de consulta.
///
/// ```
/// use std::time::Duration;
/// use cfdiutils::consulta_sat::Config;
///
/// let config = Config {
///     timeout: Duration::from_secs(30),
///     ..Config::default()
/// };
/// assert!(config.service_url.ends_with("ConsultaCFDIService.svc"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// URL del servicio. Se puede cambiar para usar un proxy inverso o pruebas.
    pub service_url: String,
    /// Tiempo máximo para completar una consulta. Sólo lo aplican los clientes
    /// incluidos; si se usa un cliente propio hay que configurarlo en él.
    pub timeout: Duration,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            service_url: DEFAULT_SERVICE_URL.to_owned(),
            timeout: DEFAULT_TIMEOUT,
        }
    }
}
