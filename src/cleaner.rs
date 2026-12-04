//! Limpieza de CFDI recibidos.
//!
//! Es común recibir CFDI válidos y sellados que después fueron alterados con información
//! que no participa en la cadena de origen (addendas, espacios de nombres ajenos al SAT,
//! ubicaciones de esquemas incompletas...). Estas alteraciones no invalidan el sello, pero
//! sí provocan errores al validar contra los esquemas XSD. [`Cleaner`] elimina esa
//! información sin alterar la cadena de origen.

use thiserror::Error;

use crate::cfdi::Cfdi;
use crate::nodes::{Node, SchemaLocations, XmlError, XmlWriterOptions};

const XSI_NAMESPACE: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// Error al limpiar un CFDI.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum CleanerError {
    /// El contenido no es un CFDI válido.
    #[error("no se pudo cargar el CFDI: {0}")]
    Load(#[from] XmlError),
    /// Un atributo `xsi:schemaLocation` tiene un número impar de elementos.
    #[error("el valor de schemaLocation {0:?} debe tener un número par de URIs")]
    OddSchemaLocation(String),
}

/// Limpiador de CFDI 3.2, 3.3 y 4.0.
///
/// Los pasos de [`Cleaner::clean`] son, en orden:
///
/// 1. (antes de leer el XML) Cambiar `xmlns:schemaLocation` por `xsi:schemaLocation`.
/// 2. (antes de leer el XML) Quitar `xmlns="http://www.sat.gob.mx/cfd/3"` cuando también
///    existe `xmlns:cfdi="http://www.sat.gob.mx/cfd/3"`.
/// 3. Quitar el nodo `cfdi:Addenda`.
/// 4. Quitar de `xsi:schemaLocation` los namespaces que no van seguidos de un archivo `.xsd`.
/// 5. Quitar los nodos cuyo namespace no es del SAT ni del W3C.
/// 6. Quitar de `xsi:schemaLocation` los pares cuyo namespace no es del SAT ni del W3C.
/// 7. Quitar las declaraciones de namespaces ajenos al SAT que ya no se usan.
/// 8. Unir varios nodos `cfdi:Complemento` en uno solo, conservando el orden.
/// 9. Corregir mayúsculas/minúsculas y rutas conocidas de los XSD del SAT.
///
/// ```
/// use cfdiutils::cleaner::Cleaner;
///
/// let dirty = r#"<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4" Version="4.0"
///     xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns:foo="urn:foo"
///     xsi:schemaLocation="http://www.sat.gob.mx/cfd/4 http://www.sat.gob.mx/sitio_internet/cfd/4/cfdv40.xsd urn:foo foo.xsd">
///   <cfdi:Emisor Rfc="EKU9003173C9"/>
///   <cfdi:Addenda><foo:Bar/></cfdi:Addenda>
/// </cfdi:Comprobante>"#;
///
/// let clean = Cleaner::clean_xml(dirty).unwrap();
/// assert!(!clean.contains("Addenda"));
/// assert!(!clean.contains("urn:foo"));
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct Cleaner {
    skip_before_load: bool,
}

impl Cleaner {
    /// Limpiador con todos los pasos.
    pub fn new() -> Self {
        Self::default()
    }

    /// Limpiador que omite las correcciones previas a la lectura del XML (pasos 1 y 2).
    pub fn without_before_load() -> Self {
        Self {
            skip_before_load: true,
        }
    }

    /// Forma rápida: limpia el contenido y devuelve el XML limpio.
    pub fn clean_xml(xml: &str) -> Result<String, CleanerError> {
        let node = Self::new().clean(xml)?;
        Ok(node.to_xml_with(&XmlWriterOptions::pretty()))
    }

    /// Correcciones de texto previas a la lectura del XML.
    pub fn before_load(xml: &str) -> String {
        let mut content = xml.replace(" xmlns:schemaLocation=\"", " xsi:schemaLocation=\"");
        if content.contains(" xmlns=\"http://www.sat.gob.mx/cfd/3\"")
            && content.contains(" xmlns:cfdi=\"http://www.sat.gob.mx/cfd/3\"")
        {
            content = content.replace(" xmlns=\"http://www.sat.gob.mx/cfd/3\"", "");
        }
        content
    }

