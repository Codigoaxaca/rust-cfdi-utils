// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Aerolíneas 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/aerolineas/aerolineas.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/aerolineas` |
//! | Prefijo | `aerolineas` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/aerolineas/aerolineas.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`Aerolineas`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Aerolíneas 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/aerolineas";
/// Prefijo canónico del SAT para Aerolíneas 1.0.
pub const PREFIX: &str = "aerolineas";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/sitio_internet/cfd/aerolineas/aerolineas.xsd";

/// Metadatos del esquema de Aerolíneas 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "aerolineas10",
    title: "Aerolíneas 1.0",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&AEROLINEAS_SPEC],
};

define_element! {
    /// Nodo `aerolineas:Aerolineas` (Aerolíneas 1.0).
    ///
    /// Complemento al Comprobante Fiscal Digital a través de Internet (CFDI) para el manejo de datos de Aerolíneas para pasajeros.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:aerolineas="http://www.sat.gob.mx/aerolineas"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/aerolineas http://www.sat.gob.mx/sitio_internet/cfd/aerolineas/aerolineas.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:string` | Atributo requerido para la expresión de la versión del complemento |
    /// | `TUA` | requerido | `aerolineas:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para indicar el importe del TUA aplicable al boleto. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `aerolineas:OtrosCargos` | opcional | [`OtrosCargos`] |
    pub struct Aerolineas = "aerolineas:Aerolineas";
    order = [
        "aerolineas:OtrosCargos",
    ];
    fixed = [
        ("xmlns:aerolineas", "http://www.sat.gob.mx/aerolineas"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/aerolineas http://www.sat.gob.mx/sitio_internet/cfd/aerolineas/aerolineas.xsd"),
        ("Version", "1.0"),
    ];
    spec = AEROLINEAS_SPEC, attributes = &AEROLINEAS_ATTRIBUTES, children = &AEROLINEAS_CHILDREN;
}

impl Aerolineas {
    /// Nodo hijo `aerolineas:OtrosCargos` (opcional), si existe.
    ///
    /// Nodo opcional para expresar otros cargos aplicables
    pub fn otros_cargos(&self) -> Option<&OtrosCargos> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `aerolineas:OtrosCargos`, creándolo si no existe.
    pub fn otros_cargos_mut(&mut self) -> &mut OtrosCargos {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `aerolineas:OtrosCargos`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para expresar otros cargos aplicables
    pub fn add_otros_cargos(&mut self, attributes: impl IntoAttributes) -> &mut OtrosCargos {
        ElementChildren::single_child_with(self, attributes)
    }
}

static AEROLINEAS_ATTRIBUTES: [AttributeSpec; 2] = [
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
        name: "TUA",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("aerolineas:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para indicar el importe del TUA aplicable al boleto.",
    },
];

static AEROLINEAS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "aerolineas:OtrosCargos",
    min_occurs: 0,
    max_occurs: Some(1),
    choice: None,
    element: &OTROS_CARGOS_SPEC,
}];

static AEROLINEAS_SPEC: ElementSpec = ElementSpec {
    name: "aerolineas:Aerolineas",
    namespace: NAMESPACE,
    rust_type: "Aerolineas",
    documentation: "Complemento al Comprobante Fiscal Digital a través de Internet (CFDI) para el manejo de datos de Aerolíneas para pasajeros.",
    attributes: &AEROLINEAS_ATTRIBUTES,
    children: &AEROLINEAS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Aerolineas>,
};

define_element! {
    /// Nodo `aerolineas:OtrosCargos` (Aerolíneas 1.0).
    ///
    /// Nodo opcional para expresar otros cargos aplicables
    ///
    /// Se usa dentro de: [`Aerolineas`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TotalCargos` | requerido | `aerolineas:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el total de los cargos adicionales que se están aplicando. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `aerolineas:Cargo` | 1 o más | [`Cargo`] |
    pub struct OtrosCargos = "aerolineas:OtrosCargos";
    order = [
        "aerolineas:Cargo",
    ];
    spec = OTROS_CARGOS_SPEC, attributes = &OTROS_CARGOS_ATTRIBUTES, children = &OTROS_CARGOS_CHILDREN;
}

impl OtrosCargos {
    /// Agrega un nuevo nodo hijo `aerolineas:Cargo` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo para expresar la información detallada de un cargo.
    pub fn add_cargo(&mut self, attributes: impl IntoAttributes) -> &mut Cargo {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `aerolineas:Cargo`, uno por cada conjunto de atributos.
    pub fn multi_cargo<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_cargo(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `aerolineas:Cargo`.
    pub fn iter_cargo(&self) -> impl Iterator<Item = &Cargo> {
        self.node().elements::<Cargo>()
    }
}

static OTROS_CARGOS_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "TotalCargos",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        type_name: Some("aerolineas:t_Importe"),
        base: "xs:decimal",
        fraction_digits: Some(6),
        white_space: Some("collapse"),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo requerido para expresar el total de los cargos adicionales que se están aplicando.",
}];

static OTROS_CARGOS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "aerolineas:Cargo",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &CARGO_SPEC,
}];

static OTROS_CARGOS_SPEC: ElementSpec = ElementSpec {
    name: "aerolineas:OtrosCargos",
    namespace: NAMESPACE,
    rust_type: "OtrosCargos",
    documentation: "Nodo opcional para expresar otros cargos aplicables",
    attributes: &OTROS_CARGOS_ATTRIBUTES,
    children: &OTROS_CARGOS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<OtrosCargos>,
};

define_element! {
    /// Nodo `aerolineas:Cargo` (Aerolíneas 1.0).
    ///
    /// Nodo para expresar la información detallada de un cargo.
    ///
    /// Se usa dentro de: [`OtrosCargos`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `CodigoCargo` | requerido | `xs:string`; longitud de 1 a 8 | Atributo requerido para indicar el código del cargo según el catálogo de la IATA. |
    /// | `Importe` | requerido | `aerolineas:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para representar el importe del cargo. |
    pub struct Cargo = "aerolineas:Cargo";
    spec = CARGO_SPEC, attributes = &CARGO_ATTRIBUTES, children = &[];
}

static CARGO_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "CodigoCargo",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(8),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para indicar el código del cargo según el catálogo de la IATA.",
    },
    AttributeSpec {
        name: "Importe",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("aerolineas:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para representar el importe del cargo.",
    },
];

static CARGO_SPEC: ElementSpec = ElementSpec {
    name: "aerolineas:Cargo",
    namespace: NAMESPACE,
    rust_type: "Cargo",
    documentation: "Nodo para expresar la información detallada de un cargo.",
    attributes: &CARGO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Cargo>,
};
