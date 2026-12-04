// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Pago en Especie 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/pagoenespecie/pagoenespecie.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/pagoenespecie` |
//! | Prefijo | `pagoenespecie` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/pagoenespecie/pagoenespecie.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`PagoEnEspecie`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::define_element;
use crate::elements::spec::{AttributeSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec};

/// Espacio de nombres XML de Pago en Especie 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/pagoenespecie";
/// Prefijo canónico del SAT para Pago en Especie 1.0.
pub const PREFIX: &str = "pagoenespecie";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/sitio_internet/cfd/pagoenespecie/pagoenespecie.xsd";

/// Metadatos del esquema de Pago en Especie 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "pagoenespecie10",
    title: "Pago en Especie 1.0",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&PAGO_EN_ESPECIE_SPEC],
};

define_element! {
    /// Nodo `pagoenespecie:PagoEnEspecie` (Pago en Especie 1.0).
    ///
    /// Complemento para la expedición de comprobantes fiscales por la donación en la facilidad fiscal de Pago en Especie
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:pagoenespecie="http://www.sat.gob.mx/pagoenespecie"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/pagoenespecie http://www.sat.gob.mx/sitio_internet/cfd/pagoenespecie/pagoenespecie.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:string` | Atributo requerido para la expresión de la versión del complemento |
    /// | `CvePIC` | requerido | `xs:string`; longitud 25; patrón `[A-ZÑ&]{3}[0-9]{2}[0-1][0-9][0-3][0-9][A-Z0-9]?[A-Z0-9]?[0-9A-Z]-(18\|19\|20)\d\d(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])-[0-9]{3}` | Clave de inscripción al Padrón de Instituciones Culturales adheridas al Programa de Pago en Especie |
    /// | `FolioSolDon` | requerido | `xs:string`; longitud 11; patrón `PE-[0-9]{2}-[0-9]{5}` | Número de folio de la solicitud de donación |
    /// | `PzaArtNombre` | requerido | `xs:string`; longitud mínima 1 | Nombre de la pieza de arte |
    /// | `PzaArtTecn` | requerido | `xs:string`; longitud mínima 1 | Técnica de producción de la pieza de arte |
    /// | `PzaArtAProd` | requerido | `xs:string`; patrón `[0-9]{4}` | Año de producción de la pieza de arte |
    /// | `PzaArtDim` | requerido | `xs:string`; longitud mínima 1 | Dimensiones de la pieza de arte |
    pub struct PagoEnEspecie = "pagoenespecie:PagoEnEspecie";
    fixed = [
        ("xmlns:pagoenespecie", "http://www.sat.gob.mx/pagoenespecie"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/pagoenespecie http://www.sat.gob.mx/sitio_internet/cfd/pagoenespecie/pagoenespecie.xsd"),
        ("Version", "1.0"),
    ];
    spec = PAGO_EN_ESPECIE_SPEC, attributes = &PAGO_EN_ESPECIE_ATTRIBUTES, children = &[];
}

static PAGO_EN_ESPECIE_ATTRIBUTES: [AttributeSpec; 7] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la expresión de la versión del complemento",
    },
    AttributeSpec {
        name: "CvePIC",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &[
                "[A-ZÑ&]{3}[0-9]{2}[0-1][0-9][0-3][0-9][A-Z0-9]?[A-Z0-9]?[0-9A-Z]-(18|19|20)\\d\\d(0[1-9]|1[012])(0[1-9]|[12][0-9]|3[01])-[0-9]{3}",
            ],
            length: Some(25),
            ..ValueSpec::DEFAULT
        },
        documentation: "Clave de inscripción al Padrón de Instituciones Culturales adheridas al Programa de Pago en Especie",
    },
    AttributeSpec {
        name: "FolioSolDon",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["PE-[0-9]{2}-[0-9]{5}"],
            length: Some(11),
            ..ValueSpec::DEFAULT
        },
        documentation: "Número de folio de la solicitud de donación",
    },
    AttributeSpec {
        name: "PzaArtNombre",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            ..ValueSpec::DEFAULT
        },
        documentation: "Nombre de la pieza de arte",
    },
    AttributeSpec {
        name: "PzaArtTecn",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            ..ValueSpec::DEFAULT
        },
        documentation: "Técnica de producción de la pieza de arte",
    },
    AttributeSpec {
        name: "PzaArtAProd",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[0-9]{4}"],
            ..ValueSpec::DEFAULT
        },
        documentation: "Año de producción de la pieza de arte",
    },
    AttributeSpec {
        name: "PzaArtDim",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            ..ValueSpec::DEFAULT
        },
        documentation: "Dimensiones de la pieza de arte",
    },
];

static PAGO_EN_ESPECIE_SPEC: ElementSpec = ElementSpec {
    name: "pagoenespecie:PagoEnEspecie",
    namespace: NAMESPACE,
    rust_type: "PagoEnEspecie",
    documentation: "Complemento para la expedición de comprobantes fiscales por la donación en la facilidad fiscal de Pago en Especie",
    attributes: &PAGO_EN_ESPECIE_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<PagoEnEspecie>,
};
