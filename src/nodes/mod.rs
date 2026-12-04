//! Nodos XML genéricos.
//!
//! Un [`Node`] representa un elemento XML con su nombre (incluyendo prefijo),
//! atributos en orden, hijos y contenido de texto. Es la base de los
//! [elementos tipados](crate::elements) que se usan para crear un CFDI, y también la
//! forma más sencilla de leer y modificar un XML existente.
//!
//! ```
//! use cfdiutils::nodes::Node;
//!
//! let xml = r#"<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4" Total="116.00">
//!     <cfdi:Emisor Rfc="EKU9003173C9"/>
//! </cfdi:Comprobante>"#;
//! let comprobante = Node::from_xml(xml).unwrap();
//! assert_eq!(comprobante.attr("Total"), "116.00");
//! assert_eq!(comprobante.search_attribute(&["cfdi:Emisor"], "Rfc"), "EKU9003173C9");
//! ```

mod attributes;
mod node;
mod ns_mover;
mod reader;
mod schema_locations;
mod writer;

pub use attributes::{Attributes, IntoAttributeValue, IntoAttributes};
pub use node::{Descendants, Node};
pub use ns_mover::{NsDefinitionsMover, SAT_NAMESPACE_PREFIX};
pub use schema_locations::SchemaLocations;
pub use writer::XmlWriterOptions;

use thiserror::Error;

/// Error al leer o escribir XML.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum XmlError {
    /// El contenido no es XML bien formado.
    #[error("XML inválido en la posición {position}: {message}")]
    Parse {
        /// Posición (en bytes) aproximada del error.
        position: u64,
        /// Descripción del error.
        message: String,
    },
    /// El XML no tiene la estructura esperada.
    #[error("estructura XML inesperada: {0}")]
    Structure(String),
}

impl XmlError {
    pub(crate) fn parse(position: u64, error: impl std::fmt::Display) -> Self {
        Self::Parse {
            position,
            message: error.to_string(),
        }
    }

    pub(crate) fn invalid(position: u64, message: impl Into<String>) -> Self {
        Self::Parse {
            position,
            message: message.into(),
        }
    }
}

/// Profundidad máxima de anidamiento que acepta [`Node::from_xml`].
///
/// Un CFDI real no pasa de unos diez niveles (incluso con complementos como Carta Porte o
/// addendas). El límite evita que un XML malicioso con miles de elementos anidados agote la
/// pila del proceso al recorrer, escribir o liberar el árbol.
pub const MAX_XML_DEPTH: usize = 128;

/// Indica si el texto es un nombre XML válido (con o sin prefijo).
///
/// ```
/// use cfdiutils::nodes::is_valid_xml_name;
///
/// assert!(is_valid_xml_name("cfdi:Comprobante"));
/// assert!(is_valid_xml_name("AñoNacimiento"));
/// assert!(!is_valid_xml_name("1abc"));
/// assert!(!is_valid_xml_name(""));
/// ```
pub fn is_valid_xml_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    is_name_start_char(first) && chars.all(is_name_char)
}

fn is_name_start_char(ch: char) -> bool {
    matches!(ch,
        ':' | '_' | 'A'..='Z' | 'a'..='z'
        | '\u{C0}'..='\u{D6}' | '\u{D8}'..='\u{F6}' | '\u{F8}'..='\u{2FF}'
        | '\u{370}'..='\u{37D}' | '\u{37F}'..='\u{1FFF}' | '\u{200C}'..='\u{200D}'
        | '\u{2070}'..='\u{218F}' | '\u{2C00}'..='\u{2FEF}' | '\u{3001}'..='\u{D7FF}'
        | '\u{F900}'..='\u{FDCF}' | '\u{FDF0}'..='\u{FFFD}' | '\u{10000}'..='\u{EFFFF}')
}

fn is_name_char(ch: char) -> bool {
    is_name_start_char(ch)
        || matches!(ch, '-' | '.' | '0'..='9' | '\u{B7}' | '\u{300}'..='\u{36F}' | '\u{203F}'..='\u{2040}')
}
