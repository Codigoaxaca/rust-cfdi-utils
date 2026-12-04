//! Lector rápido: navegación de solo lectura sin prefijos y sin distinguir mayúsculas.

use std::fmt;

use crate::nodes::Node;

/// Vista de solo lectura sobre un [`Node`] pensada para extraer datos rápidamente.
///
/// - Los nombres de elementos y atributos se comparan **sin prefijo** y **sin distinguir
///   mayúsculas/minúsculas** (`"timbrefiscaldigital"` encuentra `tfd:TimbreFiscalDigital`).
/// - Acceder a un hijo o atributo que no existe nunca falla: se obtiene un lector vacío o
///   una cadena vacía, lo que permite encadenar sin `unwrap`.
///
/// ```
/// use cfdiutils::nodes::Node;
/// use cfdiutils::quickreader::QuickReader;
///
/// let node = Node::from_xml(r#"<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4" Version="4.0">
///   <cfdi:Conceptos><cfdi:Concepto Importe="1"/><cfdi:Concepto Importe="2"/></cfdi:Conceptos>
///   <cfdi:Complemento>
///     <tfd:TimbreFiscalDigital xmlns:tfd="http://www.sat.gob.mx/TimbreFiscalDigital" UUID="ABC"/>
///   </cfdi:Complemento>
/// </cfdi:Comprobante>"#).unwrap();
///
/// let comprobante = QuickReader::new(&node);
/// assert_eq!(comprobante["version"], *"4.0");
/// assert_eq!(comprobante.child("complemento").child("timbreFiscalDigital").attr("uuid"), "ABC");
/// assert_eq!(comprobante.path("Complemento/TimbreFiscalDigital").attr("UUID"), "ABC");
/// assert_eq!(comprobante.child("conceptos").children("concepto").len(), 2);
/// assert_eq!(comprobante.child("no").child("existe").attr("x"), "");
/// ```
#[derive(Clone, Copy, Default)]
pub struct QuickReader<'a> {
    node: Option<&'a Node>,
}

impl<'a> QuickReader<'a> {
    /// Crea el lector sobre un nodo.
    pub fn new(node: &'a Node) -> Self {
        Self { node: Some(node) }
    }

    /// Lector vacío (representa un elemento inexistente).
    pub fn empty() -> Self {
        Self { node: None }
    }

    /// Indica si el elemento existe.
    pub fn exists(&self) -> bool {
        self.node.is_some()
    }

    /// Nodo subyacente, si existe.
    pub fn node(&self) -> Option<&'a Node> {
        self.node
    }

    /// Nombre local del elemento (sin prefijo); vacío si no existe.
    pub fn name(&self) -> &'a str {
        self.node.map_or("", Node::local_name)
    }

    /// Contenido de texto del elemento.
    pub fn value(&self) -> &'a str {
        self.node.map_or("", Node::value)
    }

    /// Primer hijo con el nombre indicado (o un lector vacío).
    pub fn child(&self, name: &str) -> QuickReader<'a> {
        let child = self.node.and_then(|node| {
            node.children()
                .iter()
                .find(|child| names_equal(child.local_name(), name))
        });
        Self { node: child }
    }

    /// Recorre una ruta de hijos separada por `/` (por ejemplo `"Complemento/TimbreFiscalDigital"`).
    pub fn path(&self, path: &str) -> QuickReader<'a> {
        path.split('/')
            .filter(|part| !part.is_empty())
            .fold(*self, |reader, part| reader.child(part))
    }

    /// Hijos con el nombre indicado.
    pub fn children(&self, name: &str) -> Vec<QuickReader<'a>> {
        self.iter()
            .filter(|child| names_equal(child.name(), name))
            .collect()
    }

    /// Itera sobre todos los hijos.
    pub fn iter(&self) -> impl Iterator<Item = QuickReader<'a>> + 'a {
        self.node
            .map(Node::children)
            .unwrap_or_default()
            .iter()
            .map(QuickReader::new)
    }

    /// Valor del atributo (sin prefijo, sin distinguir mayúsculas) o cadena vacía.
    pub fn attr(&self, name: &str) -> &'a str {
        self.get_attr(name).unwrap_or("")
    }

    /// Valor del atributo si existe.
    pub fn get_attr(&self, name: &str) -> Option<&'a str> {
        self.attributes()
            .find(|(key, _)| names_equal(key, name))
            .map(|(_, value)| value)
    }

    /// Indica si existe el atributo.
    pub fn has_attr(&self, name: &str) -> bool {
        self.get_attr(name).is_some()
    }

    /// Atributos con nombre local, excluyendo declaraciones de espacios de nombres.
    pub fn attributes(&self) -> impl Iterator<Item = (&'a str, &'a str)> + 'a {
        self.node
            .into_iter()
            .flat_map(|node| node.attributes().iter())
            .filter(|(key, _)| *key != "xmlns" && !key.starts_with("xmlns:"))
            .map(|(key, value)| (local_name(key), value))
    }
}

impl std::ops::Index<&str> for QuickReader<'_> {
    type Output = str;

    /// Valor del atributo o cadena vacía.
    fn index(&self, name: &str) -> &str {
        self.attr(name)
    }
}

impl fmt::Debug for QuickReader<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.node {
            Some(node) => f.debug_tuple("QuickReader").field(&node.name()).finish(),
            None => f.write_str("QuickReader(<vacío>)"),
        }
    }
}

impl fmt::Display for QuickReader<'_> {
    /// Nombre local del elemento.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

fn local_name(name: &str) -> &str {
    name.split_once(':').map_or(name, |(_, local)| local)
}

fn names_equal(actual: &str, expected: &str) -> bool {
    local_name(actual).eq_ignore_ascii_case(local_name(expected))
        || local_name(actual).to_lowercase() == local_name(expected).to_lowercase()
}
