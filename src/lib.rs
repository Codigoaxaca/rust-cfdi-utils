//! # cfdiutils
//!
//! Utilerías para trabajar con CFDI (Comprobante Fiscal Digital por Internet) de México.
//!
//! La documentación de uso en español está en la carpeta `docs/` del repositorio.

#![cfg_attr(docsrs, feature(doc_cfg))]

pub mod cadena_origen;
pub mod certificado;
pub mod cfdi;
pub mod cleaner;
pub mod consulta_sat;
pub mod creator;
pub mod elements;
pub mod error;
pub mod nodes;
pub mod quickreader;
pub mod resolver;
pub mod sumas;
pub mod utils;
pub mod validate;
#[cfg(feature = "xsd")]
pub mod xsd;

pub use cfdi::{Cfdi, CfdiVersion};
pub use error::{Error, Result};
