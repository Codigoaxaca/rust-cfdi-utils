// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Hidrocarburos y Petrolíferos 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/hidrocarburospetroliferos.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/hidrocarburospetroliferos` |
//! | Prefijo | `hidrocarburospetroliferos` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/hidrocarburospetroliferos.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`HidroYPetro`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::define_element;
use crate::elements::spec::{AttributeSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec};

/// Espacio de nombres XML de Hidrocarburos y Petrolíferos 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/hidrocarburospetroliferos";
/// Prefijo canónico del SAT para Hidrocarburos y Petrolíferos 1.0.
pub const PREFIX: &str = "hidrocarburospetroliferos";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/sitio_internet/cfd/hidrocarburospetroliferos.xsd";

/// Metadatos del esquema de Hidrocarburos y Petrolíferos 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "hidrocarburospetroliferos10",
    title: "Hidrocarburos y Petrolíferos 1.0",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&HIDRO_Y_PETRO_SPEC],
};

define_element! {
    /// Nodo `hidrocarburospetroliferos:HidroYPetro` (Hidrocarburos y Petrolíferos 1.0).
    ///
    /// Complemento concepto para incorporar al Comprobante Fiscal Digital por Internet (CFDI) la información sobre los permisos otorgados por la autoridad competente referentes a operaciones de hidrocarburos y petrolíferos.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:hidrocarburospetroliferos="http://www.sat.gob.mx/hidrocarburospetroliferos"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/hidrocarburospetroliferos http://www.sat.gob.mx/sitio_internet/cfd/hidrocarburospetroliferos.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:anySimpleType` | Atributo requerido con valor prefijado a 1.0 que indica la versión del complemento concepto para la facturación de Hidrocarburos y Petrolíferos. |
    /// | `TipoPermiso` | requerido | `catHidroYPetro:c_TipoPermiso` (catálogo) | Atributo requerido para registrar el tipo de permiso cuando éste haya sido otorgado por la autoridad competente. |
    /// | `NumeroPermiso` | requerido | `xs:string`; longitud de 15 a 35 | Atributo requerido para registrar el número de permiso otorgado por la autoridad competente, de acuerdo con la nomenclatura de la columna “Nomenclatura del número de permiso” del catálogo c\_TipoPermiso. |
    /// | `ClaveHYP` | requerido | `catHidroYPetro:c_ClaveHYP` (catálogo) | Atributo requerido para registrar la clave correspondiente a hidrocarburos y petrolíferos. |
    /// | `SubProductoHYP` | requerido | `catHidroYPetro:c_SubProductoHYP` (catálogo) | Atributo requerido para registrar el subtipo del hidrocarburo y petrolífero. |
    pub struct HidroYPetro = "hidrocarburospetroliferos:HidroYPetro";
    fixed = [
        ("xmlns:hidrocarburospetroliferos", "http://www.sat.gob.mx/hidrocarburospetroliferos"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/hidrocarburospetroliferos http://www.sat.gob.mx/sitio_internet/cfd/hidrocarburospetroliferos.xsd"),
        ("Version", "1.0"),
    ];
    spec = HIDRO_Y_PETRO_SPEC, attributes = &HIDRO_Y_PETRO_ATTRIBUTES, children = &[];
}

static HIDRO_Y_PETRO_ATTRIBUTES: [AttributeSpec; 5] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:anySimpleType",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido con valor prefijado a 1.0 que indica la versión del complemento concepto para la facturación de Hidrocarburos y Petrolíferos.",
    },
    AttributeSpec {
        name: "TipoPermiso",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catHidroYPetro:c_TipoPermiso"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el tipo de permiso cuando éste haya sido otorgado por la autoridad competente.",
    },
    AttributeSpec {
        name: "NumeroPermiso",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(15),
            max_length: Some(35),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el número de permiso otorgado por la autoridad competente, de acuerdo con la nomenclatura de la columna “Nomenclatura del número de permiso” del catálogo c_TipoPermiso.",
    },
    AttributeSpec {
        name: "ClaveHYP",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catHidroYPetro:c_ClaveHYP"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la clave correspondiente a hidrocarburos y petrolíferos.",
    },
    AttributeSpec {
        name: "SubProductoHYP",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catHidroYPetro:c_SubProductoHYP"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el subtipo del hidrocarburo y petrolífero.",
    },
];

static HIDRO_Y_PETRO_SPEC: ElementSpec = ElementSpec {
    name: "hidrocarburospetroliferos:HidroYPetro",
    namespace: NAMESPACE,
    rust_type: "HidroYPetro",
    documentation: "Complemento concepto para incorporar al Comprobante Fiscal Digital por Internet (CFDI) la información sobre los permisos otorgados por la autoridad competente referentes a operaciones de hidrocarburos y petrolíferos.",
    attributes: &HIDRO_Y_PETRO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<HidroYPetro>,
};
