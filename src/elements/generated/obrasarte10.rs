// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Obras de Arte Plásticas y Antigüedades 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/arteantiguedades/obrasarteantiguedades.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/arteantiguedades` |
//! | Prefijo | `obrasarte` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/arteantiguedades/obrasarteantiguedades.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`Obrasarteantiguedades`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::define_element;
use crate::elements::spec::{AttributeSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec};

/// Espacio de nombres XML de Obras de Arte Plásticas y Antigüedades 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/arteantiguedades";
/// Prefijo canónico del SAT para Obras de Arte Plásticas y Antigüedades 1.0.
pub const PREFIX: &str = "obrasarte";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/sitio_internet/cfd/arteantiguedades/obrasarteantiguedades.xsd";

/// Metadatos del esquema de Obras de Arte Plásticas y Antigüedades 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "obrasarte10",
    title: "Obras de Arte Plásticas y Antigüedades 1.0",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&OBRASARTEANTIGUEDADES_SPEC],
};

define_element! {
    /// Nodo `obrasarte:obrasarteantiguedades` (Obras de Arte Plásticas y Antigüedades 1.0).
    ///
    /// Complemento al Comprobante Fiscal Digital por Internet (CFDI) para el manejo de la enajenación de obras de artes plásticas y antigüedades.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:obrasarte="http://www.sat.gob.mx/arteantiguedades"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/arteantiguedades http://www.sat.gob.mx/sitio_internet/cfd/arteantiguedades/obrasarteantiguedades.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:string` | Atributo requerido para la expresión de la versión del complemento. |
    /// | `TipoBien` | requerido | `obrasarte:c_TipoBien` (`xs:string`); longitud 2; valores: `01`, `02`, `03`, `04` | Atributo requerido para expresar el tipo de bien enajenado de conformidad con el Catálogo publicado en el portal del SAT en Internet. |
    /// | `OtrosTipoBien` | opcional | `xs:string`; longitud de 1 a 255 | Atributo opcional que sólo debe incluirse en caso de haber elegido “Otros” en el atributo TipoBien. |
    /// | `TituloAdquirido` | requerido | `obrasarte:c_Tituloadquirido` (`xs:string`); longitud 2; valores: `01`, `02`, `03`, `04`, `05` | Atributo requerido para expresar el titulo o forma por el que se adquirió la obra de arte plástica o antigüedades de conformidad con el Catálogo publicado en el portal del SAT en Internet. |
    /// | `OtrosTituloAdquirido` | opcional | `xs:string`; longitud de 1 a 255 | Atributo opcional que sólo debe incluirse en caso de haber elegido “Otros” en el atributo TituloAdquirido. |
    /// | `Subtotal` | opcional | `obrasarte:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo opcional para expresar el monto o valor original de adquisición, en su caso. |
    /// | `IVA` | opcional | `obrasarte:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo opcional para expresar el IVA del monto o valor original de adquisición, en su caso. |
    /// | `FechaAdquisicion` | requerido | `xs:date` | Atributo requerido que indica la fecha en que se adquirió originalmente la obra de arte plástica o antigüedades. |
    /// | `CaracterísticasDeObraoPieza` | requerido | `obrasarte:c_CaracterísticasDeObraoPieza` (`xs:string`); longitud 2; valores: `01`, `02`, `03`, `04`, `05`, `06`, `07` | Atributo requerido para expresar las características de la obra o pieza de arte plástica o antigüedades de conformidad con el Catálogo publicado en el portal del SAT en Internet. |
    pub struct Obrasarteantiguedades = "obrasarte:obrasarteantiguedades";
    fixed = [
        ("xmlns:obrasarte", "http://www.sat.gob.mx/arteantiguedades"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/arteantiguedades http://www.sat.gob.mx/sitio_internet/cfd/arteantiguedades/obrasarteantiguedades.xsd"),
        ("Version", "1.0"),
    ];
    spec = OBRASARTEANTIGUEDADES_SPEC, attributes = &OBRASARTEANTIGUEDADES_ATTRIBUTES, children = &[];
}

static OBRASARTEANTIGUEDADES_ATTRIBUTES: [AttributeSpec; 9] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la expresión de la versión del complemento.",
    },
    AttributeSpec {
        name: "TipoBien",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("obrasarte:c_TipoBien"),
            base: "xs:string",
            enumeration: &["01", "02", "03", "04"],
            length: Some(2),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el tipo de bien enajenado de conformidad con el Catálogo publicado en el portal del SAT en Internet.",
    },
    AttributeSpec {
        name: "OtrosTipoBien",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(255),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que sólo debe incluirse en caso de haber elegido “Otros” en el atributo TipoBien.",
    },
    AttributeSpec {
        name: "TituloAdquirido",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("obrasarte:c_Tituloadquirido"),
            base: "xs:string",
            enumeration: &["01", "02", "03", "04", "05"],
            length: Some(2),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el titulo o forma por el que se adquirió la obra de arte plástica o antigüedades de conformidad con el Catálogo publicado en el portal del SAT en Internet.",
    },
    AttributeSpec {
        name: "OtrosTituloAdquirido",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(255),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que sólo debe incluirse en caso de haber elegido “Otros” en el atributo TituloAdquirido.",
    },
    AttributeSpec {
        name: "Subtotal",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("obrasarte:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el monto o valor original de adquisición, en su caso.",
    },
    AttributeSpec {
        name: "IVA",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("obrasarte:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el IVA del monto o valor original de adquisición, en su caso.",
    },
    AttributeSpec {
        name: "FechaAdquisicion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:date",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que indica la fecha en que se adquirió originalmente la obra de arte plástica o antigüedades.",
    },
    AttributeSpec {
        name: "CaracterísticasDeObraoPieza",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("obrasarte:c_CaracterísticasDeObraoPieza"),
            base: "xs:string",
            enumeration: &["01", "02", "03", "04", "05", "06", "07"],
            length: Some(2),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar las características de la obra o pieza de arte plástica o antigüedades de conformidad con el Catálogo publicado en el portal del SAT en Internet.",
    },
];

static OBRASARTEANTIGUEDADES_SPEC: ElementSpec = ElementSpec {
    name: "obrasarte:obrasarteantiguedades",
    namespace: NAMESPACE,
    rust_type: "Obrasarteantiguedades",
    documentation: "Complemento al Comprobante Fiscal Digital por Internet (CFDI) para el manejo de la enajenación de obras de artes plásticas y antigüedades.",
    attributes: &OBRASARTEANTIGUEDADES_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Obrasarteantiguedades>,
};
