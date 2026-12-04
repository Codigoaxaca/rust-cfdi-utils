// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Servicios Parciales de Construcción 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/servicioparcialconstruccion/servicioparcialconstruccion.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/servicioparcialconstruccion` |
//! | Prefijo | `servicioparcial` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/servicioparcialconstruccion/servicioparcialconstruccion.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`ParcialesConstruccion`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Servicios Parciales de Construcción 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/servicioparcialconstruccion";
/// Prefijo canónico del SAT para Servicios Parciales de Construcción 1.0.
pub const PREFIX: &str = "servicioparcial";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/sitio_internet/cfd/servicioparcialconstruccion/servicioparcialconstruccion.xsd";

/// Metadatos del esquema de Servicios Parciales de Construcción 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "servicioparcial10",
    title: "Servicios Parciales de Construcción 1.0",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&PARCIALES_CONSTRUCCION_SPEC],
};

define_element! {
    /// Nodo `servicioparcial:parcialesconstruccion` (Servicios Parciales de Construcción 1.0).
    ///
    /// Complemento para incorporar información de servicios parciales de construcción de inmuebles destinados a casa habitación.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:servicioparcial="http://www.sat.gob.mx/servicioparcialconstruccion"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/servicioparcialconstruccion http://www.sat.gob.mx/sitio_internet/cfd/servicioparcialconstruccion/servicioparcialconstruccion.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:string` | Atributo requerido que indica la versión del complemento. |
    /// | `NumPerLicoAut` | requerido | `xs:string`; longitud de 1 a 40 | Atributo requerido para expresar el número de permiso, licencia o autorización de construcción proporcionado por el prestatario de los servicios parciales de construcción. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `servicioparcial:Inmueble` | requerido | [`Inmueble`] |
    pub struct ParcialesConstruccion = "servicioparcial:parcialesconstruccion";
    order = [
        "servicioparcial:Inmueble",
    ];
    fixed = [
        ("xmlns:servicioparcial", "http://www.sat.gob.mx/servicioparcialconstruccion"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/servicioparcialconstruccion http://www.sat.gob.mx/sitio_internet/cfd/servicioparcialconstruccion/servicioparcialconstruccion.xsd"),
        ("Version", "1.0"),
    ];
    spec = PARCIALES_CONSTRUCCION_SPEC, attributes = &PARCIALES_CONSTRUCCION_ATTRIBUTES, children = &PARCIALES_CONSTRUCCION_CHILDREN;
}

impl ParcialesConstruccion {
    /// Nodo hijo `servicioparcial:Inmueble` (requerido), si existe.
    ///
    /// Nodo requerido para expresar la información del inmueble en el que se proporcionan los servicios parciales de construcción.
    pub fn inmueble(&self) -> Option<&Inmueble> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `servicioparcial:Inmueble`, creándolo si no existe.
    pub fn inmueble_mut(&mut self) -> &mut Inmueble {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `servicioparcial:Inmueble`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar la información del inmueble en el que se proporcionan los servicios parciales de construcción.
    pub fn add_inmueble(&mut self, attributes: impl IntoAttributes) -> &mut Inmueble {
        ElementChildren::single_child_with(self, attributes)
    }
}

static PARCIALES_CONSTRUCCION_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que indica la versión del complemento.",
    },
    AttributeSpec {
        name: "NumPerLicoAut",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(40),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el número de permiso, licencia o autorización de construcción proporcionado por el prestatario de los servicios parciales de construcción.",
    },
];

static PARCIALES_CONSTRUCCION_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "servicioparcial:Inmueble",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &INMUEBLE_SPEC,
}];

static PARCIALES_CONSTRUCCION_SPEC: ElementSpec = ElementSpec {
    name: "servicioparcial:parcialesconstruccion",
    namespace: NAMESPACE,
    rust_type: "ParcialesConstruccion",
    documentation: "Complemento para incorporar información de servicios parciales de construcción de inmuebles destinados a casa habitación.",
    attributes: &PARCIALES_CONSTRUCCION_ATTRIBUTES,
    children: &PARCIALES_CONSTRUCCION_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ParcialesConstruccion>,
};

