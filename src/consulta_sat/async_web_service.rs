//! Cliente asíncrono basado en `reqwest`.

use super::soap::interpret_http_response;
use super::{
    Config, ConsultaSatError, RequestParameters, SoapRequest, StatusResponse, build_soap_request,
    build_soap_request_from_expression,
};

const USER_AGENT: &str = concat!("cfdiutils/", env!("CARGO_PKG_VERSION"));

/// Cliente asíncrono del servicio de consulta de estado del SAT.
///
/// Requiere la característica `async` y un entorno de ejecución compatible con
/// `reqwest` (Tokio).
///
/// ```no_run
/// use cfdiutils::consulta_sat::{AsyncWebService, Config, RequestParameters};
///
/// # async fn ejemplo(xml: &str) -> Result<(), cfdiutils::consulta_sat::ConsultaSatError> {
/// let servicio = AsyncWebService::new(Config::default())?;
/// let parametros = RequestParameters::from_xml(xml)?;
/// let respuesta = servicio.consultar(&parametros).await?;
/// println!("{}", respuesta.estado());
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct AsyncWebService {
    config: Config,
    client: reqwest::Client,
}

impl AsyncWebService {
    /// Crea el cliente con la configuración indicada.
    ///
    /// # Errores
    ///
    /// [`ConsultaSatError::Transporte`] si no se puede inicializar el cliente HTTP
    /// (por ejemplo, si el sistema no tiene certificados raíz).
    pub fn new(config: Config) -> Result<Self, ConsultaSatError> {
        let client = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .build()
            .map_err(transporte)?;
        Ok(Self::with_client(config, client))
    }

    /// Crea el servicio usando un cliente de `reqwest` propio, por ejemplo para
    /// configurar un proxy o compartir conexiones. La URL y el tiempo de espera se
    /// toman de `config`.
    pub fn with_client(config: Config, client: reqwest::Client) -> Self {
        Self { config, client }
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
    pub async fn consultar(
        &self,
        parameters: &RequestParameters,
    ) -> Result<StatusResponse, ConsultaSatError> {
        self.send(build_soap_request(parameters, &self.config))
            .await
    }

    /// Consulta el estado a partir de una expresión impresa (texto del código QR).
    ///
    /// # Errores
    ///
    /// Los mismos que [`AsyncWebService::consultar`].
    pub async fn consultar_expresion(
        &self,
        expression: &str,
    ) -> Result<StatusResponse, ConsultaSatError> {
        self.send(build_soap_request_from_expression(expression, &self.config))
            .await
    }

    async fn send(&self, request: SoapRequest) -> Result<StatusResponse, ConsultaSatError> {
        let mut builder = self.client.post(&request.url).timeout(self.config.timeout);
        for (nombre, valor) in request.headers() {
            builder = builder.header(nombre, valor);
        }
        let response = builder
            .body(request.body)
            .send()
            .await
            .map_err(transporte)?;
        let status = response.status().as_u16();
        let body = response.text().await.map_err(transporte)?;
        interpret_http_response(status, &body)
    }
}

fn transporte(error: reqwest::Error) -> ConsultaSatError {
    ConsultaSatError::Transporte(Box::new(error))
}
