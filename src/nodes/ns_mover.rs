//! Mover las definiciones de espacios de nombres al nodo raíz.

use super::{Node, SchemaLocations};

/// Prefijo de los namespaces del SAT.
pub const SAT_NAMESPACE_PREFIX: &str = "http://www.sat.gob.mx/";

/// Mueve las declaraciones `xmlns:prefijo` y las entradas de `xsi:schemaLocation`
/// de los nodos descendientes al nodo raíz.
///
/// El Anexo 20 del SAT indica que las definiciones de espacios de nombres y las
/// ubicaciones de esquemas deben declararse en el nodo raíz `cfdi:Comprobante`.
/// Mover las definiciones no altera la cadena de origen.
///
/// ```
/// use cfdiutils::nodes::{Node, NsDefinitionsMover};
///
/// let mut root = Node::from_xml(r#"<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4"
///     xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
///     xsi:schemaLocation="http://www.sat.gob.mx/cfd/4 http://www.sat.gob.mx/sitio_internet/cfd/4/cfdv40.xsd">
///   <cfdi:Complemento>
///     <leyendasFisc:LeyendasFiscales xmlns:leyendasFisc="http://www.sat.gob.mx/leyendasFiscales"
///       xsi:schemaLocation="http://www.sat.gob.mx/leyendasFiscales http://www.sat.gob.mx/sitio_internet/cfd/leyendasFiscales/leyendasFisc.xsd"
///       version="1.0"/>
///   </cfdi:Complemento>
/// </cfdi:Comprobante>"#).unwrap();
///
/// NsDefinitionsMover::sat().process(&mut root);
///
/// assert_eq!(root.attr("xmlns:leyendasFisc"), "http://www.sat.gob.mx/leyendasFiscales");
/// let leyendas = root.search_node(&["cfdi:Complemento", "leyendasFisc:LeyendasFiscales"]).unwrap();
/// assert!(!leyendas.has_attribute("xmlns:leyendasFisc"));
/// assert!(!leyendas.has_attribute("xsi:schemaLocation"));
/// ```
pub struct NsDefinitionsMover {
    filter: Option<NamespaceFilter>,
}

type NamespaceFilter = Box<dyn Fn(&str) -> bool + Send + Sync>;

impl std::fmt::Debug for NsDefinitionsMover {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NsDefinitionsMover")
            .field("has_filter", &self.filter.is_some())
            .finish()
    }
}

impl Default for NsDefinitionsMover {
    fn default() -> Self {
        Self::new()
    }
}

impl NsDefinitionsMover {
    /// Mueve todas las definiciones, sin filtro.
    pub fn new() -> Self {
        Self { filter: None }
    }

    /// Mueve solo las definiciones de namespaces del SAT (`http://www.sat.gob.mx/...`).
    pub fn sat() -> Self {
        Self::with_filter(|namespace| namespace.starts_with(SAT_NAMESPACE_PREFIX))
    }

    /// Mueve solo las definiciones cuyos namespaces cumplan con el filtro.
    pub fn with_filter(filter: impl Fn(&str) -> bool + Send + Sync + 'static) -> Self {
        Self {
            filter: Some(Box::new(filter)),
        }
    }

    fn accepts(&self, namespace: &str) -> bool {
        self.filter.as_ref().is_none_or(|filter| filter(namespace))
    }

    /// Procesa el nodo raíz y todos sus descendientes.
    pub fn process(&self, root: &mut Node) {
        let mut root_locations = SchemaLocations::parse(root.attr("xsi:schemaLocation"));
        let mut definitions: Vec<(String, String)> = Vec::new();
        for child in root.children_mut() {
            self.process_recursive(child, &mut definitions, &mut root_locations);
        }
        for (name, uri) in definitions {
            root.set_attribute(name, uri);
        }
        if !root_locations.is_empty() {
            root.set_attribute("xsi:schemaLocation", root_locations.to_string());
        }
    }

    fn process_recursive(
        &self,
        node: &mut Node,
        definitions: &mut Vec<(String, String)>,
        root_locations: &mut SchemaLocations,
    ) {
        self.move_xmlns(node, definitions);
        self.move_schema_location(node, root_locations);
        for child in node.children_mut() {
            self.process_recursive(child, definitions, root_locations);
        }
    }

    fn move_xmlns(&self, node: &mut Node, definitions: &mut Vec<(String, String)>) {
        let Some(prefix) = node.prefix() else {
            return;
        };
        let attribute = format!("xmlns:{prefix}");
        let Some(uri) = node.get_attribute(&attribute) else {
            return;
        };
        if !self.accepts(uri) {
            return;
        }
        let uri = uri.to_owned();
        node.remove_attribute(&attribute);
        match definitions.iter_mut().find(|(name, _)| *name == attribute) {
            Some((_, current)) => *current = uri,
            None => definitions.push((attribute, uri)),
        }
    }

    fn move_schema_location(&self, node: &mut Node, root_locations: &mut SchemaLocations) {
        let Some(value) = node.get_attribute("xsi:schemaLocation") else {
            return;
        };
        let mut locations = SchemaLocations::parse(value);
        for (namespace, location) in locations.iter() {
            if self.accepts(namespace) && !root_locations.has(namespace) {
                root_locations.append(namespace, location);
            }
        }
        locations.retain(|namespace, _| !root_locations.has(namespace));
        if locations.is_empty() {
            node.remove_attribute("xsi:schemaLocation");
        } else {
            node.set_attribute("xsi:schemaLocation", locations.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_keeps_non_sat_definitions() {
        let mut root = Node::from_xml(
            r#"<r xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
                <a:x xmlns:a="http://www.sat.gob.mx/a" xsi:schemaLocation="http://www.sat.gob.mx/a a.xsd"/>
                <b:y xmlns:b="urn:b" xsi:schemaLocation="urn:b b.xsd"/>
            </r>"#,
        )
        .unwrap();
        NsDefinitionsMover::sat().process(&mut root);
        assert_eq!(root.attr("xmlns:a"), "http://www.sat.gob.mx/a");
        assert!(!root.has_attribute("xmlns:b"));
        assert_eq!(
            root.attr("xsi:schemaLocation"),
            "http://www.sat.gob.mx/a a.xsd"
        );
        assert_eq!(root.children()[1].attr("xsi:schemaLocation"), "urn:b b.xsd");
        assert_eq!(root.children()[1].attr("xmlns:b"), "urn:b");
    }
}
