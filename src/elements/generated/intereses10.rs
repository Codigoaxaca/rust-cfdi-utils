// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Intereses 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/esquemas/retencionpago/1/intereses/intereses.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/esquemas/retencionpago/1/intereses` |
//! | Prefijo | `intereses` |
//! | Esquema XSD | <http://www.sat.gob.mx/esquemas/retencionpago/1/intereses/intereses.xsd> |
//! | Uso | Complemento del comprobante de retenciones (`retenciones:Complemento`) |
//! | Elemento raíz | [`Intereses`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::define_element;
use crate::elements::spec::{AttributeSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec};

/// Espacio de nombres XML de Intereses 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/esquemas/retencionpago/1/intereses";
/// Prefijo canónico del SAT para Intereses 1.0.
pub const PREFIX: &str = "intereses";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/esquemas/retencionpago/1/intereses/intereses.xsd";

/// Metadatos del esquema de Intereses 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "intereses10",
    title: "Intereses 1.0",
    kind: SchemaKind::ComplementoRetenciones,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&INTERESES_SPEC],
};

define_element! {
    /// Nodo `intereses:Intereses` (Intereses 1.0).
    ///
    /// Complemento para expresar los intereses obtenidos por rendimiento en inversiones
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:intereses="http://www.sat.gob.mx/esquemas/retencionpago/1/intereses"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/esquemas/retencionpago/1/intereses http://www.sat.gob.mx/esquemas/retencionpago/1/intereses/intereses.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:anySimpleType` | Atributo requerido con valor prefijado que indica la versión del complemento de intereses obtenidos en el periodo o ejercicio |
    /// | `SistFinanciero` | requerido | `xs:string`; valores: `SI`, `NO` | Atributo requerido para expresar si los interés obtenidos en el periodo o ejercicio provienen del sistema financiero |
    /// | `RetiroAORESRetInt` | requerido | `xs:string`; valores: `SI`, `NO` | Atributo requerido para expresar si los intereses obtenidos fueron retirados en el periodo o ejercicio |
    /// | `OperFinancDerivad` | requerido | `xs:string`; valores: `SI`, `NO` | Atributo requerido para expresar si los intereses obtenidos corresponden a operaciones financieras derivadas. |
    /// | `MontIntNominal` | requerido | `intereses:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el importe del interés Nóminal obtenido en un periodo o ejercicio |
    /// | `MontIntReal` | requerido | `intereses:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el monto de los intereses reales (diferencia que se obtiene restando al tipo de interés nominal y la tasa de inflación del periodo o ejercicio ) |
    /// | `Perdida` | requerido | `intereses:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar la pérdida por los intereses obtenidos en el periodo o ejercicio |
    pub struct Intereses = "intereses:Intereses";
    fixed = [
        ("xmlns:intereses", "http://www.sat.gob.mx/esquemas/retencionpago/1/intereses"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/esquemas/retencionpago/1/intereses http://www.sat.gob.mx/esquemas/retencionpago/1/intereses/intereses.xsd"),
        ("Version", "1.0"),
    ];
    spec = INTERESES_SPEC, attributes = &INTERESES_ATTRIBUTES, children = &[];
}

static INTERESES_ATTRIBUTES: [AttributeSpec; 7] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:anySimpleType",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido con valor prefijado que indica la versión del complemento de intereses obtenidos en el periodo o ejercicio",
    },
    AttributeSpec {
        name: "SistFinanciero",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["SI", "NO"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar si los interés obtenidos en el periodo o ejercicio provienen del sistema financiero",
    },
    AttributeSpec {
        name: "RetiroAORESRetInt",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["SI", "NO"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar si los intereses obtenidos fueron retirados en el periodo o ejercicio",
    },
    AttributeSpec {
        name: "OperFinancDerivad",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["SI", "NO"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar si los intereses obtenidos corresponden a operaciones financieras derivadas.",
    },
    AttributeSpec {
        name: "MontIntNominal",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("intereses:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el importe del interés Nóminal obtenido en un periodo o ejercicio",
    },
    AttributeSpec {
        name: "MontIntReal",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("intereses:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el monto de los intereses reales (diferencia que se obtiene restando al tipo de interés nominal y la tasa de inflación del periodo o ejercicio )",
    },
    AttributeSpec {
        name: "Perdida",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("intereses:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la pérdida por los intereses obtenidos en el periodo o ejercicio",
    },
];

static INTERESES_SPEC: ElementSpec = ElementSpec {
    name: "intereses:Intereses",
    namespace: NAMESPACE,
    rust_type: "Intereses",
    documentation: "Complemento para expresar los intereses obtenidos por rendimiento en inversiones",
    attributes: &INTERESES_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Intereses>,
};
