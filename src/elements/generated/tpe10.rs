// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Turista Pasajero Extranjero 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/TuristaPasajeroExtranjero/TuristaPasajeroExtranjero.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/TuristaPasajeroExtranjero` |
//! | Prefijo | `tpe` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/TuristaPasajeroExtranjero/TuristaPasajeroExtranjero.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`TuristaPasajeroExtranjero`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Turista Pasajero Extranjero 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/TuristaPasajeroExtranjero";
/// Prefijo canónico del SAT para Turista Pasajero Extranjero 1.0.
pub const PREFIX: &str = "tpe";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/sitio_internet/cfd/TuristaPasajeroExtranjero/TuristaPasajeroExtranjero.xsd";

/// Metadatos del esquema de Turista Pasajero Extranjero 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "tpe10",
    title: "Turista Pasajero Extranjero 1.0",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&TURISTA_PASAJERO_EXTRANJERO_SPEC],
};

define_element! {
    /// Nodo `tpe:TuristaPasajeroExtranjero` (Turista Pasajero Extranjero 1.0).
    ///
    /// Complemento opcional al Comprobante Fiscal Digital (CFD) y Comprobante Fiscal Digital a través de Internet (CFDI) para el manejo de datos de TuristaPasajeroExtranjero.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:tpe="http://www.sat.gob.mx/TuristaPasajeroExtranjero"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/TuristaPasajeroExtranjero http://www.sat.gob.mx/sitio_internet/cfd/TuristaPasajeroExtranjero/TuristaPasajeroExtranjero.xsd"`
    /// - `version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `version` | requerido, fijo `1.0` | `xs:string` | Versión del complemento para TuristaPasajeroExtranjero. |
    /// | `fechadeTransito` | requerido | `xs:dateTime` | Atributo requerido para expresar la fecha y hora del Arribo o Salida del medio de transporte utilizado. Se expresa en la forma aaaa-mm-ddThh:mm:ss, de acuerdo con la especificación ISO 8601. |
    /// | `tipoTransito` | requerido | `xs:string`; valores: `Arribo`, `Salida` | Atributo requerido para incorporar la operación realizada: Arribo ó Salida. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `tpe:datosTransito` | requerido | [`DatosTransito`] |
    pub struct TuristaPasajeroExtranjero = "tpe:TuristaPasajeroExtranjero";
    order = [
        "tpe:datosTransito",
    ];
    fixed = [
        ("xmlns:tpe", "http://www.sat.gob.mx/TuristaPasajeroExtranjero"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/TuristaPasajeroExtranjero http://www.sat.gob.mx/sitio_internet/cfd/TuristaPasajeroExtranjero/TuristaPasajeroExtranjero.xsd"),
        ("version", "1.0"),
    ];
    spec = TURISTA_PASAJERO_EXTRANJERO_SPEC, attributes = &TURISTA_PASAJERO_EXTRANJERO_ATTRIBUTES, children = &TURISTA_PASAJERO_EXTRANJERO_CHILDREN;
}

impl TuristaPasajeroExtranjero {
    /// Nodo hijo `tpe:datosTransito` (requerido), si existe.
    ///
    /// Elemento requerido para expresar la información de la operación realizada
    pub fn datos_transito(&self) -> Option<&DatosTransito> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `tpe:datosTransito`, creándolo si no existe.
    pub fn datos_transito_mut(&mut self) -> &mut DatosTransito {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `tpe:datosTransito`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Elemento requerido para expresar la información de la operación realizada
    pub fn add_datos_transito(&mut self, attributes: impl IntoAttributes) -> &mut DatosTransito {
        ElementChildren::single_child_with(self, attributes)
    }
}

static TURISTA_PASAJERO_EXTRANJERO_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            ..ValueSpec::DEFAULT
        },
        documentation: "Versión del complemento para TuristaPasajeroExtranjero.",
    },
    AttributeSpec {
        name: "fechadeTransito",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:dateTime",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la fecha y hora del Arribo o Salida del medio de transporte utilizado. Se expresa en la forma aaaa-mm-ddThh:mm:ss, de acuerdo con la especificación ISO 8601.",
    },
    AttributeSpec {
        name: "tipoTransito",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["Arribo", "Salida"],
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para incorporar la operación realizada: Arribo ó Salida.",
    },
];

