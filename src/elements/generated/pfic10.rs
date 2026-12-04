// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Persona Física Integrante de Coordinado 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/pfic/pfic.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/pfic` |
//! | Prefijo | `pfic` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/pfic/pfic.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`PFintegranteCoordinado`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::define_element;
use crate::elements::spec::{AttributeSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec};

/// Espacio de nombres XML de Persona Física Integrante de Coordinado 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/pfic";
/// Prefijo canónico del SAT para Persona Física Integrante de Coordinado 1.0.
pub const PREFIX: &str = "pfic";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/sitio_internet/cfd/pfic/pfic.xsd";

/// Metadatos del esquema de Persona Física Integrante de Coordinado 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "pfic10",
    title: "Persona Física Integrante de Coordinado 1.0",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&P_FINTEGRANTE_COORDINADO_SPEC],
};

define_element! {
    /// Nodo `pfic:PFintegranteCoordinado` (Persona Física Integrante de Coordinado 1.0).
    ///
    /// Este complemento permite incorporar a un Comprobante Fiscal Digital (CFD) o a un Comprobante Fiscal Digital a través de Internet (CFDI) los datos de identificación del vehículo que corresponda a personas físicas integrantes de coordinados, que opten por pagar el impuesto individualmente de conformidad con lo establecido por el artículo 83, séptimo párrafo de la Ley del Impuesto sobre la Renta.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:pfic="http://www.sat.gob.mx/pfic"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/pfic http://www.sat.gob.mx/sitio_internet/cfd/pfic/pfic.xsd"`
    /// - `version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `version` | requerido, fijo `1.0` | `xs:anySimpleType` | Atributo requerido con valor prefijado a 1.0 que indica la versión del estándar bajo el que se encuentra expresado el complemento. |
    /// | `ClaveVehicular` | requerido | `xs:string`; longitud mínima 1 | Atributo requerido para precisar Clave vehicular que corresponda a la versión del vehículo enajenado. |
    /// | `Placa` | requerido | `xs:string`; longitud mínima 1 | Atributo requerido para señalar la placa o número de folio del permiso del vehículo que corresponda. |
    /// | `RFCPF` | opcional | `pfic:t_RFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z,Ñ,&]{3,4}[0-9]{2}[0-1][0-9][0-3][0-9][A-Z,0-9]?[A-Z,0-9]?[0-9,A-Z]?` | Atributo opcional para precisar el RFC de la persona física integrante de coordinados, que opte por pagar el impuesto individualmente. |
    pub struct PFintegranteCoordinado = "pfic:PFintegranteCoordinado";
    fixed = [
        ("xmlns:pfic", "http://www.sat.gob.mx/pfic"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/pfic http://www.sat.gob.mx/sitio_internet/cfd/pfic/pfic.xsd"),
        ("version", "1.0"),
    ];
    spec = P_FINTEGRANTE_COORDINADO_SPEC, attributes = &P_FINTEGRANTE_COORDINADO_ATTRIBUTES, children = &[];
}

static P_FINTEGRANTE_COORDINADO_ATTRIBUTES: [AttributeSpec; 4] = [
    AttributeSpec {
        name: "version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:anySimpleType",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido con valor prefijado a 1.0 que indica la versión del estándar bajo el que se encuentra expresado el complemento.",
    },
    AttributeSpec {
        name: "ClaveVehicular",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para precisar Clave vehicular que corresponda a la versión del vehículo enajenado.",
    },
    AttributeSpec {
        name: "Placa",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar la placa o número de folio del permiso del vehículo que corresponda.",
    },
    AttributeSpec {
        name: "RFCPF",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("pfic:t_RFC"),
            base: "xs:string",
            patterns: &["[A-Z,Ñ,&]{3,4}[0-9]{2}[0-1][0-9][0-3][0-9][A-Z,0-9]?[A-Z,0-9]?[0-9,A-Z]?"],
            min_length: Some(12),
            max_length: Some(13),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para precisar el RFC de la persona física integrante de coordinados, que opte por pagar el impuesto individualmente.",
    },
];

static P_FINTEGRANTE_COORDINADO_SPEC: ElementSpec = ElementSpec {
    name: "pfic:PFintegranteCoordinado",
    namespace: NAMESPACE,
    rust_type: "PFintegranteCoordinado",
    documentation: "Este complemento permite incorporar a un Comprobante Fiscal Digital (CFD) o a un Comprobante Fiscal Digital a través de Internet (CFDI) los datos de identificación del vehículo que corresponda a personas físicas integrantes de coordinados, que opten por pagar el impuesto individualmente de conformidad con lo establecido por el artículo 83, séptimo párrafo de la Ley del Impuesto sobre la Renta.",
    attributes: &P_FINTEGRANTE_COORDINADO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<PFintegranteCoordinado>,
};
