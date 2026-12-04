// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Enajenación de Acciones 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/esquemas/retencionpago/1/enajenaciondeacciones/enajenaciondeacciones.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/esquemas/retencionpago/1/enajenaciondeacciones` |
//! | Prefijo | `enajenaciondeacciones` |
//! | Esquema XSD | <http://www.sat.gob.mx/esquemas/retencionpago/1/enajenaciondeacciones/enajenaciondeacciones.xsd> |
//! | Uso | Complemento del comprobante de retenciones (`retenciones:Complemento`) |
//! | Elemento raíz | [`EnajenaciondeAcciones`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::define_element;
use crate::elements::spec::{AttributeSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec};

/// Espacio de nombres XML de Enajenación de Acciones 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/esquemas/retencionpago/1/enajenaciondeacciones";
/// Prefijo canónico del SAT para Enajenación de Acciones 1.0.
pub const PREFIX: &str = "enajenaciondeacciones";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/esquemas/retencionpago/1/enajenaciondeacciones/enajenaciondeacciones.xsd";

/// Metadatos del esquema de Enajenación de Acciones 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "enajenaciondeacciones10",
    title: "Enajenación de Acciones 1.0",
    kind: SchemaKind::ComplementoRetenciones,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&ENAJENACIONDE_ACCIONES_SPEC],
};

define_element! {
    /// Nodo `enajenaciondeacciones:EnajenaciondeAcciones` (Enajenación de Acciones 1.0).
    ///
    /// Complemento para expresar la enajenación de acciones u operaciones de valores (incluye ganancia o pérdida).
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:enajenaciondeacciones="http://www.sat.gob.mx/esquemas/retencionpago/1/enajenaciondeacciones"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/esquemas/retencionpago/1/enajenaciondeacciones http://www.sat.gob.mx/esquemas/retencionpago/1/enajenaciondeacciones/enajenaciondeacciones.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:anySimpleType` | Atributo requerido con valor prefijado que indica la versión del complemento de la enajenación de acciones u operaciones de valores |
    /// | `ContratoIntermediacion` | requerido | `xs:string`; longitud de 1 a 300 | Atributo requerido para expresar la descripción del contrato de intermediación |
    /// | `Ganancia` | requerido | `enajenaciondeacciones:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar la ganancia obtenida por la enajenación de acciones u operación de valores |
    /// | `Perdida` | requerido | `enajenaciondeacciones:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar la pérdida en el contrato de intermediación |
    pub struct EnajenaciondeAcciones = "enajenaciondeacciones:EnajenaciondeAcciones";
    fixed = [
        ("xmlns:enajenaciondeacciones", "http://www.sat.gob.mx/esquemas/retencionpago/1/enajenaciondeacciones"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/esquemas/retencionpago/1/enajenaciondeacciones http://www.sat.gob.mx/esquemas/retencionpago/1/enajenaciondeacciones/enajenaciondeacciones.xsd"),
        ("Version", "1.0"),
    ];
    spec = ENAJENACIONDE_ACCIONES_SPEC, attributes = &ENAJENACIONDE_ACCIONES_ATTRIBUTES, children = &[];
}

static ENAJENACIONDE_ACCIONES_ATTRIBUTES: [AttributeSpec; 4] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:anySimpleType",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido con valor prefijado que indica la versión del complemento de la enajenación de acciones u operaciones de valores",
    },
    AttributeSpec {
        name: "ContratoIntermediacion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(300),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la descripción del contrato de intermediación",
    },
    AttributeSpec {
        name: "Ganancia",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("enajenaciondeacciones:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la ganancia obtenida por la enajenación de acciones u operación de valores",
    },
    AttributeSpec {
        name: "Perdida",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("enajenaciondeacciones:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la pérdida en el contrato de intermediación",
    },
];

static ENAJENACIONDE_ACCIONES_SPEC: ElementSpec = ElementSpec {
    name: "enajenaciondeacciones:EnajenaciondeAcciones",
    namespace: NAMESPACE,
    rust_type: "EnajenaciondeAcciones",
    documentation: "Complemento para expresar la enajenación de acciones u operaciones de valores (incluye ganancia o pérdida).",
    attributes: &ENAJENACIONDE_ACCIONES_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<EnajenaciondeAcciones>,
};
