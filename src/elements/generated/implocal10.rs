// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Impuestos Locales 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/implocal/implocal.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/implocal` |
//! | Prefijo | `implocal` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/implocal/implocal.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`ImpuestosLocales`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Impuestos Locales 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/implocal";
/// Prefijo canónico del SAT para Impuestos Locales 1.0.
pub const PREFIX: &str = "implocal";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/sitio_internet/cfd/implocal/implocal.xsd";

/// Metadatos del esquema de Impuestos Locales 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "implocal10",
    title: "Impuestos Locales 1.0",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&IMPUESTOS_LOCALES_SPEC],
};

define_element! {
    /// Nodo `implocal:ImpuestosLocales` (Impuestos Locales 1.0).
    ///
    /// Complemento al Comprobante Fiscal Digital para Impuestos Locales
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:implocal="http://www.sat.gob.mx/implocal"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/implocal http://www.sat.gob.mx/sitio_internet/cfd/implocal/implocal.xsd"`
    /// - `version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `version` | requerido, fijo `1.0` | `xs:anySimpleType` | Atributo requerido para expresar la versión del complemento |
    /// | `TotaldeRetenciones` | requerido | `xs:decimal`; hasta 2 decimales | Atributo requerido para expresar la suma total de Retenciones aplicables |
    /// | `TotaldeTraslados` | requerido | `xs:decimal`; hasta 2 decimales | Atributo requerido para expresar la suma total de traslados aplicables |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `implocal:RetencionesLocales` | 0 o más | [`RetencionesLocales`] |
    /// | `implocal:TrasladosLocales` | 0 o más | [`TrasladosLocales`] |
    pub struct ImpuestosLocales = "implocal:ImpuestosLocales";
    order = [
        "implocal:RetencionesLocales",
        "implocal:TrasladosLocales",
    ];
    fixed = [
        ("xmlns:implocal", "http://www.sat.gob.mx/implocal"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/implocal http://www.sat.gob.mx/sitio_internet/cfd/implocal/implocal.xsd"),
        ("version", "1.0"),
    ];
    spec = IMPUESTOS_LOCALES_SPEC, attributes = &IMPUESTOS_LOCALES_ATTRIBUTES, children = &IMPUESTOS_LOCALES_CHILDREN;
}

impl ImpuestosLocales {
    /// Agrega un nuevo nodo hijo `implocal:RetencionesLocales` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para la expresión de los impuestos locales retenidos
    pub fn add_retenciones_locales(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut RetencionesLocales {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `implocal:RetencionesLocales`, uno por cada conjunto de atributos.
    pub fn multi_retenciones_locales<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_retenciones_locales(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `implocal:RetencionesLocales`.
    pub fn iter_retenciones_locales(&self) -> impl Iterator<Item = &RetencionesLocales> {
        self.node().elements::<RetencionesLocales>()
    }

    /// Agrega un nuevo nodo hijo `implocal:TrasladosLocales` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para la expresión de los impuestos locales trasladados
    pub fn add_traslados_locales(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut TrasladosLocales {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `implocal:TrasladosLocales`, uno por cada conjunto de atributos.
    pub fn multi_traslados_locales<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_traslados_locales(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `implocal:TrasladosLocales`.
    pub fn iter_traslados_locales(&self) -> impl Iterator<Item = &TrasladosLocales> {
        self.node().elements::<TrasladosLocales>()
    }
}

static IMPUESTOS_LOCALES_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:anySimpleType",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la versión del complemento",
    },
    AttributeSpec {
        name: "TotaldeRetenciones",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(2),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la suma total de Retenciones aplicables",
    },
    AttributeSpec {
        name: "TotaldeTraslados",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(2),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la suma total de traslados aplicables",
    },
];

static IMPUESTOS_LOCALES_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "implocal:RetencionesLocales",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &RETENCIONES_LOCALES_SPEC,
    },
    ChildSpec {
        name: "implocal:TrasladosLocales",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &TRASLADOS_LOCALES_SPEC,
    },
];

static IMPUESTOS_LOCALES_SPEC: ElementSpec = ElementSpec {
    name: "implocal:ImpuestosLocales",
    namespace: NAMESPACE,
    rust_type: "ImpuestosLocales",
    documentation: "Complemento al Comprobante Fiscal Digital para Impuestos Locales",
    attributes: &IMPUESTOS_LOCALES_ATTRIBUTES,
    children: &IMPUESTOS_LOCALES_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ImpuestosLocales>,
};

define_element! {
    /// Nodo `implocal:RetencionesLocales` (Impuestos Locales 1.0).
    ///
    /// Nodo opcional para la expresión de los impuestos locales retenidos
    ///
    /// Se usa dentro de: [`ImpuestosLocales`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `ImpLocRetenido` | requerido | `xs:string` | Nombre del impuesto local retenido |
    /// | `TasadeRetencion` | requerido | `xs:decimal`; hasta 2 decimales | Porcentaje de retención del impuesto local |
    /// | `Importe` | requerido | `xs:decimal`; hasta 2 decimales | Monto del impuesto local retenido |
    pub struct RetencionesLocales = "implocal:RetencionesLocales";
    spec = RETENCIONES_LOCALES_SPEC, attributes = &RETENCIONES_LOCALES_ATTRIBUTES, children = &[];
}

static RETENCIONES_LOCALES_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "ImpLocRetenido",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            ..ValueSpec::DEFAULT
        },
        documentation: "Nombre del impuesto local retenido",
    },
    AttributeSpec {
        name: "TasadeRetencion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(2),
            ..ValueSpec::DEFAULT
        },
        documentation: "Porcentaje de retención del impuesto local",
    },
    AttributeSpec {
        name: "Importe",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(2),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Monto del impuesto local retenido",
    },
];

