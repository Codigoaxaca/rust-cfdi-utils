//! Nodo XML genérico.

use std::fmt;

use super::{Attributes, IntoAttributeValue, IntoAttributes, XmlError, XmlWriterOptions};
use crate::elements::{Element, NodeWrapper};

/// Nodo XML genérico: nombre (con prefijo), atributos ordenados, hijos y valor de texto.
///
/// Es la estructura base sobre la que se construyen todos los
/// [elementos](crate::elements) del CFDI. Los nombres se manejan tal como se
/// escriben en el XML (`cfdi:Concepto`), y las declaraciones de espacios de nombres
/// (`xmlns:cfdi`) se tratan como atributos normales.
///
/// Si el nodo tiene un *orden de hijos* (ver [`Node::set_children_order`]), cada hijo
/// agregado con [`Node::add_child`] se inserta en la posición que le corresponde.
///
/// ```
/// use cfdiutils::attrs;
/// use cfdiutils::nodes::Node;
///
/// let mut root = Node::new("root");
/// root.add_child(Node::with_attributes("item", attrs! {"id" => "1"}));
/// assert_eq!(root.search_attribute(&["item"], "id"), "1");
/// assert_eq!(root.to_xml_with(&Default::default()), "<root><item id=\"1\"/></root>");
/// ```
#[derive(Clone, Default)]
pub struct Node {
    name: String,
    attributes: Attributes,
    children: Vec<Node>,
    value: String,
    children_order: Option<&'static [&'static str]>,
}

