//! Mensajes SOAP del servicio de consulta, sin acceso a red.

use super::request::escape_xml;
use super::{Config, ConsultaSatError, RequestParameters, StatusResponse};

/// Valor del encabezado `SOAPAction` de la operación de consulta.
pub const SOAP_ACTION: &str = "http://tempuri.org/IConsultaCFDIService/Consulta";

/// Valor del encabezado `Content-Type` de la petición.
pub const CONTENT_TYPE: &str = "text/xml; charset=utf-8";

const NS_SOAP: &str = "http://schemas.xmlsoap.org/soap/envelope/";
const NS_SERVICIO: &str = "http://tempuri.org/";

/// Petición HTTP lista para enviarse con cualquier cliente.
///
/// Se envía con el método `POST` a [`SoapRequest::url`], con los encabezados de
/// [`SoapRequest::headers`] y [`SoapRequest::body`] como cuerpo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoapRequest {
    /// URL del servicio.
    pub url: String,
    /// Acción SOAP, sin comillas.
    pub soap_action: String,
    /// Tipo de contenido del cuerpo.
    pub content_type: String,
    /// Sobre SOAP 1.1.
    pub body: String,
}

impl SoapRequest {
    /// Encabezados HTTP de la petición, como pares `(nombre, valor)`.
    ///
    /// El valor de `SOAPAction` va entre comillas, como lo indica SOAP 1.1.
    pub fn headers(&self) -> [(&'static str, String); 2] {
        [
            ("Content-Type", self.content_type.clone()),
            ("SOAPAction", format!("\"{}\"", self.soap_action)),
        ]
    }
}

/// Construye la petición de consulta para los datos de un CFDI.
pub fn build_soap_request(parameters: &RequestParameters, config: &Config) -> SoapRequest {
    build_soap_request_from_expression(&parameters.expression(), config)
}

/// Construye la petición de consulta a partir de una expresión impresa, por
/// ejemplo el texto leído de un código QR. La expresión se envía sin cambios.
pub fn build_soap_request_from_expression(expression: &str, config: &Config) -> SoapRequest {
    let expression = escape_xml(expression);
    let body = format!(
        concat!(
            r#"<?xml version="1.0" encoding="UTF-8"?>"#,
            r#"<s:Envelope xmlns:s="{soap}"><s:Body>"#,
            r#"<c:Consulta xmlns:c="{servicio}">"#,
            "<c:expresionImpresa>{expression}</c:expresionImpresa>",
            "</c:Consulta></s:Body></s:Envelope>",
        ),
        soap = NS_SOAP,
        servicio = NS_SERVICIO,
        expression = expression,
    );
    SoapRequest {
        url: config.service_url.clone(),
        soap_action: SOAP_ACTION.to_owned(),
        content_type: CONTENT_TYPE.to_owned(),
        body,
    }
}

/// Interpreta el cuerpo de la respuesta SOAP del servicio.
///
/// # Errores
///
/// - [`ConsultaSatError::SoapFault`] si el servicio devolvió un `Fault`.
/// - [`ConsultaSatError::RespuestaInvalida`] si el contenido no es XML o no tiene
///   `ConsultaResult` con `CodigoEstatus` y `Estado`.
pub fn parse_soap_response(xml: &str) -> Result<StatusResponse, ConsultaSatError> {
    let xml = xml.strip_prefix('\u{feff}').unwrap_or(xml).trim();
    if xml.is_empty() {
        return Err(invalida("la respuesta está vacía"));
    }
    let document =
        roxmltree::Document::parse(xml).map_err(|e| invalida(&format!("no es XML válido: {e}")))?;

    if let Some(fault) = document
        .descendants()
        .find(|n| n.has_tag_name((NS_SOAP, "Fault")))
    {
        // Los hijos de un `Fault` de SOAP 1.1 pueden venir con o sin prefijo.
        let hijo = |nombre: &str| {
            fault
                .children()
                .find(|n| n.is_element() && n.tag_name().name() == nombre)
                .map(texto)
                .unwrap_or_default()
        };
        return Err(ConsultaSatError::SoapFault {
            codigo: hijo("faultcode"),
            mensaje: hijo("faultstring"),
        });
    }

    let result = document
        .descendants()
        .find(|n| n.has_tag_name((NS_SERVICIO, "ConsultaResult")))
        .ok_or_else(|| invalida("no contiene el elemento ConsultaResult"))?;

    // Un elemento ausente o marcado como `nil` no tiene valor.
    let valor = |nombre: &str| {
        result
            .children()
            .find(|n| n.is_element() && n.tag_name().name() == nombre)
            .filter(|n| !es_nil(*n))
            .map(texto)
    };
    let requerido = |nombre: &str| {
        valor(nombre).ok_or_else(|| invalida(&format!("no contiene ConsultaResult/{nombre}")))
    };

    Ok(StatusResponse::new(
        requerido("CodigoEstatus")?,
        requerido("Estado")?,
        valor("EsCancelable").unwrap_or_default(),
        valor("EstatusCancelacion").unwrap_or_default(),
        valor("ValidacionEFOS").unwrap_or_default(),
    ))
}

/// Interpreta una respuesta HTTP completa: un `Fault` suele llegar con estado 500,
/// por lo que el cuerpo se revisa antes de reportar el estado HTTP.
#[cfg(any(feature = "http", feature = "async"))]
pub(super) fn interpret_http_response(
    status: u16,
    body: &str,
) -> Result<StatusResponse, ConsultaSatError> {
    let parsed = parse_soap_response(body);
    if (200..300).contains(&status) || matches!(parsed, Err(ConsultaSatError::SoapFault { .. })) {
        parsed
    } else {
        Err(ConsultaSatError::EstadoHttp(status))
    }
}

fn invalida(razon: &str) -> ConsultaSatError {
    ConsultaSatError::RespuestaInvalida(razon.to_owned())
}

fn es_nil(node: roxmltree::Node<'_, '_>) -> bool {
    node.attribute(("http://www.w3.org/2001/XMLSchema-instance", "nil"))
        .is_some_and(|v| v == "true" || v == "1")
}

fn texto(node: roxmltree::Node<'_, '_>) -> String {
    node.descendants()
        .filter(|n| n.is_text())
        .filter_map(|n| n.text())
        .collect()
}
