//! # cfdiutils
//!
//! Utilerías para trabajar con **CFDI** (Comprobante Fiscal Digital por Internet, la factura
//! electrónica de México): crear y sellar comprobantes, leer certificados y llaves del SAT,
//! generar la cadena de origen, validar comprobantes y consultar su estado en el SAT.
//!
//! Todo está escrito en Rust puro: sin OpenSSL, sin `xsltproc` y sin `libxml2`.
//!
//! ## Crear y sellar un CFDI 4.0
//!
//! [`CfdiCreator40`](creator::CfdiCreator40) arma el comprobante con métodos tipados, calcula
//! los totales a partir de los conceptos y lo sella con el certificado de sello digital (CSD):
//!
//! ```
//! use cfdiutils::attrs;
//! use cfdiutils::certificado::Credential;
//! use cfdiutils::creator::CfdiCreator40;
//!
//! // CSD de pruebas del SAT incluido en el repositorio
//! let csd = Credential::open_files(
//!     "tests/assets/certs/EKU9003173C9.cer",
//!     "tests/assets/certs/EKU9003173C9.key",
//!     "12345678a",
//! )?;
//!
//! // NoCertificado, Certificado y el Rfc y Nombre del emisor se toman del CSD
//! let mut creator = CfdiCreator40::with_certificado(
//!     attrs! {
//!         "Serie" => "A",
//!         "Folio" => "1001",
//!         "Fecha" => "2023-06-18T19:20:21",
//!         "FormaPago" => "03",
//!         "Moneda" => "MXN",
//!         "TipoDeComprobante" => "I",
//!         "Exportacion" => "01",
//!         "MetodoPago" => "PUE",
//!         "LugarExpedicion" => "52000",
//!     },
//!     csd.certificado(),
//! );
//!
//! let comprobante = creator.comprobante_mut();
//! comprobante.add_emisor(attrs! {"RegimenFiscal" => "601"});
//! comprobante.add_receptor(attrs! {
//!     "Rfc" => "COSC8001137NA",
//!     "Nombre" => "CARLOS CORTES SOTO",
//!     "DomicilioFiscalReceptor" => "52000",
//!     "RegimenFiscalReceptor" => "612",
//!     "UsoCFDI" => "G03",
//! });
//! comprobante
//!     .add_concepto(attrs! {
//!         "ClaveProdServ" => "81112100",
//!         "Cantidad" => "1",
//!         "ClaveUnidad" => "E48",
//!         "Descripcion" => "Servicio de desarrollo de software",
//!         "ValorUnitario" => "10000.00",
//!         "Importe" => "10000.00",
//!         "ObjetoImp" => "02",
//!     })
//!     .add_traslado(attrs! {
//!         "Base" => "10000.00",
//!         "Impuesto" => "002",
//!         "TipoFactor" => "Tasa",
//!         "TasaOCuota" => "0.160000",
//!         "Importe" => "1600.00",
//!     });
//!
//! creator.add_sumas_conceptos(2);                // SubTotal, Total y cfdi:Impuestos
//! creator.move_sat_definitions_to_comprobante(); // xmlns de complementos en la raíz
//! creator.add_sello(&csd)?;                      // cadena de origen + SHA-256
//!
//! let asserts = creator.validate();              // estructura, Anexo 20, sumas y sello
//! assert!(!asserts.has_errors());
//!
//! let xml = creator.as_xml();
//! assert!(xml.contains(r#"Total="11600.00""#));
//! // creator.save_xml("factura.xml")?;
//! # Ok::<(), cfdiutils::Error>(())
//! ```
//!
//! ## Leer y validar un CFDI recibido
//!
//! ```
//! use cfdiutils::Cfdi;
//! use cfdiutils::validate::CfdiValidator40;
//!
//! let xml = std::fs::read_to_string("tests/assets/cfdi40-real.xml")?;
//! let cfdi = Cfdi::from_xml(&xml)?;
//! let reader = cfdi.quick_reader();
//! let uuid = reader.path("complemento/timbreFiscalDigital").attr("uuid");
//! assert_eq!(uuid.len(), 36);
//!
//! let asserts = CfdiValidator40::new().validate_xml(&xml)?;
//! for error in asserts.errors() {
//!     println!("{error}");
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ## Módulos
//!
//! | Módulo | Contenido |
//! | --- | --- |
//! | [`creator`] | [`CfdiCreator40`](creator::CfdiCreator40) y [`RetencionesCreator20`](creator::RetencionesCreator20): crear, sumar, sellar y validar. |
//! | [`elements`] | Elementos tipados de CFDI 4.0, Retenciones 2.0, Timbre Fiscal Digital y todos los complementos vigentes (47 esquemas del SAT). |
//! | [`certificado`] | [`Certificado`](certificado::Certificado), [`PrivateKey`](certificado::PrivateKey) y [`Credential`](certificado::Credential): CSD y FIEL en DER o PEM, firma y verificación. |
//! | [`cadena_origen`] | Cadena de origen con un intérprete XSLT propio y las hojas oficiales del SAT incluidas. |
//! | [`validate`] | [`CfdiValidator40`](validate::CfdiValidator40): estructura, Anexo 20, sumas, sellos, timbre y certificado. |
//! | [`consulta_sat`] | Estado de un CFDI en el SAT (vigente, cancelado, EFOS…), síncrono o asíncrono. |
//! | [`Cfdi`], [`quickreader`] | Lectura de comprobantes y acceso rápido a sus datos sin prefijos. |
//! | [`cleaner`] | Limpieza de CFDI recibidos: addendas y espacios de nombres ajenos al SAT. |
//! | [`nodes`] | Árbol XML genérico ([`Node`](nodes::Node)) con lectura y escritura seguras. |
//! | [`resolver`] | Descarga y caché local de los recursos del SAT (XSD, XSLT y certificados). |
//! | [`sumas`], [`utils`] | Sumas de conceptos con aritmética decimal exacta, RFC, importes y monedas. |
//! | `xsd` | Validación contra los esquemas XSD del SAT (característica `xsd`). |
//!
//! ## Características de Cargo
//!
//! | Característica | Predeterminada | Descripción |
//! | --- | --- | --- |
//! | `http` | sí | Consulta de estado en el SAT y descarga de recursos con `ureq`. |
//! | `async` | no | Consulta de estado en el SAT asíncrona con `reqwest`. |
//! | `xsd` | no | Validación contra los esquemas XSD del SAT. |
//!
//! Versión mínima de Rust: 1.87.
//!
//! ## Guías
//!
//! La documentación de uso, en español, está en la carpeta
//! [`docs/`](https://github.com/Codigoaxaca/rust-cfdi-utils/blob/main/docs/README.md) del
//! repositorio:
//!
//! - **Crear**: [CFDI 4.0](https://github.com/Codigoaxaca/rust-cfdi-utils/blob/main/docs/crear/crear-cfdi-40.md) ·
//!   [Retenciones 2.0](https://github.com/Codigoaxaca/rust-cfdi-utils/blob/main/docs/crear/crear-retenciones-20.md) ·
//!   [elementos](https://github.com/Codigoaxaca/rust-cfdi-utils/blob/main/docs/crear/elementos.md) ·
//!   [complementos](https://github.com/Codigoaxaca/rust-cfdi-utils/blob/main/docs/crear/complementos.md)
//! - **Leer**: [lectura de CFDI](https://github.com/Codigoaxaca/rust-cfdi-utils/blob/main/docs/leer/leer-cfdi.md) ·
//!   [limpieza](https://github.com/Codigoaxaca/rust-cfdi-utils/blob/main/docs/leer/limpieza-cfdi.md)
//! - **Validar**: [validación de CFDI](https://github.com/Codigoaxaca/rust-cfdi-utils/blob/main/docs/validar/validacion-cfdi.md) ·
//!   [validaciones de CFDI 4.0](https://github.com/Codigoaxaca/rust-cfdi-utils/blob/main/docs/validar/validaciones-40.md) ·
//!   [validación XSD](https://github.com/Codigoaxaca/rust-cfdi-utils/blob/main/docs/validar/validacion-xsd.md)
//! - **Componentes**: [certificados y llaves](https://github.com/Codigoaxaca/rust-cfdi-utils/blob/main/docs/componentes/certificado.md) ·
//!   [cadena de origen](https://github.com/Codigoaxaca/rust-cfdi-utils/blob/main/docs/componentes/cadena-de-origen.md) ·
//!   [estado del CFDI en el SAT](https://github.com/Codigoaxaca/rust-cfdi-utils/blob/main/docs/componentes/estado-sat.md) ·
//!   [nodos XML](https://github.com/Codigoaxaca/rust-cfdi-utils/blob/main/docs/componentes/nodos.md) ·
//!   [recursos del SAT](https://github.com/Codigoaxaca/rust-cfdi-utils/blob/main/docs/componentes/xml-resolver.md)
//! - **Utilerías**: [sumas de conceptos](https://github.com/Codigoaxaca/rust-cfdi-utils/blob/main/docs/utilerias/sumas-conceptos.md) ·
//!   [RFC, importes y monedas](https://github.com/Codigoaxaca/rust-cfdi-utils/blob/main/docs/utilerias/utilerias.md)
//!
//! ## Seguridad
//!
//! La librería está pensada para procesar CFDI que no son de confianza: no resuelve entidades
//! externas ni DTD, el motor XSLT no puede leer archivos, limita la profundidad del XML
//! ([`nodes::MAX_XML_DEPTH`]) y solo descarga recursos de los servidores del SAT por HTTPS.
//! Validar un CFDI no demuestra que el SAT lo haya timbrado: para eso verifica el sello del
//! timbre con un [`XmlResolver`](resolver::XmlResolver) y consulta su estado en el SAT.
//! El modelo de seguridad completo está en
//! [SECURITY.md](https://github.com/Codigoaxaca/rust-cfdi-utils/blob/main/SECURITY.md).
//!
//! ## Licencia
//!
//! [Mozilla Public License 2.0](https://mozilla.org/MPL/2.0/): se permite el uso comercial y en
//! software cerrado; las modificaciones a los archivos de esta librería que se distribuyan deben
//! publicarse bajo la misma licencia. Inspirada en
//! [eclipxe13/CfdiUtils](https://github.com/eclipxe13/CfdiUtils) (PHP).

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
