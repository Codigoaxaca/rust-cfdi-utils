// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Premios 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/esquemas/retencionpago/1/premios/premios.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/esquemas/retencionpago/1/premios` |
//! | Prefijo | `premios` |
//! | Esquema XSD | <http://www.sat.gob.mx/esquemas/retencionpago/1/premios/premios.xsd> |
//! | Uso | Complemento del comprobante de retenciones (`retenciones:Complemento`) |
//! | Elemento raíz | [`Premios`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::define_element;
use crate::elements::spec::{AttributeSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec};

/// Espacio de nombres XML de Premios 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/esquemas/retencionpago/1/premios";
/// Prefijo canónico del SAT para Premios 1.0.
pub const PREFIX: &str = "premios";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/esquemas/retencionpago/1/premios/premios.xsd";

/// Metadatos del esquema de Premios 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "premios10",
    title: "Premios 1.0",
    kind: SchemaKind::ComplementoRetenciones,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&PREMIOS_SPEC],
};

define_element! {
    /// Nodo `premios:Premios` (Premios 1.0).
    ///
    /// Complemento para expresar los premios obtenidos en un periodo o ejercicio
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:premios="http://www.sat.gob.mx/esquemas/retencionpago/1/premios"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/esquemas/retencionpago/1/premios http://www.sat.gob.mx/esquemas/retencionpago/1/premios/premios.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:anySimpleType` | Atributo requerido con valor prefijado que indica la versión del complemento de premios obtenidos |
    /// | `EntidadFederativa` | requerido | `c_retenciones:c_EntidadesFederativas` (catálogo) | Atributo requerido para expresar la entidad federativa en la que se paga el premio obtenido, conforme al catálogo. |
    /// | `MontTotPago` | requerido | `premios:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el importe del pago realizado por la obtención de un premio |
    /// | `MontTotPagoGrav` | requerido | `premios:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el importe gravado en la obtención de un premio |
    /// | `MontTotPagoExent` | requerido | `premios:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el monto total exento en la obtención de un premio |
    pub struct Premios = "premios:Premios";
    fixed = [
        ("xmlns:premios", "http://www.sat.gob.mx/esquemas/retencionpago/1/premios"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/esquemas/retencionpago/1/premios http://www.sat.gob.mx/esquemas/retencionpago/1/premios/premios.xsd"),
        ("Version", "1.0"),
    ];
    spec = PREMIOS_SPEC, attributes = &PREMIOS_ATTRIBUTES, children = &[];
}

static PREMIOS_ATTRIBUTES: [AttributeSpec; 5] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:anySimpleType",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido con valor prefijado que indica la versión del complemento de premios obtenidos",
    },
    AttributeSpec {
        name: "EntidadFederativa",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("c_retenciones:c_EntidadesFederativas"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la entidad federativa en la que se paga el premio obtenido, conforme al catálogo.",
    },
    AttributeSpec {
        name: "MontTotPago",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("premios:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el importe del pago realizado por la obtención de un premio",
    },
    AttributeSpec {
        name: "MontTotPagoGrav",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("premios:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el importe gravado en la obtención de un premio",
    },
    AttributeSpec {
        name: "MontTotPagoExent",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("premios:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el monto total exento en la obtención de un premio",
    },
];

static PREMIOS_SPEC: ElementSpec = ElementSpec {
    name: "premios:Premios",
    namespace: NAMESPACE,
    rust_type: "Premios",
    documentation: "Complemento para expresar los premios obtenidos en un periodo o ejercicio",
    attributes: &PREMIOS_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Premios>,
};
