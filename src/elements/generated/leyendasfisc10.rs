// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Leyendas Fiscales 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/leyendasFiscales/leyendasFisc.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/leyendasFiscales` |
//! | Prefijo | `leyendasFisc` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/leyendasFiscales/leyendasFisc.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`LeyendasFiscales`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Leyendas Fiscales 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/leyendasFiscales";
/// Prefijo canónico del SAT para Leyendas Fiscales 1.0.
pub const PREFIX: &str = "leyendasFisc";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/sitio_internet/cfd/leyendasFiscales/leyendasFisc.xsd";

/// Metadatos del esquema de Leyendas Fiscales 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "leyendasfisc10",
    title: "Leyendas Fiscales 1.0",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&LEYENDAS_FISCALES_SPEC],
};

define_element! {
    /// Nodo `leyendasFisc:LeyendasFiscales` (Leyendas Fiscales 1.0).
    ///
    /// Nodo opcional para incluir leyendas previstas en disposiciones fiscales, distintas a las contenidas en el estándar de Comprobante Fiscal Digital (CFD) o Comprobante Fiscal Digital a través de Internet (CFDI).
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:leyendasFisc="http://www.sat.gob.mx/leyendasFiscales"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/leyendasFiscales http://www.sat.gob.mx/sitio_internet/cfd/leyendasFiscales/leyendasFisc.xsd"`
    /// - `version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `version` | requerido, fijo `1.0` | `xs:string` | Atributo requerido para expresar la versión del complemento de Leyendas Fiscales |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `leyendasFisc:Leyenda` | 1 o más | [`Leyenda`] |
    pub struct LeyendasFiscales = "leyendasFisc:LeyendasFiscales";
    order = [
        "leyendasFisc:Leyenda",
    ];
    fixed = [
        ("xmlns:leyendasFisc", "http://www.sat.gob.mx/leyendasFiscales"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/leyendasFiscales http://www.sat.gob.mx/sitio_internet/cfd/leyendasFiscales/leyendasFisc.xsd"),
        ("version", "1.0"),
    ];
    spec = LEYENDAS_FISCALES_SPEC, attributes = &LEYENDAS_FISCALES_ATTRIBUTES, children = &LEYENDAS_FISCALES_CHILDREN;
}

impl LeyendasFiscales {
    /// Agrega un nuevo nodo hijo `leyendasFisc:Leyenda` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo para expresar la(s) leyenda(s) fiscal(es) que apliquen al comprobante
    pub fn add_leyenda(&mut self, attributes: impl IntoAttributes) -> &mut Leyenda {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `leyendasFisc:Leyenda`, uno por cada conjunto de atributos.
    pub fn multi_leyenda<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_leyenda(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `leyendasFisc:Leyenda`.
    pub fn iter_leyenda(&self) -> impl Iterator<Item = &Leyenda> {
        self.node().elements::<Leyenda>()
    }
}

static LEYENDAS_FISCALES_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "version",
    required: true,
    fixed: Some("1.0"),
    default: None,
    value: ValueSpec {
        base: "xs:string",
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo requerido para expresar la versión del complemento de Leyendas Fiscales",
}];

static LEYENDAS_FISCALES_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "leyendasFisc:Leyenda",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &LEYENDA_SPEC,
}];

static LEYENDAS_FISCALES_SPEC: ElementSpec = ElementSpec {
    name: "leyendasFisc:LeyendasFiscales",
    namespace: NAMESPACE,
    rust_type: "LeyendasFiscales",
    documentation: "Nodo opcional para incluir leyendas previstas en disposiciones fiscales, distintas a las contenidas en el estándar de Comprobante Fiscal Digital (CFD) o Comprobante Fiscal Digital a través de Internet (CFDI).",
    attributes: &LEYENDAS_FISCALES_ATTRIBUTES,
    children: &LEYENDAS_FISCALES_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<LeyendasFiscales>,
};

define_element! {
    /// Nodo `leyendasFisc:Leyenda` (Leyendas Fiscales 1.0).
    ///
    /// Nodo para expresar la(s) leyenda(s) fiscal(es) que apliquen al comprobante
    ///
    /// Se usa dentro de: [`LeyendasFiscales`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `disposicionFiscal` | opcional | `xs:string`; longitud mínima 1 | Atributo opcional para especificar la Ley, Resolución o Disposición fiscal que regula la leyenda, deberá expresarse en siglas de mayúsculas y sin puntuación (p. ej: ISR) |
    /// | `norma` | opcional | `xs:string`; longitud mínima 1 | Atributo opcional para especificar el número de Artículo o en su caso Regla que regula la obligación de la leyenda |
    /// | `textoLeyenda` | requerido | `xs:string`; longitud mínima 1 | Atributo requerido para especificar la leyenda fiscal |
    pub struct Leyenda = "leyendasFisc:Leyenda";
    spec = LEYENDA_SPEC, attributes = &LEYENDA_ATTRIBUTES, children = &[];
}

static LEYENDA_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "disposicionFiscal",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para especificar la Ley, Resolución o Disposición fiscal que regula la leyenda, deberá expresarse en siglas de mayúsculas y sin puntuación (p. ej: ISR)",
    },
    AttributeSpec {
        name: "norma",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para especificar el número de Artículo o en su caso Regla que regula la obligación de la leyenda",
    },
    AttributeSpec {
        name: "textoLeyenda",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para especificar la leyenda fiscal",
    },
];

static LEYENDA_SPEC: ElementSpec = ElementSpec {
    name: "leyendasFisc:Leyenda",
    namespace: NAMESPACE,
    rust_type: "Leyenda",
    documentation: "Nodo para expresar la(s) leyenda(s) fiscal(es) que apliquen al comprobante",
    attributes: &LEYENDA_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Leyenda>,
};
