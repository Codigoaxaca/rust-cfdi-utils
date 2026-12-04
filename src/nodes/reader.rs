//! Importación de texto XML a nodos.

use quick_xml::XmlVersion;
use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::{BytesStart, Event};
use quick_xml::reader::Reader;

use super::{MAX_XML_DEPTH, Node, XmlError};

pub(crate) fn read_node(xml: &str) -> Result<Node, XmlError> {
    let mut reader = Reader::from_str(xml);
    let config = reader.config_mut();
    config.trim_text(false);
    config.expand_empty_elements = false;
    config.check_end_names = true;

    // pila de nodos abiertos y el texto acumulado de cada uno
    let mut stack: Vec<(Node, String)> = Vec::new();
    let mut root: Option<Node> = None;

    loop {
        let position = reader.buffer_position();
        let event = reader
            .read_event()
            .map_err(|err| XmlError::parse(position, err))?;
        match event {
            Event::Start(start) => {
                ensure_single_root(&root, position)?;
                if stack.len() >= MAX_XML_DEPTH {
                    return Err(XmlError::invalid(
                        position,
                        format!("el XML excede la profundidad máxima de {MAX_XML_DEPTH} niveles"),
                    ));
                }
                stack.push((start_to_node(&start, position)?, String::new()));
            }
            Event::Empty(start) => {
                ensure_single_root(&root, position)?;
                let node = start_to_node(&start, position)?;
                attach(&mut stack, &mut root, node);
            }
            Event::End(_) => {
                let (mut node, text) = stack.pop().ok_or_else(|| {
                    XmlError::invalid(position, "etiqueta de cierre sin apertura")
                })?;
                // el texto solo-espacios entre elementos hijos no es contenido
                if node.children().is_empty() || !text.trim().is_empty() {
                    node.set_value(text);
                }
                attach(&mut stack, &mut root, node);
            }
            Event::Text(text) => {
                if let Some((_, buffer)) = stack.last_mut() {
                    buffer.push_str(&text.xml_content(XmlVersion::Implicit1_0));
                } else if !text.trim().is_empty() {
                    return Err(XmlError::invalid(position, "texto fuera del elemento raíz"));
                }
            }
            Event::CData(data) => {
                let (_, buffer) = stack
                    .last_mut()
                    .ok_or_else(|| XmlError::invalid(position, "CDATA fuera del elemento raíz"))?;
                buffer.push_str(&data.xml_content(XmlVersion::Implicit1_0));
            }
            Event::GeneralRef(reference) => {
                let (_, buffer) = stack.last_mut().ok_or_else(|| {
                    XmlError::invalid(position, "referencia fuera del elemento raíz")
                })?;
                match reference
                    .resolve_char_ref()
                    .map_err(|err| XmlError::parse(position, err))?
                {
                    Some(ch) => buffer.push(ch),
                    None => {
                        let name: &str = &reference;
                        let resolved = resolve_predefined_entity(name).ok_or_else(|| {
                            XmlError::invalid(position, format!("entidad desconocida &{name};"))
                        })?;
                        buffer.push_str(resolved);
                    }
                }
            }
            Event::Eof => break,
            // declaración, comentarios, instrucciones de proceso y DOCTYPE se ignoran
            _ => {}
        }
    }

    if !stack.is_empty() {
        return Err(XmlError::invalid(
            reader.buffer_position(),
            "el documento terminó con elementos sin cerrar",
        ));
    }
    root.ok_or_else(|| XmlError::invalid(0, "el documento no contiene un elemento raíz"))
}

fn ensure_single_root(root: &Option<Node>, position: u64) -> Result<(), XmlError> {
    if root.is_some() {
        return Err(XmlError::invalid(
            position,
            "el documento contiene más de un elemento raíz",
        ));
    }
    Ok(())
}

fn attach(stack: &mut [(Node, String)], root: &mut Option<Node>, node: Node) {
    match stack.last_mut() {
        Some((parent, _)) => {
            parent.add_child(node);
        }
        None => *root = Some(node),
    }
}

fn start_to_node(start: &BytesStart<'_>, position: u64) -> Result<Node, XmlError> {
    let name = start.name();
    let name = checked_name(name.as_ref(), position)?;
    let mut node = Node::new(name);
    for attribute in start.attributes() {
        let attribute = attribute.map_err(|err| XmlError::parse(position, err))?;
        let value = attribute
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(|err| XmlError::parse(position, err))?;
        let name = checked_name(attribute.key.as_ref(), position)?;
        node.set_attribute(name, value.into_owned());
    }
    Ok(node)
}

fn checked_name(name: &str, position: u64) -> Result<&str, XmlError> {
    if super::is_valid_xml_name(name) {
        Ok(name)
    } else {
        Err(XmlError::invalid(
            position,
            format!("nombre XML inválido: {name:?}"),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_attributes_children_and_values() {
        let xml = "<?xml version=\"1.0\"?>\n<!-- comentario -->\n<r xmlns:p=\"urn:p\" a=\"1&amp;2\" b=\"x&#10;y\tz\">\n  <p:c>texto &lt;&#65;&gt; <![CDATA[<cdata>]]></p:c>\n  <d/>\n</r>";
        let node = Node::from_xml(xml).unwrap();
        assert_eq!(node.name(), "r");
        assert_eq!(node.attr("xmlns:p"), "urn:p");
        assert_eq!(node.attr("a"), "1&2");
        assert_eq!(node.attr("b"), "x\ny z");
        assert_eq!(node.value(), "");
        assert_eq!(node.children_count(), 2);
        assert_eq!(node.children()[0].value(), "texto <A> <cdata>");
        assert_eq!(node.children()[1].name(), "d");
    }

    #[test]
    fn roundtrip() {
        let xml = "<r a=\"x&#10;y\"><c>t &amp; u</c><e/></r>";
        let node = Node::from_xml(xml).unwrap();
        assert_eq!(node.to_xml_with(&Default::default()), xml);
    }

    #[test]
    fn errors() {
        assert!(Node::from_xml("").is_err());
        assert!(Node::from_xml("<a>").is_err());
        assert!(Node::from_xml("<a></b>").is_err());
        assert!(Node::from_xml("<a/><b/>").is_err());
        assert!(Node::from_xml("<a>&foo;</a>").is_err());
        assert!(Node::from_xml("<a b=\"1\" b=\"2\"/>").is_err());
    }
}
