// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Divisas 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/divisas/divisas.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/divisas` |
//! | Prefijo | `divisas` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/divisas/divisas.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`Divisas`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::define_element;
use crate::elements::spec::{AttributeSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec};

/// Espacio de nombres XML de Divisas 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/divisas";
/// Prefijo canónico del SAT para Divisas 1.0.
pub const PREFIX: &str = "divisas";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/sitio_internet/cfd/divisas/divisas.xsd";

/// Metadatos del esquema de Divisas 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "divisas10",
    title: "Divisas 1.0",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&DIVISAS_SPEC],
};

define_element! {
    /// Nodo `divisas:Divisas` (Divisas 1.0).
    ///
    /// Complemento al Comprobante Fiscal Digital (CFD) y Comprobante Fiscal Digital por Internet (CFDI) para identificar las operaciones de compra y venta de divisas que realizan los centros cambiarios y las casa de cambio; haciendo mención expresa de que los comprobantes se expiden por la “compra”, o bien, por la “venta” de divisas.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:divisas="http://www.sat.gob.mx/divisas"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/divisas http://www.sat.gob.mx/sitio_internet/cfd/divisas/divisas.xsd"`
    /// - `version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `version` | requerido, fijo `1.0` | `xs:string` | Atributo requerido para expresar la versión del complemento de divisas |
    /// | `tipoOperacion` | requerido | `xs:string`; valores: `compra`, `venta` | Elemento para definir el tipo de operación realizada. venta o compra de divisas |
    pub struct Divisas = "divisas:Divisas";
    fixed = [
        ("xmlns:divisas", "http://www.sat.gob.mx/divisas"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/divisas http://www.sat.gob.mx/sitio_internet/cfd/divisas/divisas.xsd"),
        ("version", "1.0"),
    ];
    spec = DIVISAS_SPEC, attributes = &DIVISAS_ATTRIBUTES, children = &[];
}

static DIVISAS_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la versión del complemento de divisas",
    },
    AttributeSpec {
        name: "tipoOperacion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["compra", "venta"],
            ..ValueSpec::DEFAULT
        },
        documentation: "Elemento para definir el tipo de operación realizada. venta o compra de divisas",
    },
];

static DIVISAS_SPEC: ElementSpec = ElementSpec {
    name: "divisas:Divisas",
    namespace: NAMESPACE,
    rust_type: "Divisas",
    documentation: "Complemento al Comprobante Fiscal Digital (CFD) y Comprobante Fiscal Digital por Internet (CFDI) para identificar las operaciones de compra y venta de divisas que realizan los centros cambiarios y las casa de cambio; haciendo mención expresa de que los comprobantes se expiden por la “compra”, o bien, por la “venta” de divisas.",
    attributes: &DIVISAS_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Divisas>,
};
