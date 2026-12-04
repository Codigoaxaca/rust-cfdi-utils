// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Donatarias 1.1.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/donat/donat11.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/donat` |
//! | Prefijo | `donat` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/donat/donat11.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`Donatarias`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::define_element;
use crate::elements::spec::{AttributeSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec};

/// Espacio de nombres XML de Donatarias 1.1.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/donat";
/// Prefijo canónico del SAT para Donatarias 1.1.
pub const PREFIX: &str = "donat";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/sitio_internet/cfd/donat/donat11.xsd";

/// Metadatos del esquema de Donatarias 1.1.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "donat11",
    title: "Donatarias 1.1",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&DONATARIAS_SPEC],
};

define_element! {
    /// Nodo `donat:Donatarias` (Donatarias 1.1).
    ///
    /// Nodo opcional para incluir la información requerida por el Servicio de Administración Tributaria a las organizaciones civiles o fideicomisos autorizados para recibir donativos, que permite hacer deducibles los Comprobantes Fiscales Digitales (CFD) y Comprobantes Fiscales Digitales a través de Internet (CFDI) a los donantes.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:donat="http://www.sat.gob.mx/donat"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/donat http://www.sat.gob.mx/sitio_internet/cfd/donat/donat11.xsd"`
    /// - `version="1.1"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `version` | requerido, fijo `1.1` | `xs:string` | Atributo requerido para expresar la versión del complemento de donatarias |
    /// | `noAutorizacion` | requerido | `xs:string` | Atributo requerido para expresar el número del oficio en que se haya informado a la organización civil o fideicomiso, la procedencia de la autorización para recibir donativos deducibles, o su renovación correspondiente otorgada por el Servicio de Administración Tributaria. |
    /// | `fechaAutorizacion` | requerido | `xs:date` | Atributo requerido para expresar la fecha del oficio en que se haya informado a la organización civil o fideicomiso, la procedencia de la autorización para recibir donativos deducibles, o su renovación correspondiente otorgada por el Servicio de Administración Tributaria. |
    /// | `leyenda` | requerido | `xs:string` | Atributo requerido para señalar de manera expresa que el comprobante que se expide se deriva de un donativo. |
    pub struct Donatarias = "donat:Donatarias";
    fixed = [
        ("xmlns:donat", "http://www.sat.gob.mx/donat"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/donat http://www.sat.gob.mx/sitio_internet/cfd/donat/donat11.xsd"),
        ("version", "1.1"),
    ];
    spec = DONATARIAS_SPEC, attributes = &DONATARIAS_ATTRIBUTES, children = &[];
}

static DONATARIAS_ATTRIBUTES: [AttributeSpec; 4] = [
    AttributeSpec {
        name: "version",
        required: true,
        fixed: Some("1.1"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la versión del complemento de donatarias",
    },
    AttributeSpec {
        name: "noAutorizacion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el número del oficio en que se haya informado a la organización civil o fideicomiso, la procedencia de la autorización para recibir donativos deducibles, o su renovación correspondiente otorgada por el Servicio de Administración Tributaria.",
    },
    AttributeSpec {
        name: "fechaAutorizacion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:date",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la fecha del oficio en que se haya informado a la organización civil o fideicomiso, la procedencia de la autorización para recibir donativos deducibles, o su renovación correspondiente otorgada por el Servicio de Administración Tributaria.",
    },
    AttributeSpec {
        name: "leyenda",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar de manera expresa que el comprobante que se expide se deriva de un donativo.",
    },
];

static DONATARIAS_SPEC: ElementSpec = ElementSpec {
    name: "donat:Donatarias",
    namespace: NAMESPACE,
    rust_type: "Donatarias",
    documentation: "Nodo opcional para incluir la información requerida por el Servicio de Administración Tributaria a las organizaciones civiles o fideicomisos autorizados para recibir donativos, que permite hacer deducibles los Comprobantes Fiscales Digitales (CFD) y Comprobantes Fiscales Digitales a través de Internet (CFDI) a los donantes.",
    attributes: &DONATARIAS_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Donatarias>,
};
