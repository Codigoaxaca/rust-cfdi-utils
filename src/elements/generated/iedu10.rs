// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Instituciones Educativas Privadas 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/iedu/iedu.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/iedu` |
//! | Prefijo | `iedu` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/iedu/iedu.xsd> |
//! | Uso | Complemento de concepto (`cfdi:ComplementoConcepto`) |
//! | Elemento raíz | [`InstEducativas`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::define_element;
use crate::elements::spec::{AttributeSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec};

/// Espacio de nombres XML de Instituciones Educativas Privadas 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/iedu";
/// Prefijo canónico del SAT para Instituciones Educativas Privadas 1.0.
pub const PREFIX: &str = "iedu";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/sitio_internet/cfd/iedu/iedu.xsd";

/// Metadatos del esquema de Instituciones Educativas Privadas 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "iedu10",
    title: "Instituciones Educativas Privadas 1.0",
    kind: SchemaKind::ComplementoConcepto,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&INST_EDUCATIVAS_SPEC],
};

define_element! {
    /// Nodo `iedu:instEducativas` (Instituciones Educativas Privadas 1.0).
    ///
    /// Complemento concepto para la expedición de comprobantes fiscales por parte de Instituciones Educativas Privadas, para los efectos del artículo primero y cuarto del decreto por el que se otorga un estímulo fiscal a las personas físicas en relación con los pagos por servicios educativos
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:iedu="http://www.sat.gob.mx/iedu"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/iedu http://www.sat.gob.mx/sitio_internet/cfd/iedu/iedu.xsd"`
    /// - `version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `version` | requerido, fijo `1.0` | `xs:string` | Atributo requerido con valor prefijado a 1.0 que indica la versión del estándar bajo el que se encuentra expresado el complemento concepto al comprobante. |
    /// | `nombreAlumno` | requerido | `xs:string` | Atributo requerido para indicar el nombre del Alumno |
    /// | `CURP` | requerido | `iedu:tCURP` (`xs:string`); longitud 18; patrón `[A-Z][A,E,I,O,U,X][A-Z]{2}[0-9]{2}[0-1][0-9][0-3][0-9][M,H,X][A-Z]{2}[B,C,D,F,G,H,J,K,L,M,N,Ñ,P,Q,R,S,T,V,W,X,Y,Z]{3}[0-9,A-Z][0-9]` | Atributo requerido para indicar la CURP del alumno de la institución educativa |
    /// | `nivelEducativo` | requerido | `xs:string`; valores: `Preescolar`, `Primaria`, `Secundaria`, `Profesional técnico`, `Bachillerato o su equivalente` | Atributo requerido para indicar el nivel educativo que cursa el alumno |
    /// | `autRVOE` | requerido | `xs:string`; longitud mínima 1 | Atributo requerido para especificar la clave del centro de trabajo o el reconocimiento de validez oficial de estudios en los términos de la Ley General de Educación que tenga la institución educativa privada donde se realiza el pago. |
    /// | `rfcPago` | opcional | `iedu:tRFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z,Ñ,&]{3,4}[0-9]{2}[0-1][0-9][0-3][0-9][A-Z,0-9]?[A-Z,0-9]?[0-9,A-Z]?` | Atributo opcional para indicar el RFC de quien realiza el pago cuando sea diferente a quien recibe el servicio |
    pub struct InstEducativas = "iedu:instEducativas";
    fixed = [
        ("xmlns:iedu", "http://www.sat.gob.mx/iedu"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/iedu http://www.sat.gob.mx/sitio_internet/cfd/iedu/iedu.xsd"),
        ("version", "1.0"),
    ];
    spec = INST_EDUCATIVAS_SPEC, attributes = &INST_EDUCATIVAS_ATTRIBUTES, children = &[];
}

static INST_EDUCATIVAS_ATTRIBUTES: [AttributeSpec; 6] = [
    AttributeSpec {
        name: "version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido con valor prefijado a 1.0 que indica la versión del estándar bajo el que se encuentra expresado el complemento concepto al comprobante.",
    },
    AttributeSpec {
        name: "nombreAlumno",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para indicar el nombre del Alumno",
    },
    AttributeSpec {
        name: "CURP",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("iedu:tCURP"),
            base: "xs:string",
            patterns: &[
                "[A-Z][A,E,I,O,U,X][A-Z]{2}[0-9]{2}[0-1][0-9][0-3][0-9][M,H,X][A-Z]{2}[B,C,D,F,G,H,J,K,L,M,N,Ñ,P,Q,R,S,T,V,W,X,Y,Z]{3}[0-9,A-Z][0-9]",
            ],
            length: Some(18),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para indicar la CURP del alumno de la institución educativa",
    },
    AttributeSpec {
        name: "nivelEducativo",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &[
                "Preescolar",
                "Primaria",
                "Secundaria",
                "Profesional técnico",
                "Bachillerato o su equivalente",
            ],
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para indicar el nivel educativo que cursa el alumno",
    },
    AttributeSpec {
        name: "autRVOE",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para especificar la clave del centro de trabajo o el reconocimiento de validez oficial de estudios en los términos de la Ley General de Educación que tenga la institución educativa privada donde se realiza el pago.",
    },
    AttributeSpec {
        name: "rfcPago",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("iedu:tRFC"),
            base: "xs:string",
            patterns: &["[A-Z,Ñ,&]{3,4}[0-9]{2}[0-1][0-9][0-3][0-9][A-Z,0-9]?[A-Z,0-9]?[0-9,A-Z]?"],
            min_length: Some(12),
            max_length: Some(13),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para indicar el RFC de quien realiza el pago cuando sea diferente a quien recibe el servicio",
    },
];

static INST_EDUCATIVAS_SPEC: ElementSpec = ElementSpec {
    name: "iedu:instEducativas",
    namespace: NAMESPACE,
    rust_type: "InstEducativas",
    documentation: "Complemento concepto para la expedición de comprobantes fiscales por parte de Instituciones Educativas Privadas, para los efectos del artículo primero y cuarto del decreto por el que se otorga un estímulo fiscal a las personas físicas en relación con los pagos por servicios educativos",
    attributes: &INST_EDUCATIVAS_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<InstEducativas>,
};
