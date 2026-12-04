// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Intereses Hipotecarios 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/esquemas/retencionpago/1/intereseshipotecarios/intereseshipotecarios.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/esquemas/retencionpago/1/intereseshipotecarios` |
//! | Prefijo | `intereseshipotecarios` |
//! | Esquema XSD | <http://www.sat.gob.mx/esquemas/retencionpago/1/intereseshipotecarios/intereseshipotecarios.xsd> |
//! | Uso | Complemento del comprobante de retenciones (`retenciones:Complemento`) |
//! | Elemento raíz | [`Intereseshipotecarios`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::define_element;
use crate::elements::spec::{AttributeSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec};

/// Espacio de nombres XML de Intereses Hipotecarios 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/esquemas/retencionpago/1/intereseshipotecarios";
/// Prefijo canónico del SAT para Intereses Hipotecarios 1.0.
pub const PREFIX: &str = "intereseshipotecarios";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/esquemas/retencionpago/1/intereseshipotecarios/intereseshipotecarios.xsd";

/// Metadatos del esquema de Intereses Hipotecarios 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "intereseshipotecarios10",
    title: "Intereses Hipotecarios 1.0",
    kind: SchemaKind::ComplementoRetenciones,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&INTERESESHIPOTECARIOS_SPEC],
};

define_element! {
    /// Nodo `intereseshipotecarios:Intereseshipotecarios` (Intereses Hipotecarios 1.0).
    ///
    /// Complemento para expresar la información sobre Intereses reales deducibles por crédito hipotecarios
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:intereseshipotecarios="http://www.sat.gob.mx/esquemas/retencionpago/1/intereseshipotecarios"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/esquemas/retencionpago/1/intereseshipotecarios http://www.sat.gob.mx/esquemas/retencionpago/1/intereseshipotecarios/intereseshipotecarios.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:anySimpleType` | Atributo requerido con valor prefijado que indica la versión del complemento de intereses reales deducibles por crédito hipotecarios |
    /// | `CreditoDeInstFinanc` | requerido | `xs:string`; valores: `SI`, `NO` | Atributo requerido para expresar si el crédito otorgado fue por institución financiera |
    /// | `SaldoInsoluto` | requerido | `intereseshipotecarios:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el saldo insoluto al 31 de diciembre del ejercicio inmediato anterior o fecha de contratación si se llevo a cabo en el ejercicio en curso |
    /// | `PropDeducDelCredit` | opcional | `intereseshipotecarios:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo opcional que expresa la proporción deducible del crédito aplicable sobre los intereses reales devengados y pagados |
    /// | `MontTotIntNominalesDev` | opcional | `intereseshipotecarios:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo opcional que expresa el monto total de intereses nominales devengados |
    /// | `MontTotIntNominalesDevYPag` | opcional | `intereseshipotecarios:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo opcional que expresa el monto total de intereses nominales devengados y pagados |
    /// | `MontTotIntRealPagDeduc` | opcional | `intereseshipotecarios:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo opcional que expresa el monto total de intereses reales pagados deducibles |
    /// | `NumContrato` | opcional | `xs:string`; longitud de 1 a 300 | Atributo opcional que expresa el número de contrato del crédito hipotecario |
    pub struct Intereseshipotecarios = "intereseshipotecarios:Intereseshipotecarios";
    fixed = [
        ("xmlns:intereseshipotecarios", "http://www.sat.gob.mx/esquemas/retencionpago/1/intereseshipotecarios"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/esquemas/retencionpago/1/intereseshipotecarios http://www.sat.gob.mx/esquemas/retencionpago/1/intereseshipotecarios/intereseshipotecarios.xsd"),
        ("Version", "1.0"),
    ];
    spec = INTERESESHIPOTECARIOS_SPEC, attributes = &INTERESESHIPOTECARIOS_ATTRIBUTES, children = &[];
}

static INTERESESHIPOTECARIOS_ATTRIBUTES: [AttributeSpec; 8] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:anySimpleType",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido con valor prefijado que indica la versión del complemento de intereses reales deducibles por crédito hipotecarios",
    },
    AttributeSpec {
        name: "CreditoDeInstFinanc",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["SI", "NO"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar si el crédito otorgado fue por institución financiera",
    },
    AttributeSpec {
        name: "SaldoInsoluto",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("intereseshipotecarios:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el saldo insoluto al 31 de diciembre del ejercicio inmediato anterior o fecha de contratación si se llevo a cabo en el ejercicio en curso",
    },
    AttributeSpec {
        name: "PropDeducDelCredit",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("intereseshipotecarios:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que expresa la proporción deducible del crédito aplicable sobre los intereses reales devengados y pagados",
    },
    AttributeSpec {
        name: "MontTotIntNominalesDev",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("intereseshipotecarios:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que expresa el monto total de intereses nominales devengados",
    },
    AttributeSpec {
        name: "MontTotIntNominalesDevYPag",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("intereseshipotecarios:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que expresa el monto total de intereses nominales devengados y pagados",
    },
    AttributeSpec {
        name: "MontTotIntRealPagDeduc",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("intereseshipotecarios:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que expresa el monto total de intereses reales pagados deducibles",
    },
    AttributeSpec {
        name: "NumContrato",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(300),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que expresa el número de contrato del crédito hipotecario",
    },
];

static INTERESESHIPOTECARIOS_SPEC: ElementSpec = ElementSpec {
    name: "intereseshipotecarios:Intereseshipotecarios",
    namespace: NAMESPACE,
    rust_type: "Intereseshipotecarios",
    documentation: "Complemento para expresar la información sobre Intereses reales deducibles por crédito hipotecarios",
    attributes: &INTERESESHIPOTECARIOS_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Intereseshipotecarios>,
};