impl Node {
    /// Crea un nodo sin atributos.
    ///
    /// El nombre debe ser un nombre XML válido (por ejemplo `cfdi:Emisor`).
    ///
    /// # Panics
    ///
    /// Si el nombre no es un nombre XML válido. Así se evita que un nombre con `<`, `>`,
    /// comillas o espacios inyecte contenido al escribir el XML. Si el nombre proviene de
    /// datos externos, verifícalo antes con [`is_valid_xml_name`](super::is_valid_xml_name).
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        assert!(
            super::is_valid_xml_name(&name),
            "nombre de nodo XML inválido: {name:?}"
        );
        Self {
            name,
            ..Self::default()
        }
    }

    /// Crea un nodo con atributos.
    pub fn with_attributes(name: impl Into<String>, attributes: impl IntoAttributes) -> Self {
        let mut node = Self::new(name);
        node.attributes.extend(attributes);
        node
    }

    /// Lee un nodo a partir de un contenido XML.
    pub fn from_xml(xml: &str) -> Result<Self, XmlError> {
        super::reader::read_node(xml)
    }

    /// Nombre completo del nodo, incluyendo prefijo (por ejemplo `cfdi:Emisor`).
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Prefijo del nombre, si tiene (por ejemplo `cfdi`).
    pub fn prefix(&self) -> Option<&str> {
        self.name.split_once(':').map(|(prefix, _)| prefix)
    }

    /// Nombre local, sin prefijo (por ejemplo `Emisor`).
    pub fn local_name(&self) -> &str {
        self.name
            .split_once(':')
            .map_or(self.name.as_str(), |(_, local)| local)
    }

    /// Atributos del nodo.
    pub fn attributes(&self) -> &Attributes {
        &self.attributes
    }

    /// Atributos del nodo (mutable).
    pub fn attributes_mut(&mut self) -> &mut Attributes {
        &mut self.attributes
    }

    /// Valor de un atributo o cadena vacía si no existe.
    pub fn attr(&self, name: &str) -> &str {
        self.attributes.value(name)
    }

    /// Valor de un atributo si existe.
    pub fn get_attribute(&self, name: &str) -> Option<&str> {
        self.attributes.get(name)
    }

    /// Indica si existe el atributo.
    pub fn has_attribute(&self, name: &str) -> bool {
        self.attributes.contains(name)
    }

    /// Establece un atributo (un valor `None` lo elimina).
    ///
    /// # Panics
    ///
    /// Si el nombre del atributo no es un nombre XML válido (ver [`Node::new`]).
    pub fn set_attribute(
        &mut self,
        name: impl Into<String>,
        value: impl IntoAttributeValue,
    ) -> &mut Self {
        self.attributes.set(name, value);
        self
    }

    /// Agrega o reemplaza varios atributos (los valores `None` eliminan el atributo).
    ///
    /// # Panics
    ///
    /// Si algún nombre de atributo no es un nombre XML válido (ver [`Node::new`]).
    ///
    /// ```
    /// use cfdiutils::nodes::Node;
    ///
    /// let mut node = Node::new("cfdi:Emisor");
    /// node.add_attributes([("Rfc", "EKU9003173C9"), ("RegimenFiscal", "601")]);
    /// assert_eq!(node.attr("RegimenFiscal"), "601");
    /// ```
    pub fn add_attributes(&mut self, attributes: impl IntoAttributes) -> &mut Self {
        self.attributes.extend(attributes);
        self
    }

    /// Elimina un atributo y devuelve su valor si existía.
    pub fn remove_attribute(&mut self, name: &str) -> Option<String> {
        self.attributes.remove(name)
    }

    /// Contenido de texto del nodo.
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Establece el contenido de texto del nodo.
    pub fn set_value(&mut self, value: impl Into<String>) -> &mut Self {
        self.value = value.into();
        self
    }

    /// Hijos del nodo.
    pub fn children(&self) -> &[Node] {
        &self.children
    }

    /// Hijos del nodo (mutable). No permite insertar ni quitar; para ello usa
    /// [`Node::add_child`], [`Node::remove_child`] o [`Node::retain_children`].
    pub fn children_mut(&mut self) -> &mut [Node] {
        &mut self.children
    }

    /// Cantidad de hijos.
    pub fn children_count(&self) -> usize {
        self.children.len()
    }

    /// Orden de los hijos, si está definido.
    pub fn children_order(&self) -> Option<&'static [&'static str]> {
        self.children_order
    }

    /// Establece el orden de los hijos por nombre y reordena los existentes.
    ///
    /// Los hijos cuyo nombre no esté en la lista van al final, conservando su orden relativo.
    pub fn set_children_order(&mut self, order: &'static [&'static str]) -> &mut Self {
        self.children_order = Some(order);
        // sort_by_key es estable: los nodos con la misma posición conservan su orden
        self.children
            .sort_by_key(|child| order_position(order, child.name()));
        self
    }

    /// Agrega un hijo y devuelve una referencia mutable a él.
    ///
    /// Si el nodo tiene orden de hijos, el nuevo hijo se inserta en su posición;
    /// de lo contrario se agrega al final.
    pub fn add_child(&mut self, child: Node) -> &mut Node {
        let index = match self.children_order {
            None => self.children.len(),
            Some(order) => {
                let position = order_position(order, child.name());
                self.children
                    .iter()
                    .position(|current| order_position(order, current.name()) > position)
                    .unwrap_or(self.children.len())
            }
        };
        self.children.insert(index, child);
        &mut self.children[index]
    }

    /// Agrega un elemento (o nodo) como hijo y devuelve una referencia mutable tipada.
    ///
    /// ```
    /// use cfdiutils::nodes::Node;
    ///
    /// let mut complemento = Node::new("cfdi:Complemento");
    /// let child = complemento.add_element(Node::new("leyendasFisc:LeyendasFiscales"));
    /// child.set_attribute("version", "1.0");
    /// assert_eq!(complemento.children_count(), 1);
    /// ```
    pub fn add_element<E: NodeWrapper>(&mut self, element: E) -> &mut E {
        E::from_node_mut(self.add_child(element.into_node()))
    }

    /// Elimina el hijo en la posición indicada.
    pub fn remove_child(&mut self, index: usize) -> Option<Node> {
        (index < self.children.len()).then(|| self.children.remove(index))
    }

    /// Elimina todos los hijos con el nombre indicado y devuelve cuántos se eliminaron.
    pub fn remove_children_named(&mut self, name: &str) -> usize {
        let before = self.children.len();
        self.children.retain(|child| child.name != name);
        before - self.children.len()
    }

    /// Conserva solo los hijos que cumplan con el predicado.
    pub fn retain_children(&mut self, predicate: impl FnMut(&Node) -> bool) {
        self.children.retain(predicate);
    }

    /// Elimina todos los hijos.
    pub fn clear_children(&mut self) {
        self.children.clear();
    }

    /// Primer hijo con el nombre indicado.
    pub fn first_child(&self, name: &str) -> Option<&Node> {
        self.children.iter().find(|child| child.name == name)
    }

    /// Primer hijo con el nombre indicado (mutable).
    pub fn first_child_mut(&mut self, name: &str) -> Option<&mut Node> {
        self.children.iter_mut().find(|child| child.name == name)
    }

    /// Hijos con el nombre indicado.
    pub fn children_named<'a, 'n>(
        &'a self,
        name: &'n str,
    ) -> impl Iterator<Item = &'a Node> + use<'a, 'n> {
        self.children.iter().filter(move |child| child.name == name)
    }

    /// Hijos con el nombre indicado (mutable).
    pub fn children_named_mut<'a, 'n>(
        &'a mut self,
        name: &'n str,
    ) -> impl Iterator<Item = &'a mut Node> + use<'a, 'n> {
        self.children
            .iter_mut()
            .filter(move |child| child.name == name)
    }

    /// Obtiene el primer hijo con el nombre indicado o lo crea si no existe.
    pub fn get_or_add_child(&mut self, name: &str) -> &mut Node {
        match self.children.iter().position(|child| child.name == name) {
            Some(index) => &mut self.children[index],
            None => self.add_child(Node::new(name)),
        }
    }

    /// Busca un nodo descendiente siguiendo una ruta de nombres de hijos.
    ///
    /// Una ruta vacía devuelve el mismo nodo.
    ///
    /// ```
    /// use cfdiutils::nodes::Node;
    ///
    /// let cfdi = Node::from_xml(r#"<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4">
    ///     <cfdi:Complemento><tfd:TimbreFiscalDigital xmlns:tfd="http://www.sat.gob.mx/TimbreFiscalDigital" UUID="X"/></cfdi:Complemento>
    /// </cfdi:Comprobante>"#).unwrap();
    /// let tfd = cfdi.search_node(&["cfdi:Complemento", "tfd:TimbreFiscalDigital"]).unwrap();
    /// assert_eq!(tfd.attr("UUID"), "X");
    /// ```
    pub fn search_node(&self, path: &[&str]) -> Option<&Node> {
        path.iter()
            .try_fold(self, |node, name| node.first_child(name))
    }

    /// Igual que [`Node::search_node`] pero mutable.
    pub fn search_node_mut(&mut self, path: &[&str]) -> Option<&mut Node> {
        path.iter()
            .try_fold(self, |node, name| node.first_child_mut(name))
    }

    /// Busca todos los nodos que coinciden con la ruta: el último nombre se busca
    /// entre los hijos del nodo encontrado con el resto de la ruta.
    pub fn search_nodes(&self, path: &[&str]) -> Vec<&Node> {
        let Some((last, parent_path)) = path.split_last() else {
            return vec![self];
        };
        self.search_node(parent_path)
            .map(|parent| parent.children_named(last).collect())
            .unwrap_or_default()
    }

    /// Obtiene el valor de un atributo de un nodo descendiente, o cadena vacía.
    ///
    /// ```
    /// use cfdiutils::nodes::Node;
    ///
    /// let cfdi = Node::from_xml(r#"<c><e Rfc="AAA010101AAA"/></c>"#).unwrap();
    /// assert_eq!(cfdi.search_attribute(&["e"], "Rfc"), "AAA010101AAA");
    /// assert_eq!(cfdi.search_attribute(&["x"], "Rfc"), "");
    /// ```
    pub fn search_attribute(&self, path: &[&str], attribute: &str) -> &str {
        self.search_node(path)
            .map_or("", |node| node.attr(attribute))
    }

    /// Itera sobre este nodo y todos sus descendientes en orden de documento.
    pub fn descendants(&self) -> Descendants<'_> {
        Descendants { stack: vec![self] }
    }

    /// Obtiene el primer hijo tipado como elemento `E`, si existe.
    pub fn find_element<E: Element>(&self) -> Option<&E> {
        self.first_child(E::NAME).map(E::from_node_ref)
    }

    /// Obtiene el primer hijo del elemento `E` o lo crea si no existe.
    pub fn get_or_add_element<E: Element>(&mut self) -> &mut E {
        let node = match self.children.iter().position(|child| child.name == E::NAME) {
            Some(index) => &mut self.children[index],
            None => self.add_child(E::default().into_node()),
        };
        E::from_node_mut(node)
    }

    /// Itera sobre los hijos que corresponden al elemento `E`.
    pub fn elements<E: Element>(&self) -> impl Iterator<Item = &E> + '_ {
        self.children_named(E::NAME).map(E::from_node_ref)
    }

    /// Exporta el nodo como XML con declaración e indentación.
    pub fn to_xml(&self) -> String {
        self.to_xml_with(&XmlWriterOptions::pretty())
    }

    /// Exporta el nodo como XML con las opciones indicadas.
    pub fn to_xml_with(&self, options: &XmlWriterOptions) -> String {
        super::writer::write_node(self, options)
    }
}

