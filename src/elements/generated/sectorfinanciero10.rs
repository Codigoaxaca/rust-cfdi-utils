// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Sector Financiero 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/esquemas/retencionpago/1/sectorfinanciero/sectorfinanciero.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/esquemas/retencionpago/1/sectorfinanciero` |
//! | Prefijo | `sectorfinanciero` |
//! | Esquema XSD | <http://www.sat.gob.mx/esquemas/retencionpago/1/sectorfinanciero/sectorfinanciero.xsd> |
//! | Uso | Complemento del comprobante de retenciones (`retenciones:Complemento`) |
//! | Elemento raíz | [`SectorFinanciero`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::define_element;
use crate::elements::spec::{AttributeSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec};

/// Espacio de nombres XML de Sector Financiero 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/esquemas/retencionpago/1/sectorfinanciero";
/// Prefijo canónico del SAT para Sector Financiero 1.0.
pub const PREFIX: &str = "sectorfinanciero";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/esquemas/retencionpago/1/sectorfinanciero/sectorfinanciero.xsd";

/// Metadatos del esquema de Sector Financiero 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "sectorfinanciero10",
    title: "Sector Financiero 1.0",
    kind: SchemaKind::ComplementoRetenciones,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&SECTOR_FINANCIERO_SPEC],
};

define_element! {
    /// Nodo `sectorfinanciero:SectorFinanciero` (Sector Financiero 1.0).
    ///
    /// Complemento requerido para uso exclusivo de las entidades integrantes del sistema financiero que actúen en su carácter de fiduciarias
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:sectorfinanciero="http://www.sat.gob.mx/esquemas/retencionpago/1/sectorfinanciero"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/esquemas/retencionpago/1/sectorfinanciero http://www.sat.gob.mx/esquemas/retencionpago/1/sectorfinanciero/sectorfinanciero.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:anySimpleType` | Atributo requerido con valor prefijado que indica la versión del complemento sector financiero |
    /// | `IdFideicom` | requerido | `xs:string`; longitud de 1 a 20 | Atributo requerido para expresar el Identificador o Número del Fideicomiso |
    /// | `NomFideicom` | opcional | `xs:string`; longitud de 1 a 100 | Atributo opcional para expresar el Nombre del Fideicomiso |
    /// | `DescripFideicom` | requerido | `xs:string`; longitud de 1 a 300 | Atributo requerido para expresar el objeto o fin del Fideicomiso |
    pub struct SectorFinanciero = "sectorfinanciero:SectorFinanciero";
    fixed = [
        ("xmlns:sectorfinanciero", "http://www.sat.gob.mx/esquemas/retencionpago/1/sectorfinanciero"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/esquemas/retencionpago/1/sectorfinanciero http://www.sat.gob.mx/esquemas/retencionpago/1/sectorfinanciero/sectorfinanciero.xsd"),
        ("Version", "1.0"),
    ];
    spec = SECTOR_FINANCIERO_SPEC, attributes = &SECTOR_FINANCIERO_ATTRIBUTES, children = &[];
}

static SECTOR_FINANCIERO_ATTRIBUTES: [AttributeSpec; 4] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:anySimpleType",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido con valor prefijado que indica la versión del complemento sector financiero",
    },
    AttributeSpec {
        name: "IdFideicom",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(20),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el Identificador o Número del Fideicomiso",
    },
    AttributeSpec {
        name: "NomFideicom",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(100),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el Nombre del Fideicomiso",
    },
    AttributeSpec {
        name: "DescripFideicom",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(300),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el objeto o fin del Fideicomiso",
    },
];

static SECTOR_FINANCIERO_SPEC: ElementSpec = ElementSpec {
    name: "sectorfinanciero:SectorFinanciero",
    namespace: NAMESPACE,
    rust_type: "SectorFinanciero",
    documentation: "Complemento requerido para uso exclusivo de las entidades integrantes del sistema financiero que actúen en su carácter de fiduciarias",
    attributes: &SECTOR_FINANCIERO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<SectorFinanciero>,
};
