//! Exportación de nodos a texto XML.

use super::Node;

/// Opciones para exportar un nodo como XML.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmlWriterOptions {
    /// Incluir la declaración `<?xml version="1.0" encoding="UTF-8"?>`.
    pub declaration: bool,
    /// Indentación a usar; `None` exporta todo en una sola línea.
    pub indent: Option<String>,
}

impl XmlWriterOptions {
    /// Con declaración XML e indentación de dos espacios (formato por defecto de los CFDI generados).
    pub fn pretty() -> Self {
        Self {
            declaration: true,
            indent: Some("  ".to_owned()),
        }
    }

    /// Sin declaración y sin indentación.
    pub fn compact() -> Self {
        Self::default()
    }

    /// Establece si se incluye la declaración XML.
    pub fn with_declaration(mut self, declaration: bool) -> Self {
        self.declaration = declaration;
        self
    }

    /// Establece la indentación (`None` para no indentar).
    pub fn with_indent(mut self, indent: Option<&str>) -> Self {
        self.indent = indent.map(str::to_owned);
        self
    }
}

impl Default for XmlWriterOptions {
    /// Sin declaración y sin indentación.
    fn default() -> Self {
        Self {
            declaration: false,
            indent: None,
        }
    }
}

pub(crate) fn write_node(node: &Node, options: &XmlWriterOptions) -> String {
    let mut out = String::with_capacity(4096);
    if options.declaration {
        out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>");
        if options.indent.is_some() {
            out.push('\n');
        }
    }
    write_element(&mut out, node, options.indent.as_deref(), 0);
    if options.indent.is_some() {
        out.push('\n');
    }
    out
}

fn write_element(out: &mut String, node: &Node, indent: Option<&str>, level: usize) {
    out.push('<');
    out.push_str(node.name());
    for (name, value) in node.attributes() {
        out.push(' ');
        out.push_str(name);
        out.push_str("=\"");
        escape_attribute(out, value);
        out.push('"');
    }
    let children = node.children();
    let value = node.value();
    if children.is_empty() && value.is_empty() {
        out.push_str("/>");
        return;
    }
    out.push('>');
    // con contenido mixto (texto e hijos) no se indenta para no alterar el texto
    let child_indent = if value.is_empty() { indent } else { None };
    for child in children {
        if let Some(indent) = child_indent {
            out.push('\n');
            push_indent(out, indent, level + 1);
        }
        write_element(out, child, child_indent, level + 1);
    }
    escape_text(out, value);
    if !children.is_empty() {
        if let Some(indent) = child_indent {
            out.push('\n');
            push_indent(out, indent, level);
        }
    }
    out.push_str("</");
    out.push_str(node.name());
    out.push('>');
}

fn push_indent(out: &mut String, indent: &str, level: usize) {
    for _ in 0..level {
        out.push_str(indent);
    }
}

/// Escapa un valor de atributo para usarlo entre comillas dobles.
///
/// Los caracteres de espacio `\t`, `\n` y `\r` se escriben como referencias de carácter
/// para que no se pierdan con la normalización de valores de atributo de XML.
pub(crate) fn escape_attribute(out: &mut String, value: &str) {
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\t' => out.push_str("&#9;"),
            '\n' => out.push_str("&#10;"),
            '\r' => out.push_str("&#13;"),
            _ => out.push(ch),
        }
    }
}

/// Escapa un contenido de texto.
pub(crate) fn escape_text(out: &mut String, value: &str) {
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\r' => out.push_str("&#13;"),
            _ => out.push(ch),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attrs;

    #[test]
    fn pretty_output() {
        let mut root = Node::with_attributes("r", attrs! {"a" => "1 & \"2\"\n"});
        root.add_child(Node::new("e"));
        root.add_child(Node::new("t")).set_value("x < y");
        let xml = root.to_xml();
        assert_eq!(
            xml,
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <r a=\"1 &amp; &quot;2&quot;&#10;\">\n  <e/>\n  <t>x &lt; y</t>\n</r>\n"
        );
    }

    #[test]
    fn compact_output_and_mixed_content() {
        let mut root = Node::new("r");
        root.set_value("text");
        root.add_child(Node::new("c")).add_child(Node::new("d"));
        assert_eq!(
            root.to_xml_with(&XmlWriterOptions::pretty().with_declaration(false)),
            "<r><c><d/></c>text</r>\n"
        );
        assert_eq!(
            root.to_xml_with(&XmlWriterOptions::compact()),
            "<r><c><d/></c>text</r>"
        );
    }
}