define_element! {
    /// Nodo `servicioparcial:Inmueble` (Servicios Parciales de Construcción 1.0).
    ///
    /// Nodo requerido para expresar la información del inmueble en el que se proporcionan los servicios parciales de construcción.
    ///
    /// Se usa dentro de: [`ParcialesConstruccion`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Calle` | requerido | `xs:string`; longitud de 1 a 150 | Este atributo requerido sirve para precisar la avenida, calle, camino o carretera del inmueble |
    /// | `NoExterior` | opcional | `xs:string`; longitud de 1 a 55 | Este atributo opcional sirve para expresar el número particular en donde se da la ubicación del inmueble en una calle dada. |
    /// | `NoInterior` | opcional | `xs:string`; longitud de 1 a 30 | Este atributo opcional sirve para expresar información adicional para especificar la ubicación cuando calle y número exterior (noExterior) no resulten suficientes para determinar la ubicación precisa del inmueble. |
    /// | `Colonia` | opcional | `xs:string`; longitud de 1 a 100 | Este atributo opcional sirve para precisar la colonia en donde se da la ubicación del inmueble cuando se desea ser más específico en casos de ubicaciones urbanas. |
    /// | `Localidad` | opcional | `xs:string`; longitud de 1 a 100 | Atributo opcional que sirve para precisar la ciudad o población donde se da la ubicación del inmueble. |
    /// | `Referencia` | opcional | `xs:string`; longitud de 1 a 100 | Atributo opcional para expresar una referencia adicional de ubicación del inmueble. |
    /// | `Municipio` | requerido | `xs:string`; longitud de 1 a 100 | Atributo requerido que sirve para precisar el municipio o delegación (en el caso del Distrito Federal) en donde se da la ubicación del inmueble. |
    /// | `Estado` | requerido | `servicioparcial:t_EntidadFederativa` (`xs:string`); longitud 2; 32 valores posibles | Entidad Federativa donde se ubica el inmueble conforme al catálogo publicado en el portal del SAT en Internet. |
    /// | `CodigoPostal` | requerido | `xs:string`; patrón `[0-9]{5}` | Atributo requerido que sirve para asentar el código postal en donde se da la ubicación del inmueble. |
    pub struct Inmueble = "servicioparcial:Inmueble";
    spec = INMUEBLE_SPEC, attributes = &INMUEBLE_ATTRIBUTES, children = &[];
}

static INMUEBLE_ATTRIBUTES: [AttributeSpec; 9] = [
    AttributeSpec {
        name: "Calle",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(150),
            ..ValueSpec::DEFAULT
        },
        documentation: "Este atributo requerido sirve para precisar la avenida, calle, camino o carretera del inmueble",
    },
    AttributeSpec {
        name: "NoExterior",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(55),
            ..ValueSpec::DEFAULT
        },
        documentation: "Este atributo opcional sirve para expresar el número particular en donde se da la ubicación del inmueble en una calle dada.",
    },
    AttributeSpec {
        name: "NoInterior",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(30),
            ..ValueSpec::DEFAULT
        },
        documentation: "Este atributo opcional sirve para expresar información adicional para especificar la ubicación cuando calle y número exterior (noExterior) no resulten suficientes para determinar la ubicación precisa del inmueble.",
    },
    AttributeSpec {
        name: "Colonia",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(100),
            ..ValueSpec::DEFAULT
        },
        documentation: "Este atributo opcional sirve para precisar la colonia en donde se da la ubicación del inmueble cuando se desea ser más específico en casos de ubicaciones urbanas.",
    },
    AttributeSpec {
        name: "Localidad",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(100),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que sirve para precisar la ciudad o población donde se da la ubicación del inmueble.",
    },
    AttributeSpec {
        name: "Referencia",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(100),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar una referencia adicional de ubicación del inmueble.",
    },
    AttributeSpec {
        name: "Municipio",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(100),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que sirve para precisar el municipio o delegación (en el caso del Distrito Federal) en donde se da la ubicación del inmueble.",
    },
    AttributeSpec {
        name: "Estado",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("servicioparcial:t_EntidadFederativa"),
            base: "xs:string",
            enumeration: &[
                "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12", "13", "14",
                "15", "16", "17", "18", "19", "20", "21", "22", "23", "24", "25", "26", "27", "28",
                "29", "30", "31", "32",
            ],
            length: Some(2),
            ..ValueSpec::DEFAULT
        },
        documentation: "Entidad Federativa donde se ubica el inmueble conforme al catálogo publicado en el portal del SAT en Internet.",
    },
    AttributeSpec {
        name: "CodigoPostal",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[0-9]{5}"],
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que sirve para asentar el código postal en donde se da la ubicación del inmueble.",
    },
];

static INMUEBLE_SPEC: ElementSpec = ElementSpec {
    name: "servicioparcial:Inmueble",
    namespace: NAMESPACE,
    rust_type: "Inmueble",
    documentation: "Nodo requerido para expresar la información del inmueble en el que se proporcionan los servicios parciales de construcción.",
    attributes: &INMUEBLE_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Inmueble>,
};
