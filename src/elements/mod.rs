//! Elementos tipados del CFDI y sus complementos.
//!
//! Un *elemento* es un [`Node`] que conoce su nombre, sus atributos fijos
//! (namespace, `xsi:schemaLocation`, versión) y el orden en el que deben aparecer
//! sus hijos según el XSD del SAT. Además ofrece métodos de ayuda para agregar
//! sus hijos en el lugar correcto, por ejemplo `Comprobante::add_emisor`.
//!
//! Todo elemento se puede usar como un [`Node`] gracias a `Deref`/`DerefMut`.
//!
//! Los elementos de cada esquema del SAT se generan automáticamente a partir de los XSD
//! oficiales (`cargo run -p xtask -- elements`), por lo que su documentación incluye la
//! descripción de cada nodo, la tabla de sus atributos (uso, tipo y restricciones) y sus
//! hijos con su multiplicidad.
//!
//! # Ejemplo
//!
//! ```
//! use cfdiutils::attrs;
//! use cfdiutils::elements::{cfdi40, pagos20};
//!
//! let mut comprobante = cfdi40::Comprobante::new(attrs! {"Serie" => "A", "Folio" => "1"});
//! comprobante.add_receptor(attrs! {"Rfc" => "XAXX010101000"}); // el orden no importa
//! comprobante.add_emisor(attrs! {"RegimenFiscal" => "601"});
//! comprobante
//!     .add_concepto(attrs! {"ClaveProdServ" => "84111506"})
//!     .add_traslado(attrs! {"Impuesto" => "002"});
//! let pagos = comprobante.add_complemento(pagos20::Pagos::default());
//! pagos.add_pago(attrs! {"MonedaP" => "MXN"}).add_docto_relacionado(attrs! {});
//!
//! let names: Vec<&str> = comprobante.children().iter().map(|child| child.name()).collect();
//! assert_eq!(
//!     names,
//!     ["cfdi:Emisor", "cfdi:Receptor", "cfdi:Conceptos", "cfdi:Complemento"]
//! );
//! ```
//!
//! # Métodos generados
//!
//! Para cada hijo `X` de un elemento:
//!
//! - Hijo único: `x()` devuelve `Option<&X>`, `x_mut()` lo obtiene o crea y
//!   `add_x(atributos)` lo obtiene o crea y le agrega atributos.
//! - Hijo múltiple: `add_x(atributos)` agrega siempre uno nuevo, `multi_x(lista)` agrega
//!   varios e `iter_x()` itera sobre los existentes.
//! - Contenedores de cualquier elemento (`cfdi:Complemento`, `cfdi:ComplementoConcepto`,
//!   `cfdi:Addenda`): `add_x(elemento)` agrega el elemento dentro del contenedor (creándolo
//!   si no existe) y devuelve una referencia mutable al elemento agregado.
//! - Hijos con solo contenido de texto: `add_x(texto)`.
//!
//! Si el nombre del hijo coincide con un método existente (por ejemplo `name`), el método de
//! lectura se llama `get_x()`.
//!
//! # Metadatos
//!
//! Cada elemento implementa [`Element`] con su especificación ([`Element::SPEC`],
//! [`Element::ATTRIBUTES`], [`Element::CHILDREN`]) y cada módulo expone `SCHEMA`
//! ([`SchemaSpec`]). [`SCHEMAS`] reúne todos los esquemas y [`find_schema`] los busca por
//! espacio de nombres.
//!
//! # Módulos disponibles
//!
//! Los nombres de los módulos son el prefijo del SAT en minúsculas más la versión.
//!
#![doc = include_str!("generated/modules.md")]

use crate::nodes::{IntoAttributes, Node};

mod extra;
mod generated;
mod spec;

pub use generated::*;
pub use spec::{
    AttributeSpec, ChildSpec, ChoiceSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
    find_schema,
};

