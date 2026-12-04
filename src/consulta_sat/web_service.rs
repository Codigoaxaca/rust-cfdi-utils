//! Cliente bloqueante basado en `ureq`.

use super::soap::interpret_http_response;
use super::{
    Config, ConsultaSatError, RequestParameters, SoapRequest, StatusResponse, build_soap_request,
    build_soap_request_from_expression,
};

const USER_AGENT: &str = concat!("cfdiutils/", env!("CARGO_PKG_VERSION"));

/// Cliente bloqueante del servicio de consulta de estado del SAT.
///
/// Requiere la característica `http` (activa de forma predeterminada).
///
/// ```no_run
/// use cfdiutils::consulta_sat::{RequestParameters, WebService};
///
/// let xml = std::fs::read_to_string("cfdi.xml")?;
/// let parametros = RequestParameters::from_xml(&xml)?;
/// let respuesta = WebService::default().consultar(&parametros)?;
/// println!("{}", respuesta.estado());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct WebService {
    config: Config,
    agent: ureq::Agent,
}

impl WebService {
    /// Crea el cliente con la configuración indicada.
    pub fn new(config: Config) -> Self {
        let agent = ureq::Agent::config_builder()
            .user_agent(USER_AGENT)
            .build()
            .new_agent();
        Self::with_agent(config, agent)
    }

    /// Crea el cliente usando un agente de `ureq` propio, por ejemplo para
    /// configurar un proxy o el TLS. La URL y el tiempo de espera se toman
    /// de `config`.
    pub fn with_agent(config: Config, agent: ureq::Agent) -> Self {
        Self { config, agent }
    }

    /// Configuración en uso.
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Consulta el estado de un CFDI.
    ///
    /// # Errores
    ///
    /// Si hay un problema de comunicación o la respuesta no es la esperada. Que el
    /// SAT no encuentre el comprobante **no** es un error: se reporta en
    /// [`StatusResponse`].
    pub fn consultar(
        &self,
        parameters: &RequestParameters,
    ) -> Result<StatusResponse, ConsultaSatError> {
        self.send(&build_soap_request(parameters, &self.config))
    }

    /// Consulta el estado a partir de una expresión impresa (texto del código QR).
    ///
    /// # Errores
    ///
    /// Los mismos que [`WebService::consultar`].
    pub fn consultar_expresion(
        &self,
        expression: &str,
    ) -> Result<StatusResponse, ConsultaSatError> {
        self.send(&build_soap_request_from_expression(
            expression,
            &self.config,
        ))
    }

    fn send(&self, request: &SoapRequest) -> Result<StatusResponse, ConsultaSatError> {
        let mut builder = self.agent.post(&request.url);
        for (nombre, valor) in request.headers() {
            builder = builder.header(nombre, valor);
        }
        let mut response = builder
            .config()
            .timeout_global(Some(self.config.timeout))
            // Un `Fault` llega con estado 500 y hay que leer su cuerpo.
            .http_status_as_error(false)
            .build()
            .send(request.body.as_str())
            .map_err(transporte)?;
        let status = response.status().as_u16();
        let body = response.body_mut().read_to_string().map_err(transporte)?;
        interpret_http_response(status, &body)
    }
}

impl Default for WebService {
    fn default() -> Self {
        Self::new(Config::default())
    }
}

fn transporte(error: ureq::Error) -> ConsultaSatError {
    ConsultaSatError::Transporte(Box::new(error))
}
