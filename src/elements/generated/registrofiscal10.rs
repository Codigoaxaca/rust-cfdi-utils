// Código generado por `cargo run -p xtask -- elements`. No editar.
//! CFDI Registro Fiscal 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/cfdiregistrofiscal/cfdiregistrofiscal.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/registrofiscal` |
//! | Prefijo | `registrofiscal` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/cfdiregistrofiscal/cfdiregistrofiscal.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`CFDIRegistroFiscal`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::define_element;
use crate::elements::spec::{AttributeSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec};

/// Espacio de nombres XML de CFDI Registro Fiscal 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/registrofiscal";
/// Prefijo canónico del SAT para CFDI Registro Fiscal 1.0.
pub const PREFIX: &str = "registrofiscal";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/sitio_internet/cfd/cfdiregistrofiscal/cfdiregistrofiscal.xsd";

/// Metadatos del esquema de CFDI Registro Fiscal 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "registrofiscal10",
    title: "CFDI Registro Fiscal 1.0",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&CFDI_REGISTRO_FISCAL_SPEC],
};

define_element! {
    /// Nodo `registrofiscal:CFDIRegistroFiscal` (CFDI Registro Fiscal 1.0).
    ///
    /// Complemento para incluir los datos de identificación de los CFDIs generados en Registro Fiscal.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:registrofiscal="http://www.sat.gob.mx/registrofiscal"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/registrofiscal http://www.sat.gob.mx/sitio_internet/cfd/cfdiregistrofiscal/cfdiregistrofiscal.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:string` | Atributo requerido que indica la versión del complemento CFDI Registro Fiscal. |
    /// | `Folio` | requerido | `xs:string`; patrón `[0-9]{16}` | Atributo requerido para expresar la relación del CFDI con el Registro Fiscal. |
    pub struct CFDIRegistroFiscal = "registrofiscal:CFDIRegistroFiscal";
    fixed = [
        ("xmlns:registrofiscal", "http://www.sat.gob.mx/registrofiscal"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/registrofiscal http://www.sat.gob.mx/sitio_internet/cfd/cfdiregistrofiscal/cfdiregistrofiscal.xsd"),
        ("Version", "1.0"),
    ];
    spec = CFDI_REGISTRO_FISCAL_SPEC, attributes = &CFDI_REGISTRO_FISCAL_ATTRIBUTES, children = &[];
}

static CFDI_REGISTRO_FISCAL_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que indica la versión del complemento CFDI Registro Fiscal.",
    },
    AttributeSpec {
        name: "Folio",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[0-9]{16}"],
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la relación del CFDI con el Registro Fiscal.",
    },
];

static CFDI_REGISTRO_FISCAL_SPEC: ElementSpec = ElementSpec {
    name: "registrofiscal:CFDIRegistroFiscal",
    namespace: NAMESPACE,
    rust_type: "CFDIRegistroFiscal",
    documentation: "Complemento para incluir los datos de identificación de los CFDIs generados en Registro Fiscal.",
    attributes: &CFDI_REGISTRO_FISCAL_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<CFDIRegistroFiscal>,
};
