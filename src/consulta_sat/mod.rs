//! Expresión impresa (texto del código QR) y consulta del estado de un CFDI en el
//! web service del SAT.
//!
//! - [`RequestParameters`]: datos del CFDI; genera la expresión impresa con
//!   [`RequestParameters::expression`].
//! - [`build_soap_request`] y [`parse_soap_response`]: mensajes SOAP, sin red, para
//!   usar cualquier cliente HTTP.
//! - [`StatusResponse`]: respuesta con los textos originales y sus enumerados.
//!
//! ```
//! use cfdiutils::consulta_sat::{Config, RequestParameters, build_soap_request};
//!
//! let parametros = RequestParameters::from_expression(
//!     "https://verificacfdi.facturaelectronica.sat.gob.mx/default.aspx\
//!      ?id=CEE4BE01-ADFA-4DEB-8421-ADD60F0BEDAC\
//!      &re=POT9207213D6&rr=DIM8701081LA&tt=2010.01&fe=/OAgdg==",
//! )?;
//! let peticion = build_soap_request(&parametros, &Config::default());
//! assert!(peticion.body.contains("expresionImpresa"));
//! # Ok::<(), cfdiutils::consulta_sat::ConsultaSatError>(())
//! ```

mod config;
mod error;
mod request;
mod response;
mod soap;

pub use config::{Config, DEFAULT_SERVICE_URL, DEFAULT_TIMEOUT};
pub use error::ConsultaSatError;
pub use request::{RequestParameters, URL_VERIFICACION_CFDI, VersionCfdi};
pub use response::{
    CodigoEstatus, EsCancelable, EstadoCfdi, EstatusCancelacion, StatusResponse, ValidacionEfos,
};
pub use soap::{
    CONTENT_TYPE, SOAP_ACTION, SoapRequest, build_soap_request, build_soap_request_from_expression,
    parse_soap_response,
};