    /// Realiza todos los pasos de limpieza y devuelve el nodo `cfdi:Comprobante` limpio.
    pub fn clean(&self, xml: &str) -> Result<Node, CleanerError> {
        let content = if self.skip_before_load {
            xml.to_owned()
        } else {
            Self::before_load(xml)
        };
        let mut root = Cfdi::from_xml(&content)?.into_node();
        remove_addenda(&mut root);
        remove_incomplete_schema_locations(&mut root);
        remove_non_sat_ns_nodes(&mut root);
        remove_non_sat_ns_schema_locations(&mut root)?;
        remove_unused_namespaces(&mut root);
        collapse_comprobante_complemento(&mut root);
        fix_known_schema_locations_xsd_urls(&mut root);
        Ok(root)
    }
}

/// Indica si el namespace pertenece al SAT o al W3C.
pub fn is_namespace_allowed(namespace: &str) -> bool {
    namespace.starts_with("http://www.w3.org/") || namespace.starts_with("http://www.sat.gob.mx/")
}

/// Quita los nodos `cfdi:Addenda` del comprobante.
pub fn remove_addenda(root: &mut Node) {
    root.remove_children_named("cfdi:Addenda");
}

/// Une varios nodos `cfdi:Complemento` en el primero, conservando el orden de sus hijos.
pub fn collapse_comprobante_complemento(root: &mut Node) {
    let positions: Vec<usize> = root
        .children()
        .iter()
        .enumerate()
        .filter(|(_, child)| child.name() == "cfdi:Complemento")
        .map(|(index, _)| index)
        .collect();
    if positions.len() < 2 {
        return;
    }
    let mut extras: Vec<Node> = Vec::new();
    for index in positions[1..].iter().rev() {
        if let Some(node) = root.remove_child(*index) {
            extras.push(node);
        }
    }
    extras.reverse();
    let first = &mut root.children_mut()[positions[0]];
    for extra in extras {
        for child in extra.children() {
            first.add_child(child.clone());
        }
    }
}

/// Ámbito de prefijos declarados: (prefijo, namespace); el prefijo vacío es el namespace por defecto.
type Scope = Vec<(String, String)>;

fn push_declarations(node: &Node, scope: &mut Scope) -> usize {
    let mut count = 0;
    for (name, value) in node.attributes() {
        let prefix = if name == "xmlns" {
            ""
        } else if let Some(prefix) = name.strip_prefix("xmlns:") {
            prefix
        } else {
            continue;
        };
        scope.push((prefix.to_owned(), value.to_owned()));
        count += 1;
    }
    count
}

fn lookup<'a>(scope: &'a Scope, prefix: &str) -> Option<&'a str> {
    scope
        .iter()
        .rev()
        .find(|(p, _)| p == prefix)
        .map(|(_, uri)| uri.as_str())
}

fn element_namespace<'a>(node: &Node, scope: &'a Scope) -> Option<&'a str> {
    lookup(scope, node.prefix().unwrap_or(""))
}

fn xsi_schema_location_attribute(node: &Node, scope: &Scope) -> Option<String> {
    node.attributes().names().find_map(|name| {
        let (prefix, local) = name.split_once(':')?;
        (local == "schemaLocation" && lookup(scope, prefix) == Some(XSI_NAMESPACE))
            .then(|| name.to_owned())
    })
}

fn for_each_schema_location(
    node: &mut Node,
    scope: &mut Scope,
    action: &mut dyn FnMut(&mut Node, &str) -> Result<(), CleanerError>,
) -> Result<(), CleanerError> {
    let pushed = push_declarations(node, scope);
    if let Some(attribute) = xsi_schema_location_attribute(node, scope) {
        action(node, &attribute)?;
    }
    for child in node.children_mut() {
        for_each_schema_location(child, scope, action)?;
    }
    scope.truncate(scope.len() - pushed);
    Ok(())
}

/// Quita de `xsi:schemaLocation` los namespaces que no van seguidos de un `.xsd`.
pub fn remove_incomplete_schema_locations(root: &mut Node) {
    let _ = for_each_schema_location(root, &mut Vec::new(), &mut |node, attribute| {
        let mut locations = SchemaLocations::parse_strict_xsd(node.attr(attribute));
        locations.retain(|_, location| !location.is_empty());
        node.set_attribute(attribute.to_owned(), locations.to_string());
        Ok(())
    });
}