fn order_position(order: &[&str], name: &str) -> usize {
    order
        .iter()
        .position(|candidate| *candidate == name)
        .unwrap_or(order.len())
}

/// Iterador en orden de documento sobre un nodo y sus descendientes.
#[derive(Debug)]
pub struct Descendants<'a> {
    stack: Vec<&'a Node>,
}

impl<'a> Iterator for Descendants<'a> {
    type Item = &'a Node;

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.stack.pop()?;
        self.stack.extend(node.children.iter().rev());
        Some(node)
    }
}

impl PartialEq for Node {
    /// Dos nodos son iguales si tienen el mismo nombre, atributos (en el mismo orden),
    /// valor e hijos. El orden de hijos configurado no participa en la comparación.
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
            && self.attributes == other.attributes
            && self.value == other.value
            && self.children == other.children
    }
}

impl Eq for Node {}

impl fmt::Debug for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut debug = f.debug_struct("Node");
        debug
            .field("name", &self.name)
            .field("attributes", &self.attributes);
        if !self.value.is_empty() {
            debug.field("value", &self.value);
        }
        if !self.children.is_empty() {
            debug.field("children", &self.children);
        }
        debug.finish()
    }
}

impl fmt::Display for Node {
    /// Escribe el XML con declaración e indentación (igual que [`Node::to_xml`]).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_xml())
    }
}