/// Tipo que envuelve un [`Node`] sin costo (el propio `Node` y todos los elementos).
///
/// Permite convertir referencias a `Node` en referencias al elemento tipado y viceversa.
pub trait NodeWrapper: Sized {
    /// Envuelve un nodo existente.
    fn from_node(node: Node) -> Self;
    /// Envuelve una referencia a un nodo.
    fn from_node_ref(node: &Node) -> &Self;
    /// Envuelve una referencia mutable a un nodo.
    fn from_node_mut(node: &mut Node) -> &mut Self;
    /// Devuelve el nodo envuelto.
    fn into_node(self) -> Node;
    /// Referencia al nodo envuelto.
    fn node(&self) -> &Node;
    /// Referencia mutable al nodo envuelto.
    fn node_mut(&mut self) -> &mut Node;
}

/// Elemento XML conocido: nombre, orden de hijos y atributos fijos.
pub trait Element: NodeWrapper + Default + 'static {
    /// Nombre del elemento, con prefijo (por ejemplo `cfdi:Concepto`).
    const NAME: &'static str;
    /// Orden en el que deben aparecer los hijos.
    const CHILDREN_ORDER: &'static [&'static str];
    /// Atributos que siempre lleva el elemento (namespace, ubicación del esquema, versión).
    const FIXED_ATTRIBUTES: &'static [(&'static str, &'static str)];
    /// Especificación completa tomada del XSD (`None` en elementos sin metadatos).
    const SPEC: Option<&'static ElementSpec> = None;
    /// Atributos definidos en el XSD, en orden.
    const ATTRIBUTES: &'static [AttributeSpec] = &[];
    /// Hijos definidos en el XSD, en orden y con su multiplicidad.
    const CHILDREN: &'static [ChildSpec] = &[];
}

impl NodeWrapper for Node {
    fn from_node(node: Node) -> Self {
        node
    }

    fn from_node_ref(node: &Node) -> &Self {
        node
    }

    fn from_node_mut(node: &mut Node) -> &mut Self {
        node
    }

    fn into_node(self) -> Node {
        self
    }

    fn node(&self) -> &Node {
        self
    }

    fn node_mut(&mut self) -> &mut Node {
        self
    }
}

/// Crea el nodo base de un elemento con sus atributos fijos y su orden de hijos.
#[doc(hidden)]
pub fn new_element_node(
    name: &'static str,
    order: &'static [&'static str],
    fixed: &'static [(&'static str, &'static str)],
) -> Node {
    let mut node = Node::with_attributes(name, fixed.iter().copied());
    if !order.is_empty() {
        node.set_children_order(order);
    }
    node
}

/// Crea un nodo vacío del elemento `E` (usado por [`ElementSpec::create`]).
#[doc(hidden)]
pub fn new_node<E: Element>() -> Node {
    E::default().into_node()
}

/// Asegura que un nodo (posiblemente importado de un XML) tenga el orden de hijos del elemento.
#[doc(hidden)]
pub fn ensure_children_order(node: &mut Node, order: &'static [&'static str]) {
    if node.children_order().is_none() && !order.is_empty() {
        node.set_children_order(order);
    }
}

