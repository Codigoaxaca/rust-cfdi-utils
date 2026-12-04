// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Arrendamiento en Fideicomiso 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/esquemas/retencionpago/1/arrendamientoenfideicomiso/arrendamientoenfideicomiso.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/esquemas/retencionpago/1/arrendamientoenfideicomiso` |
//! | Prefijo | `arrendamientoenfideicomiso` |
//! | Esquema XSD | <http://www.sat.gob.mx/esquemas/retencionpago/1/arrendamientoenfideicomiso/arrendamientoenfideicomiso.xsd> |
//! | Uso | Complemento del comprobante de retenciones (`retenciones:Complemento`) |
//! | Elemento raíz | [`Arrendamientoenfideicomiso`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::define_element;
use crate::elements::spec::{AttributeSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec};

/// Espacio de nombres XML de Arrendamiento en Fideicomiso 1.0.
pub const NAMESPACE: &str =
    "http://www.sat.gob.mx/esquemas/retencionpago/1/arrendamientoenfideicomiso";
/// Prefijo canónico del SAT para Arrendamiento en Fideicomiso 1.0.
pub const PREFIX: &str = "arrendamientoenfideicomiso";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/esquemas/retencionpago/1/arrendamientoenfideicomiso/arrendamientoenfideicomiso.xsd";

/// Metadatos del esquema de Arrendamiento en Fideicomiso 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "arrendamientoenfideicomiso10",
    title: "Arrendamiento en Fideicomiso 1.0",
    kind: SchemaKind::ComplementoRetenciones,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&ARRENDAMIENTOENFIDEICOMISO_SPEC],
};

define_element! {
    /// Nodo `arrendamientoenfideicomiso:Arrendamientoenfideicomiso` (Arrendamiento en Fideicomiso 1.0).
    ///
    /// Complemento para expresar el arrendamiento de bienes de un periodo o ejercicio determinado (incluye FIBRAS).
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:arrendamientoenfideicomiso="http://www.sat.gob.mx/esquemas/retencionpago/1/arrendamientoenfideicomiso"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/esquemas/retencionpago/1/arrendamientoenfideicomiso http://www.sat.gob.mx/esquemas/retencionpago/1/arrendamientoenfideicomiso/arrendamientoenfideicomiso.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:anySimpleType` | Atributo requerido con valor prefijado que indica la versión del complemento de arrendamiento financiero |
    /// | `PagProvEfecPorFiduc` | requerido | `arrendamientoenfideicomiso:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el importe del pago efectuado por parte del fiduciario al arrendador de bienes en el periodo |
    /// | `RendimFideicom` | requerido | `arrendamientoenfideicomiso:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el importe de los rendimientos obtenidos en el periodo por el arrendamiento de bienes |
    /// | `DeduccCorresp` | requerido | `arrendamientoenfideicomiso:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el importe de las deducciones correspondientes al arrendamiento de los bienes durante el periodo |
    /// | `MontTotRet` | opcional | `arrendamientoenfideicomiso:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo opcional para expresar el monto total de la retención del arrendamiento de los bienes del periodo |
    /// | `MontResFiscDistFibras` | opcional | `arrendamientoenfideicomiso:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo opcional para expresar el monto del resultado fiscal distribuido por FIBRAS |
    /// | `MontOtrosConceptDistr` | opcional | `arrendamientoenfideicomiso:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo opcional para expresar el monto de otros conceptos distribuidos |
    /// | `DescrMontOtrosConceptDistr` | opcional | `xs:string` | Atributo opcional para describir los conceptos distribuidos cuando se señalen otros conceptos. |
    pub struct Arrendamientoenfideicomiso = "arrendamientoenfideicomiso:Arrendamientoenfideicomiso";
    fixed = [
        ("xmlns:arrendamientoenfideicomiso", "http://www.sat.gob.mx/esquemas/retencionpago/1/arrendamientoenfideicomiso"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/esquemas/retencionpago/1/arrendamientoenfideicomiso http://www.sat.gob.mx/esquemas/retencionpago/1/arrendamientoenfideicomiso/arrendamientoenfideicomiso.xsd"),
        ("Version", "1.0"),
    ];
    spec = ARRENDAMIENTOENFIDEICOMISO_SPEC, attributes = &ARRENDAMIENTOENFIDEICOMISO_ATTRIBUTES, children = &[];
}

static ARRENDAMIENTOENFIDEICOMISO_ATTRIBUTES: [AttributeSpec; 8] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:anySimpleType",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido con valor prefijado que indica la versión del complemento de arrendamiento financiero",
    },
    AttributeSpec {
        name: "PagProvEfecPorFiduc",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("arrendamientoenfideicomiso:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el importe del pago efectuado por parte del fiduciario al arrendador de bienes en el periodo",
    },
    AttributeSpec {
        name: "RendimFideicom",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("arrendamientoenfideicomiso:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el importe de los rendimientos obtenidos en el periodo por el arrendamiento de bienes",
    },
    AttributeSpec {
        name: "DeduccCorresp",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("arrendamientoenfideicomiso:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el importe de las deducciones correspondientes al arrendamiento de los bienes durante el periodo",
    },
    AttributeSpec {
        name: "MontTotRet",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("arrendamientoenfideicomiso:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el monto total de la retención del arrendamiento de los bienes del periodo",
    },
    AttributeSpec {
        name: "MontResFiscDistFibras",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("arrendamientoenfideicomiso:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el monto del resultado fiscal distribuido por FIBRAS",
    },
    AttributeSpec {
        name: "MontOtrosConceptDistr",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("arrendamientoenfideicomiso:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el monto de otros conceptos distribuidos",
    },
    AttributeSpec {
        name: "DescrMontOtrosConceptDistr",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para describir los conceptos distribuidos cuando se señalen otros conceptos.",
    },
];

static ARRENDAMIENTOENFIDEICOMISO_SPEC: ElementSpec = ElementSpec {
    name: "arrendamientoenfideicomiso:Arrendamientoenfideicomiso",
    namespace: NAMESPACE,
    rust_type: "Arrendamientoenfideicomiso",
    documentation: "Complemento para expresar el arrendamiento de bienes de un periodo o ejercicio determinado (incluye FIBRAS).",
    attributes: &ARRENDAMIENTOENFIDEICOMISO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Arrendamientoenfideicomiso>,
};