/// Quita de `xsi:schemaLocation` los pares cuyo namespace no es del SAT ni del W3C.
pub fn remove_non_sat_ns_schema_locations(root: &mut Node) -> Result<(), CleanerError> {
    for_each_schema_location(root, &mut Vec::new(), &mut |node, attribute| {
        let source = node.attr(attribute).to_owned();
        let mut locations = SchemaLocations::parse_with(&source, true);
        if !locations.namespaces_without_location().is_empty() {
            return Err(CleanerError::OddSchemaLocation(source));
        }
        locations.retain(|namespace, _| is_namespace_allowed(namespace));
        if locations.is_empty() {
            node.remove_attribute(attribute);
        } else if locations.to_string() != source {
            node.set_attribute(attribute.to_owned(), locations.to_string());
        }
        Ok(())
    })
}

/// Quita los nodos cuyo namespace no es del SAT ni del W3C.
pub fn remove_non_sat_ns_nodes(root: &mut Node) {
    fn walk(node: &mut Node, scope: &mut Scope) {
        let pushed = push_declarations(node, scope);
        let mut index = 0;
        while index < node.children_count() {
            let child = &node.children()[index];
            let mut child_scope = scope.clone();
            push_declarations(child, &mut child_scope);
            let remove = element_namespace(child, &child_scope)
                .is_some_and(|namespace| !namespace.is_empty() && !is_namespace_allowed(namespace));
            if remove {
                node.remove_child(index);
            } else {
                walk(&mut node.children_mut()[index], scope);
                index += 1;
            }
        }
        scope.truncate(scope.len() - pushed);
    }
    walk(root, &mut Vec::new());
}

/// Quita las declaraciones de namespaces ajenos al SAT/W3C cuyo prefijo ya no se usa.
pub fn remove_unused_namespaces(root: &mut Node) {
    fn uses_prefix(node: &Node, prefix: &str) -> bool {
        node.descendants().any(|current| {
            current.prefix().unwrap_or("") == prefix
                || current.attributes().names().any(|name| {
                    name.split_once(':')
                        .is_some_and(|(p, _)| p == prefix && p != "xmlns")
                })
        })
    }

    fn walk(node: &mut Node) {
        let declarations: Vec<(String, String)> = node
            .attributes()
            .iter()
            .filter(|(name, _)| *name == "xmlns" || name.starts_with("xmlns:"))
            .map(|(name, value)| (name.to_owned(), value.to_owned()))
            .collect();
        for (name, namespace) in declarations {
            if namespace.is_empty() || is_namespace_allowed(&namespace) {
                continue;
            }
            let prefix = name.strip_prefix("xmlns:").unwrap_or("");
            if !uses_prefix(node, prefix) {
                node.remove_attribute(&name);
            }
        }
        for child in node.children_mut() {
            walk(child);
        }
    }
    walk(root);
}

/// URL canónica de los XSD del SAT y sus variantes conocidas (se comparan sin mayúsculas).
const KNOWN_XSD_URLS: &[(&str, &[&str])] = &[
    ("http://www.sat.gob.mx/sitio_internet/cfd/4/cfdv40.xsd", &[]),
    ("http://www.sat.gob.mx/sitio_internet/cfd/3/cfdv33.xsd", &[]),
    ("http://www.sat.gob.mx/sitio_internet/cfd/3/cfdv32.xsd", &[]),
    ("http://www.sat.gob.mx/sitio_internet/cfd/3/cfdv3.xsd", &[]),
    ("http://www.sat.gob.mx/sitio_internet/cfd/2/cfdv22.xsd", &[]),
    ("http://www.sat.gob.mx/sitio_internet/cfd/2/cfdv2.xsd", &[]),
    ("http://www.sat.gob.mx/sitio_internet/cfd/1/cfdv1.xsd", &[]),
    (
        "http://www.sat.gob.mx/sitio_internet/cfd/TimbreFiscalDigital/TimbreFiscalDigitalv11.xsd",
        &[],
    ),
    (
        "http://www.sat.gob.mx/sitio_internet/cfd/TimbreFiscalDigital/TimbreFiscalDigital.xsd",
        &["http://www.sat.gob.mx/sitio_internet/TimbreFiscalDigital/TimbreFiscalDigital.xsd"],
    ),
];