/// Define un elemento tipado. Uso interno del crate (código generado y elementos escritos a mano).
///
/// ```ignore
/// define_element! {
///     /// Documentación.
///     pub struct Emisor = "cfdi:Emisor";
///     order = ["cfdi:A", "cfdi:B"];
///     fixed = [("xmlns:cfdi", "http://www.sat.gob.mx/cfd/4")];
///     spec = EMISOR_SPEC, attributes = &EMISOR_ATTRIBUTES, children = &[];
/// }
/// ```
#[allow(unused_macros)]
macro_rules! define_element {
    (
        $(#[$meta:meta])*
        $vis:vis struct $ty:ident = $name:literal;
        $(order = [$($order:literal),* $(,)?];)?
        $(fixed = [$(($fixed_name:literal, $fixed_value:literal)),* $(,)?];)?
        $(spec = $spec:ident, attributes = $attrs:expr, children = $children:expr;)?
    ) => {
        $(#[$meta])*
        #[derive(Clone, PartialEq, Eq, ::ref_cast::RefCast)]
        #[repr(transparent)]
        $vis struct $ty($crate::nodes::Node);

        impl $crate::elements::Element for $ty {
            const NAME: &'static str = $name;
            const CHILDREN_ORDER: &'static [&'static str] = &[$($($order),*)?];
            const FIXED_ATTRIBUTES: &'static [(&'static str, &'static str)] =
                &[$($(($fixed_name, $fixed_value)),*)?];
            $(
                const SPEC: ::std::option::Option<&'static $crate::elements::ElementSpec> =
                    ::std::option::Option::Some(&$spec);
                const ATTRIBUTES: &'static [$crate::elements::AttributeSpec] = $attrs;
                const CHILDREN: &'static [$crate::elements::ChildSpec] = $children;
            )?
        }

        impl $ty {
            /// Crea el elemento con los atributos indicados (además de sus atributos fijos).
            pub fn new(attributes: impl $crate::nodes::IntoAttributes) -> Self {
                let mut element = <Self as ::std::default::Default>::default();
                element.0.add_attributes(attributes);
                element
            }

            /// Agrega o reemplaza atributos (un valor `None` elimina el atributo).
            pub fn add_attributes(&mut self, attributes: impl $crate::nodes::IntoAttributes) -> &mut Self {
                self.0.add_attributes(attributes);
                self
            }

            /// Establece un atributo (un valor `None` lo elimina).
            pub fn set_attribute(
                &mut self,
                name: impl ::std::convert::Into<::std::string::String>,
                value: impl $crate::nodes::IntoAttributeValue,
            ) -> &mut Self {
                self.0.set_attribute(name, value);
                self
            }

            /// Nodo genérico subyacente.
            pub fn as_node(&self) -> &$crate::nodes::Node {
                &self.0
            }

            /// Nodo genérico subyacente (mutable).
            pub fn as_node_mut(&mut self) -> &mut $crate::nodes::Node {
                &mut self.0
            }
        }

        impl ::std::default::Default for $ty {
            fn default() -> Self {
                use $crate::elements::Element as _;
                Self($crate::elements::new_element_node(
                    Self::NAME,
                    Self::CHILDREN_ORDER,
                    Self::FIXED_ATTRIBUTES,
                ))
            }
        }

        impl $crate::elements::NodeWrapper for $ty {
            fn from_node(mut node: $crate::nodes::Node) -> Self {
                use $crate::elements::Element as _;
                $crate::elements::ensure_children_order(&mut node, Self::CHILDREN_ORDER);
                Self(node)
            }

            fn from_node_ref(node: &$crate::nodes::Node) -> &Self {
                <Self as ::ref_cast::RefCast>::ref_cast(node)
            }

            fn from_node_mut(node: &mut $crate::nodes::Node) -> &mut Self {
                use $crate::elements::Element as _;
                $crate::elements::ensure_children_order(node, Self::CHILDREN_ORDER);
                <Self as ::ref_cast::RefCast>::ref_cast_mut(node)
            }

            fn into_node(self) -> $crate::nodes::Node {
                self.0
            }

            fn node(&self) -> &$crate::nodes::Node {
                &self.0
            }

            fn node_mut(&mut self) -> &mut $crate::nodes::Node {
                &mut self.0
            }
        }

        impl ::std::ops::Deref for $ty {
            type Target = $crate::nodes::Node;

            fn deref(&self) -> &$crate::nodes::Node {
                &self.0
            }
        }

        impl ::std::ops::DerefMut for $ty {
            fn deref_mut(&mut self) -> &mut $crate::nodes::Node {
                &mut self.0
            }
        }

        impl ::std::convert::From<$ty> for $crate::nodes::Node {
            fn from(element: $ty) -> Self {
                element.0
            }
        }

        impl ::std::fmt::Debug for $ty {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                f.debug_tuple(stringify!($ty)).field(&self.0).finish()
            }
        }

        impl ::std::fmt::Display for $ty {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                ::std::fmt::Display::fmt(&self.0, f)
            }
        }
    };
}

