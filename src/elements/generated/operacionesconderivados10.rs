// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Operaciones con Derivados 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/esquemas/retencionpago/1/operacionesconderivados/operacionesconderivados.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/esquemas/retencionpago/1/operacionesconderivados` |
//! | Prefijo | `operacionesconderivados` |
//! | Esquema XSD | <http://www.sat.gob.mx/esquemas/retencionpago/1/operacionesconderivados/operacionesconderivados.xsd> |
//! | Uso | Complemento del comprobante de retenciones (`retenciones:Complemento`) |
//! | Elemento raíz | [`Operacionesconderivados`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::define_element;
use crate::elements::spec::{AttributeSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec};

/// Espacio de nombres XML de Operaciones con Derivados 1.0.
pub const NAMESPACE: &str =
    "http://www.sat.gob.mx/esquemas/retencionpago/1/operacionesconderivados";
/// Prefijo canónico del SAT para Operaciones con Derivados 1.0.
pub const PREFIX: &str = "operacionesconderivados";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/esquemas/retencionpago/1/operacionesconderivados/operacionesconderivados.xsd";

/// Metadatos del esquema de Operaciones con Derivados 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "operacionesconderivados10",
    title: "Operaciones con Derivados 1.0",
    kind: SchemaKind::ComplementoRetenciones,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&OPERACIONESCONDERIVADOS_SPEC],
};

define_element! {
    /// Nodo `operacionesconderivados:Operacionesconderivados` (Operaciones con Derivados 1.0).
    ///
    /// Complemento para incorporar información de las Operaciones Financieras Derivadas de Capital.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:operacionesconderivados="http://www.sat.gob.mx/esquemas/retencionpago/1/operacionesconderivados"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/esquemas/retencionpago/1/operacionesconderivados http://www.sat.gob.mx/esquemas/retencionpago/1/operacionesconderivados/operacionesconderivados.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:anySimpleType` | Atributo requerido con valor prefijado que indica la versión del complemento de las operaciones financieras derivadas de capital. |
    /// | `MontGanAcum` | requerido | `operacionesconderivados:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el monto de la ganancia acumulable. |
    /// | `MontPerdDed` | requerido | `operacionesconderivados:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el monto de la pérdida deducible. |
    pub struct Operacionesconderivados = "operacionesconderivados:Operacionesconderivados";
    fixed = [
        ("xmlns:operacionesconderivados", "http://www.sat.gob.mx/esquemas/retencionpago/1/operacionesconderivados"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/esquemas/retencionpago/1/operacionesconderivados http://www.sat.gob.mx/esquemas/retencionpago/1/operacionesconderivados/operacionesconderivados.xsd"),
        ("Version", "1.0"),
    ];
    spec = OPERACIONESCONDERIVADOS_SPEC, attributes = &OPERACIONESCONDERIVADOS_ATTRIBUTES, children = &[];
}

static OPERACIONESCONDERIVADOS_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:anySimpleType",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido con valor prefijado que indica la versión del complemento de las operaciones financieras derivadas de capital.",
    },
    AttributeSpec {
        name: "MontGanAcum",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("operacionesconderivados:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el monto de la ganancia acumulable.",
    },
    AttributeSpec {
        name: "MontPerdDed",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("operacionesconderivados:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el monto de la pérdida deducible.",
    },
];

static OPERACIONESCONDERIVADOS_SPEC: ElementSpec = ElementSpec {
    name: "operacionesconderivados:Operacionesconderivados",
    namespace: NAMESPACE,
    rust_type: "Operacionesconderivados",
    documentation: "Complemento para incorporar información de las Operaciones Financieras Derivadas de Capital.",
    attributes: &OPERACIONESCONDERIVADOS_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Operacionesconderivados>,
};