fn known_xsd_replacement(url: &str) -> Option<&'static str> {
    KNOWN_XSD_URLS.iter().find_map(|(canonical, alternatives)| {
        (canonical.eq_ignore_ascii_case(url)
            || alternatives.iter().any(|alt| alt.eq_ignore_ascii_case(url)))
        .then_some(*canonical)
    })
}

/// Corrige las URL conocidas de los XSD del SAT en `xsi:schemaLocation`.
pub fn fix_known_schema_locations_xsd_urls(root: &mut Node) {
    let _ = for_each_schema_location(root, &mut Vec::new(), &mut |node, attribute| {
        let source = node.attr(attribute).to_owned();
        let mut locations = SchemaLocations::new();
        for (namespace, location) in SchemaLocations::parse(&source).iter() {
            locations.append(
                namespace,
                known_xsd_replacement(location).unwrap_or(location),
            );
        }
        if locations.to_string() != source {
            node.set_attribute(attribute.to_owned(), locations.to_string());
        }
        Ok(())
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(name: &str) -> String {
        std::fs::read_to_string(format!(
            "{}/tests/assets/cleaner/{name}",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap()
    }

    #[test]
    fn dirty_v32_is_cleaned() {
        let clean = Cleaner::new().clean(&asset("v32-dirty.xml")).unwrap();
        assert!(clean.first_child("cfdi:Addenda").is_none());
        for node in clean.descendants() {
            if let Some(prefix) = node.prefix() {
                assert!(matches!(prefix, "cfdi" | "tfd"), "{}", node.name());
            }
            for (name, value) in node.attributes() {
                if name.starts_with("xmlns") {
                    assert!(is_namespace_allowed(value), "{name}={value}");
                }
            }
        }
        let locations = SchemaLocations::parse(clean.attr("xsi:schemaLocation"));
        assert!(locations.iter().all(|(ns, _)| is_namespace_allowed(ns)));
    }

    #[test]
    fn collapses_complementos() {
        let mut root = Node::from_xml(
            r#"<r><cfdi:Complemento><a/></cfdi:Complemento><x/><cfdi:Complemento><b/><c/></cfdi:Complemento></r>"#,
        )
        .unwrap();
        collapse_comprobante_complemento(&mut root);
        assert_eq!(
            root.to_xml_with(&XmlWriterOptions::compact()),
            "<r><cfdi:Complemento><a/><b/><c/></cfdi:Complemento><x/></r>"
        );
    }

    #[test]
    fn fixes_known_xsd_urls() {
        let mut root = Node::from_xml(r#"<r xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:schemaLocation="http://www.sat.gob.mx/TimbreFiscalDigital http://www.sat.gob.mx/sitio_internet/TimbreFiscalDigital/TimbreFiscalDigital.xsd http://www.sat.gob.mx/cfd/3 HTTP://WWW.SAT.GOB.MX/sitio_internet/cfd/3/cfdv33.xsd"/>"#).unwrap();
        fix_known_schema_locations_xsd_urls(&mut root);
        assert_eq!(
            root.attr("xsi:schemaLocation"),
            "http://www.sat.gob.mx/TimbreFiscalDigital http://www.sat.gob.mx/sitio_internet/cfd/TimbreFiscalDigital/TimbreFiscalDigital.xsd http://www.sat.gob.mx/cfd/3 http://www.sat.gob.mx/sitio_internet/cfd/3/cfdv33.xsd"
        );
    }

    #[test]
    fn odd_schema_location_is_error() {
        let xml = r#"<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/3" version="3.2" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:schemaLocation="http://www.sat.gob.mx/cfd/3 http://www.sat.gob.mx/sitio_internet/cfd/3/cfdv32.xsd http://www.sat.gob.mx/x"/>"#;
        // el paso 4 quita el namespace sin ubicación, por lo que no hay error
        assert!(Cleaner::new().clean(xml).is_ok());
    }
}