#[allow(unused_imports)]
pub(crate) use define_element;

/// Métodos de ayuda para los hijos de un elemento. Uso interno del código generado.
#[doc(hidden)]
pub trait ElementChildren {
    /// Primer hijo `E`, si existe.
    fn child<E: Element>(&self) -> Option<&E>;
    /// Primer hijo `E`, creándolo si no existe.
    fn child_mut<E: Element>(&mut self) -> &mut E;
    /// Primer hijo `E` (creándolo si no existe) con atributos agregados.
    fn single_child_with<E: Element>(&mut self, attributes: impl IntoAttributes) -> &mut E;
    /// Agrega un nuevo hijo `E` con atributos.
    fn new_child_with<E: Element>(&mut self, attributes: impl IntoAttributes) -> &mut E;
}

impl<T: NodeWrapper> ElementChildren for T {
    fn child<E: Element>(&self) -> Option<&E> {
        self.node().find_element::<E>()
    }

    fn child_mut<E: Element>(&mut self) -> &mut E {
        self.node_mut().get_or_add_element::<E>()
    }

    fn single_child_with<E: Element>(&mut self, attributes: impl IntoAttributes) -> &mut E {
        let child = self.node_mut().get_or_add_element::<E>();
        child.node_mut().add_attributes(attributes);
        child
    }

    fn new_child_with<E: Element>(&mut self, attributes: impl IntoAttributes) -> &mut E {
        let mut element = E::default();
        element.node_mut().add_attributes(attributes);
        self.node_mut().add_element(element)
    }
}

/// Ejemplos de `docs/crear/elementos.md` verificados como pruebas de documentación.
#[cfg(doctest)]
#[doc = include_str!("../../docs/crear/elementos.md")]
struct DocsElementos;

/// Ejemplos de `docs/crear/complementos.md` verificados como pruebas de documentación.
#[cfg(doctest)]
#[doc = include_str!("../../docs/crear/complementos.md")]
struct DocsComplementos;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attrs;

    define_element! {
        /// Elemento de prueba.
        pub struct Padre = "t:Padre";
        order = ["t:A", "t:B"];
        fixed = [("xmlns:t", "urn:t"), ("Version", "1.0")];
    }

    define_element! {
        /// Elemento de prueba.
        pub struct A = "t:A";
    }

    define_element! {
        /// Elemento de prueba.
        pub struct B = "t:B";
    }

    impl Padre {
        fn add_a(&mut self, attributes: impl IntoAttributes) -> &mut A {
            self.single_child_with(attributes)
        }

        fn add_b(&mut self, attributes: impl IntoAttributes) -> &mut B {
            self.new_child_with(attributes)
        }
    }

    #[test]
    fn typed_children_in_order() {
        let mut padre = Padre::new(attrs! {"x" => "1"});
        padre.add_b(attrs! {"n" => 1});
        padre.add_a(attrs! {"k" => "v"});
        padre.add_b(attrs! {"n" => 2}).set_attribute("m", "z");
        padre.add_a(attrs! {"k2" => "v2"});
        assert_eq!(
            padre.to_xml_with(&Default::default()),
            r#"<t:Padre xmlns:t="urn:t" Version="1.0" x="1"><t:A k="v" k2="v2"/><t:B n="1"/><t:B n="2" m="z"/></t:Padre>"#
        );
        assert!(padre.child::<A>().is_some());
        assert_eq!(padre.elements::<B>().count(), 2);
    }

    #[test]
    fn wrap_imported_node_sets_order() {
        let node = Node::from_xml(r#"<t:Padre xmlns:t="urn:t"><t:B/></t:Padre>"#).unwrap();
        let mut padre = Padre::from_node(node);
        padre.add_a(attrs! {});
        assert_eq!(padre.children()[0].name(), "t:A");
    }
}