impl std::str::FromStr for Node {
    type Err = XmlError;

    fn from_str(xml: &str) -> Result<Self, Self::Err> {
        Self::from_xml(xml)
    }
}

impl std::ops::Index<&str> for Node {
    type Output = str;

    /// Valor del atributo o cadena vacía si no existe.
    fn index(&self, attribute: &str) -> &str {
        self.attr(attribute)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attrs;

    static ORDER: &[&str] = &["a", "b", "c"];

    #[test]
    fn add_child_respects_order() {
        let mut root = Node::new("root");
        root.set_children_order(ORDER);
        root.add_child(Node::new("c"));
        root.add_child(Node::new("x"));
        root.add_child(Node::new("a"));
        root.add_child(Node::new("b"));
        root.add_child(Node::new("a")).set_attribute("second", "1");
        let names: Vec<&str> = root.children().iter().map(Node::name).collect();
        assert_eq!(names, ["a", "a", "b", "c", "x"]);
        assert!(root.children()[1].has_attribute("second"));
    }

    #[test]
    fn set_children_order_sorts_stable() {
        let mut root = Node::new("root");
        for name in ["x", "c", "b", "y", "a"] {
            root.add_child(Node::new(name));
        }
        root.set_children_order(ORDER);
        let names: Vec<&str> = root.children().iter().map(Node::name).collect();
        assert_eq!(names, ["a", "b", "c", "x", "y"]);
    }

    #[test]
    fn search_helpers() {
        let mut root = Node::new("r");
        root.get_or_add_child("p")
            .add_child(Node::with_attributes("q", attrs! {"k" => "1"}));
        root.get_or_add_child("p")
            .add_child(Node::with_attributes("q", attrs! {"k" => "2"}));
        assert_eq!(root.children_count(), 1);
        assert_eq!(root.search_nodes(&["p", "q"]).len(), 2);
        assert_eq!(root.search_attribute(&["p", "q"], "k"), "1");
        assert_eq!(&root.search_node(&["p", "q"]).unwrap()["k"], "1");
        assert!(root.search_node(&["p", "z"]).is_none());
        assert_eq!(root.descendants().count(), 4);
    }

    #[test]
    fn names() {
        let node = Node::new("cfdi:Emisor");
        assert_eq!(node.prefix(), Some("cfdi"));
        assert_eq!(node.local_name(), "Emisor");
        let node = Node::new("Emisor");
        assert_eq!(node.prefix(), None);
        assert_eq!(node.local_name(), "Emisor");
    }
}