static TURISTA_PASAJERO_EXTRANJERO_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "tpe:datosTransito",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &DATOS_TRANSITO_SPEC,
}];

static TURISTA_PASAJERO_EXTRANJERO_SPEC: ElementSpec = ElementSpec {
    name: "tpe:TuristaPasajeroExtranjero",
    namespace: NAMESPACE,
    rust_type: "TuristaPasajeroExtranjero",
    documentation: "Complemento opcional al Comprobante Fiscal Digital (CFD) y Comprobante Fiscal Digital a través de Internet (CFDI) para el manejo de datos de TuristaPasajeroExtranjero.",
    attributes: &TURISTA_PASAJERO_EXTRANJERO_ATTRIBUTES,
    children: &TURISTA_PASAJERO_EXTRANJERO_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<TuristaPasajeroExtranjero>,
};

define_element! {
    /// Nodo `tpe:datosTransito` (Turista Pasajero Extranjero 1.0).
    ///
    /// Elemento requerido para expresar la información de la operación realizada
    ///
    /// Se usa dentro de: [`TuristaPasajeroExtranjero`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Via` | requerido | `xs:string`; valores: `Aérea`, `Marítima`, `Terrestre` | Atributo requerido para expresar si es vía “Aérea”, “Marítima” o "Terrestre" |
    /// | `TipoId` | requerido | `xs:string`; longitud mínima 1 | Atributo requerido para la expresión del número de pasaporte. |
    /// | `NumeroId` | requerido | `xs:string`; longitud mínima 1 | Atributo requerido para expresar el número de identificación (pasaporte, visa, etc.) |
    /// | `Nacionalidad` | requerido | `xs:string`; longitud mínima 1 | Atributo requerido para expresar la nacionalidad del turista. |
    /// | `EmpresaTransporte` | requerido | `xs:string` | Atributo requerido para señalar la empresa de transporte que lo ingresa a territorio nacional o lo traslada de salida. |
    /// | `IdTransporte` | opcional | `xs:string` | Atributo opcional para expresar el identificador del medio de transporte usado, ejemplo: número de vuelo. |
    pub struct DatosTransito = "tpe:datosTransito";
    spec = DATOS_TRANSITO_SPEC, attributes = &DATOS_TRANSITO_ATTRIBUTES, children = &[];
}

static DATOS_TRANSITO_ATTRIBUTES: [AttributeSpec; 6] = [
    AttributeSpec {
        name: "Via",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["Aérea", "Marítima", "Terrestre"],
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar si es vía “Aérea”, “Marítima” o \"Terrestre\"",
    },
    AttributeSpec {
        name: "TipoId",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la expresión del número de pasaporte.",
    },
    AttributeSpec {
        name: "NumeroId",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el número de identificación (pasaporte, visa, etc.)",
    },
    AttributeSpec {
        name: "Nacionalidad",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la nacionalidad del turista.",
    },
    AttributeSpec {
        name: "EmpresaTransporte",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar la empresa de transporte que lo ingresa a territorio nacional o lo traslada de salida.",
    },
    AttributeSpec {
        name: "IdTransporte",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el identificador del medio de transporte usado, ejemplo: número de vuelo.",
    },
];

static DATOS_TRANSITO_SPEC: ElementSpec = ElementSpec {
    name: "tpe:datosTransito",
    namespace: NAMESPACE,
    rust_type: "DatosTransito",
    documentation: "Elemento requerido para expresar la información de la operación realizada",
    attributes: &DATOS_TRANSITO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DatosTransito>,
};