static RETENCIONES_LOCALES_SPEC: ElementSpec = ElementSpec {
    name: "implocal:RetencionesLocales",
    namespace: NAMESPACE,
    rust_type: "RetencionesLocales",
    documentation: "Nodo opcional para la expresión de los impuestos locales retenidos",
    attributes: &RETENCIONES_LOCALES_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<RetencionesLocales>,
};

define_element! {
    /// Nodo `implocal:TrasladosLocales` (Impuestos Locales 1.0).
    ///
    /// Nodo opcional para la expresión de los impuestos locales trasladados
    ///
    /// Se usa dentro de: [`ImpuestosLocales`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `ImpLocTrasladado` | requerido | `xs:string` | Nombre del impuesto local trasladado |
    /// | `TasadeTraslado` | requerido | `xs:decimal`; hasta 2 decimales | Porcentaje de traslado del impuesto local |
    /// | `Importe` | requerido | `xs:decimal`; hasta 2 decimales | Monto del impuesto local trasladado |
    pub struct TrasladosLocales = "implocal:TrasladosLocales";
    spec = TRASLADOS_LOCALES_SPEC, attributes = &TRASLADOS_LOCALES_ATTRIBUTES, children = &[];
}

static TRASLADOS_LOCALES_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "ImpLocTrasladado",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            ..ValueSpec::DEFAULT
        },
        documentation: "Nombre del impuesto local trasladado",
    },
    AttributeSpec {
        name: "TasadeTraslado",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(2),
            ..ValueSpec::DEFAULT
        },
        documentation: "Porcentaje de traslado del impuesto local",
    },
    AttributeSpec {
        name: "Importe",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(2),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Monto del impuesto local trasladado",
    },
];

static TRASLADOS_LOCALES_SPEC: ElementSpec = ElementSpec {
    name: "implocal:TrasladosLocales",
    namespace: NAMESPACE,
    rust_type: "TrasladosLocales",
    documentation: "Nodo opcional para la expresión de los impuestos locales trasladados",
    attributes: &TRASLADOS_LOCALES_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<TrasladosLocales>,
};
