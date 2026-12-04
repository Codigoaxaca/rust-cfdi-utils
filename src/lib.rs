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

/// Ejemplos de la documentación en `docs/`, compilados y ejecutados como doctests.
#[cfg(doctest)]
mod docs_doctests {
    macro_rules! doc_file {
        ($name:ident, $path:literal) => {
            #[doc = include_str!(concat!("../docs/", $path))]
            struct $name;
        };
    }

    #[cfg(feature = "http")]
    #[doc = include_str!("../README.md")]
    struct Readme;

    doc_file!(CadenaDeOrigen, "componentes/cadena-de-origen.md");
    doc_file!(Certificado, "componentes/certificado.md");
    #[cfg(all(feature = "http", feature = "async"))]
    doc_file!(EstadoSat, "componentes/estado-sat.md");
    doc_file!(Nodos, "componentes/nodos.md");
    doc_file!(Elementos, "crear/elementos.md");
    doc_file!(Complementos, "crear/complementos.md");
    doc_file!(CrearCfdi40, "crear/crear-cfdi-40.md");
    doc_file!(CrearRetenciones20, "crear/crear-retenciones-20.md");
    doc_file!(XmlResolver, "componentes/xml-resolver.md");
    doc_file!(LeerCfdi, "leer/leer-cfdi.md");
    doc_file!(LimpiezaCfdi, "leer/limpieza-cfdi.md");
    doc_file!(SumasConceptos, "utilerias/sumas-conceptos.md");
    doc_file!(Utilerias, "utilerias/utilerias.md");
    doc_file!(ValidacionCfdi, "validar/validacion-cfdi.md");
    doc_file!(Validaciones40, "validar/validaciones-40.md");
    #[cfg(feature = "xsd")]
    doc_file!(ValidacionXsd, "validar/validacion-xsd.md");
}
