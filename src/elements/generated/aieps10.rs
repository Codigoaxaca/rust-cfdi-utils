// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Acreditamiento del IEPS 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/acreditamiento/AcreditamientoIEPS10.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/acreditamiento` |
//! | Prefijo | `aieps` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/acreditamiento/AcreditamientoIEPS10.xsd> |
//! | Uso | Complemento de concepto (`cfdi:ComplementoConcepto`) |
//! | Elemento raíz | [`AcreditamientoIEPS`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::define_element;
use crate::elements::spec::{AttributeSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec};

/// Espacio de nombres XML de Acreditamiento del IEPS 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/acreditamiento";
/// Prefijo canónico del SAT para Acreditamiento del IEPS 1.0.
pub const PREFIX: &str = "aieps";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/sitio_internet/cfd/acreditamiento/AcreditamientoIEPS10.xsd";

/// Metadatos del esquema de Acreditamiento del IEPS 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "aieps10",
    title: "Acreditamiento del IEPS 1.0",
    kind: SchemaKind::ComplementoConcepto,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&ACREDITAMIENTO_IEPS_SPEC],
};

define_element! {
    /// Nodo `aieps:acreditamientoIEPS` (Acreditamiento del IEPS 1.0).
    ///
    /// Nodo requerido para expresar los detalles de la descripción del concepto para efectos de poder determinar el monto del estímulo aplicable.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:aieps="http://www.sat.gob.mx/acreditamiento"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/acreditamiento http://www.sat.gob.mx/sitio_internet/cfd/acreditamiento/AcreditamientoIEPS10.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:string` | Atributo requerido que indica la versión del complemento concepto. |
    /// | `TAR` | requerido | `aieps:c_TAR` (`xs:string`); longitud 3; 78 valores posibles | Atributo requerido para expresar la clave de la Terminal de Almacenamiento y Reparto (CVE TAR), conforme al catálogo publicado en la página de Internet del SAT, mismo que servirá para identificar la cuota por litro conforme a las tablas que publique la Secretaría de Hacienda y Crédito Público para determinar el monto del estímulo fiscal. |
    pub struct AcreditamientoIEPS = "aieps:acreditamientoIEPS";
    fixed = [
        ("xmlns:aieps", "http://www.sat.gob.mx/acreditamiento"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/acreditamiento http://www.sat.gob.mx/sitio_internet/cfd/acreditamiento/AcreditamientoIEPS10.xsd"),
        ("Version", "1.0"),
    ];
    spec = ACREDITAMIENTO_IEPS_SPEC, attributes = &ACREDITAMIENTO_IEPS_ATTRIBUTES, children = &[];
}

static ACREDITAMIENTO_IEPS_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que indica la versión del complemento concepto.",
    },
    AttributeSpec {
        name: "TAR",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("aieps:c_TAR"),
            base: "xs:string",
            enumeration: &[
                "617", "619", "624", "652", "654", "655", "656", "658", "659", "660", "661", "667",
                "693", "602", "603", "604", "605", "606", "607", "608", "609", "611", "612", "613",
                "614", "615", "620", "621", "622", "623", "625", "657", "664", "665", "666", "669",
                "695", "696", "697", "699", "627", "628", "629", "630", "631", "632", "633", "636",
                "637", "638", "639", "640", "641", "644", "645", "646", "647", "648", "649", "650",
                "663", "668", "672", "673", "674", "675", "676", "677", "678", "681", "682", "683",
                "684", "685", "688", "689", "690", "698",
            ],
            length: Some(3),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave de la Terminal de Almacenamiento y Reparto (CVE TAR), conforme al catálogo publicado en la página de Internet del SAT, mismo que servirá para identificar la cuota por litro conforme a las tablas que publique la Secretaría de Hacienda y Crédito Público para determinar el monto del estímulo fiscal.",
    },
];

static ACREDITAMIENTO_IEPS_SPEC: ElementSpec = ElementSpec {
    name: "aieps:acreditamientoIEPS",
    namespace: NAMESPACE,
    rust_type: "AcreditamientoIEPS",
    documentation: "Nodo requerido para expresar los detalles de la descripción del concepto para efectos de poder determinar el monto del estímulo aplicable.",
    attributes: &ACREDITAMIENTO_IEPS_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<AcreditamientoIEPS>,
};
