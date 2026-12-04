//! Emisión del código de Rust de un módulo.

use std::fmt::Write as _;

use super::config::Kind;
use super::model::{Module, TypeInfo, snake};
use super::xsd::{Attribute, Child, ElementDef, Result, Value};

/// Encabezado de todos los archivos generados.
pub const HEADER: &str = "// Código generado por `cargo run -p xtask -- elements`. No editar.\n";

const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// Métodos existentes en los elementos (inherentes o por `Deref` a `Node`) con los que
/// no deben colisionar los métodos generados.
const RESERVED: &[&str] = &[
    "new",
    "add_attributes",
    "set_attribute",
    "as_node",
    "as_node_mut",
    "name",
    "prefix",
    "local_name",
    "attributes",
    "attributes_mut",
    "attr",
    "get_attribute",
    "has_attribute",
    "remove_attribute",
    "value",
    "set_value",
    "children",
    "children_mut",
    "children_count",
    "children_order",
    "set_children_order",
    "add_child",
    "add_element",
    "remove_child",
    "remove_children_named",
    "retain_children",
    "clear_children",
    "first_child",
    "first_child_mut",
    "children_named",
    "children_named_mut",
    "get_or_add_child",
    "search_node",
    "search_node_mut",
    "search_nodes",
    "search_attribute",
    "descendants",
    "find_element",
    "get_or_add_element",
    "elements",
    "to_xml",
    "to_xml_with",
    "node",
    "node_mut",
    "from_node",
    "from_node_ref",
    "from_node_mut",
    "into_node",
    "child",
    "child_mut",
    "single_child_with",
    "new_child_with",
];

const KEYWORDS: &[&str] = &[
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where",
    "while", "async", "await", "dyn", "abstract", "become", "box", "do", "final", "macro",
    "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "gen",
];

/// Genera el archivo de un módulo.
pub fn module(module: &Module) -> Result<String> {
    let config = module.config;
    let mut out = String::new();
    out.push_str(HEADER);
    let roots: Vec<&TypeInfo> = module.types.iter().filter(|t| t.is_root).collect();
    let _ = writeln!(out, "//! {}.", config.title);
    out.push_str("//!\n");
    let _ = writeln!(
        out,
        "//! Elementos generados a partir del esquema XSD del SAT <{}>.",
        module.xsd_url
    );
    out.push_str("//!\n");
    out.push_str("//! | Dato | Valor |\n//! |---|---|\n");
    let _ = writeln!(out, "//! | Espacio de nombres | `{}` |", module.namespace);
    let _ = writeln!(out, "//! | Prefijo | `{}` |", module.prefix);
    let _ = writeln!(out, "//! | Esquema XSD | <{}> |", module.xsd_url);
    let _ = writeln!(out, "//! | Uso | {} |", kind_description(config.kind));
    let _ = writeln!(
        out,
        "//! | Elemento raíz | {} |",
        roots
            .iter()
            .map(|t| format!("[`{}`]", t.name))
            .collect::<Vec<_>>()
            .join(", ")
    );
    out.push('\n');
    out.push_str("#![allow(clippy::doc_lazy_continuation)]\n\n");
    out.push_str("@IMPORTS@");

    let _ = writeln!(out, "/// Espacio de nombres XML de {}.", config.title);
    let _ = writeln!(out, "pub const NAMESPACE: &str = {:?};", module.namespace);
    let _ = writeln!(out, "/// Prefijo canónico del SAT para {}.", config.title);
    let _ = writeln!(out, "pub const PREFIX: &str = {:?};", module.prefix);
    out.push_str("/// Ubicación pública del esquema XSD.\n");
    let _ = writeln!(out, "pub const XSD_LOCATION: &str = {:?};", module.xsd_url);
    out.push('\n');
    let _ = writeln!(out, "/// Metadatos del esquema de {}.", config.title);
    let _ = writeln!(
        out,
        "pub static SCHEMA: SchemaSpec = SchemaSpec {{ module: {:?}, title: {:?}, kind: SchemaKind::{}, prefix: PREFIX, namespace: NAMESPACE, xsd_location: XSD_LOCATION, roots: &[{}] }};\n",
        config.module,
        config.title,
        config.kind.variant(),
        roots
            .iter()
            .map(|t| format!("&{}", static_name(&t.name, "SPEC")))
            .collect::<Vec<_>>()
            .join(", ")
    );

    let mut body = String::new();
    for info in &module.types {
        element(module, info, &mut body)?;
    }
    // importaciones: solo las que se usan
    let mut spec_types = vec!["ElementSpec", "SchemaKind", "SchemaSpec", "ValueSpec"];
    for name in ["AttributeSpec", "ChildSpec", "ChoiceSpec"] {
        if body.contains(&format!("{name} {{")) {
            spec_types.push(name);
        }
    }
    spec_types.sort_unstable();
    let mut elements_items = vec!["define_element"];
    if body.contains("ElementChildren::") {
        elements_items.insert(0, "ElementChildren");
    }
    if body.contains("NodeWrapper") || body.contains(".node_mut()") || body.contains(".node()") {
        elements_items.insert(elements_items.len() - 1, "NodeWrapper");
    }
    let mut imports = format!(
        "use crate::elements::spec::{{{}}};\nuse crate::elements::{{{}}};\n",
        spec_types.join(", "),
        elements_items.join(", ")
    );
    if body.contains("IntoAttributes") {
        imports.push_str("use crate::nodes::IntoAttributes;\n");
    }
    imports.push('\n');
    Ok(out.replace("@IMPORTS@", &imports) + &body)
}

fn kind_description(kind: Kind) -> &'static str {
    match kind {
        Kind::Comprobante => "Comprobante fiscal digital por Internet",
        Kind::Timbre => {
            "Complemento del comprobante (`cfdi:Complemento`), lo agrega el PAC al timbrar"
        }
        Kind::Complemento => "Complemento del comprobante (`cfdi:Complemento`)",
        Kind::ComplementoConcepto => "Complemento de concepto (`cfdi:ComplementoConcepto`)",
        Kind::Retenciones => "Comprobante de retenciones e información de pagos",
        Kind::ComplementoRetenciones => {
            "Complemento del comprobante de retenciones (`retenciones:Complemento`)"
        }
    }
}

fn static_name(type_name: &str, suffix: &str) -> String {
    format!("{}_{suffix}", snake(type_name).to_uppercase())
}

fn fixed_attributes(module: &Module, info: &TypeInfo) -> Vec<(String, String)> {
    if !info.is_root {
        return Vec::new();
    }
    let mut fixed = vec![(format!("xmlns:{}", module.prefix), module.namespace.clone())];
    if matches!(module.config.kind, Kind::Comprobante | Kind::Retenciones) {
        fixed.push(("xmlns:xsi".to_string(), XSI.to_string()));
    }
    fixed.push((
        "xsi:schemaLocation".to_string(),
        format!("{} {}", module.namespace, module.xsd_url),
    ));
    for attribute in &info.def.attributes {
        if let Some(value) = &attribute.fixed {
            fixed.push((attribute.name.clone(), value.clone()));
        }
    }
    fixed
}

fn element(module: &Module, info: &TypeInfo, out: &mut String) -> Result<()> {
    let def = &info.def;
    let qname = module.qualified(&def.local);
    let fixed = fixed_attributes(module, info);

    // documentación
    let mut doc = Vec::new();
    doc.push(format!("Nodo `{qname}` ({}).", module.config.title));
    if !def.doc.is_empty() {
        doc.push(String::new());
        doc.push(md_text(&def.doc));
    }
    if !info.parents.is_empty() {
        doc.push(String::new());
        doc.push(format!(
            "Se usa dentro de: {}.",
            info.parents
                .iter()
                .map(|p| format!("[`{p}`]"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if !fixed.is_empty() {
        doc.push(String::new());
        doc.push(
            "Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, \
             la ubicación del esquema y la versión:"
                .to_string(),
        );
        doc.push(String::new());
        for (name, value) in &fixed {
            doc.push(format!("- `{name}=\"{value}\"`"));
        }
    }
    if !def.attributes.is_empty() {
        doc.push(String::new());
        doc.push("# Atributos".to_string());
        doc.push(String::new());
        doc.push("| Atributo | Uso | Tipo y restricciones | Descripción |".to_string());
        doc.push("|---|---|---|---|".to_string());
        for attribute in &def.attributes {
            doc.push(format!(
                "| `{}` | {} | {} | {} |",
                attribute.name,
                attribute_use(attribute),
                cell(&describe_value(&attribute.value)),
                cell(&md_text(&attribute.doc)),
            ));
        }
    }
    if let Some(text) = &def.text {
        doc.push(String::new());
        doc.push("# Contenido".to_string());
        doc.push(String::new());
        doc.push(format!(
            "El nodo tiene contenido de texto ({}); establécelo con `set_value`.",
            describe_value(text)
        ));
    }
    if !def.children.is_empty() || def.any {
        doc.push(String::new());
        doc.push("# Nodos hijos".to_string());
        doc.push(String::new());
        if !def.children.is_empty() {
            doc.push("| Nodo | Ocurrencias | Tipo |".to_string());
            doc.push("|---|---|---|".to_string());
            for child in &def.children {
                let child_type = module.type_of(&child.element);
                let mut occurs = occurs_text(child.min, child.max);
                if let Some(choice) = child.choice {
                    let _ = write!(occurs, ", opción {}", choice_letter(choice));
                }
                doc.push(format!(
                    "| `{}` | {} | [`{}`] |",
                    module.qualified(&child.element.local),
                    occurs,
                    child_type.name
                ));
            }
            for (index, choice) in def.choices.iter().enumerate() {
                doc.push(String::new());
                doc.push(format!(
                    "Los nodos de la opción {} son excluyentes entre sí (se usan {} de ellos).",
                    choice_letter(index),
                    occurs_text(choice.min, choice.max)
                ));
            }
        }
        if def.any {
            doc.push(String::new());
            doc.push(
                "Puede contener cualquier elemento (`xs:any`), por ejemplo un complemento; \
                 agrégalo con `add_element`."
                    .to_string(),
            );
        }
    }

    let spec = static_name(&info.name, "SPEC");
    let attributes_static = static_name(&info.name, "ATTRIBUTES");
    let children_static = static_name(&info.name, "CHILDREN");
    let attributes_ref = if def.attributes.is_empty() {
        "&[]".to_string()
    } else {
        format!("&{attributes_static}")
    };
    let children_ref = if def.children.is_empty() {
        "&[]".to_string()
    } else {
        format!("&{children_static}")
    };

    out.push_str("define_element! {\n");
    for line in &doc {
        if line.is_empty() {
            out.push_str("    ///\n");
        } else {
            let _ = writeln!(out, "    /// {line}");
        }
    }
    let _ = writeln!(out, "    pub struct {} = {:?};", info.name, qname);
    if !def.children.is_empty() {
        out.push_str("    order = [\n");
        for child in &def.children {
            let _ = writeln!(out, "        {:?},", module.qualified(&child.element.local));
        }
        out.push_str("    ];\n");
    }
    if !fixed.is_empty() {
        out.push_str("    fixed = [\n");
        for (name, value) in &fixed {
            let _ = writeln!(out, "        ({name:?}, {value:?}),");
        }
        out.push_str("    ];\n");
    }
    let _ = writeln!(
        out,
        "    spec = {spec}, attributes = {attributes_ref}, children = {children_ref};"
    );
    out.push_str("}\n\n");

    // métodos de hijos
    if !def.children.is_empty() {
        let _ = writeln!(out, "impl {} {{", info.name);
        for child in &def.children {
            child_methods(module, child, out)?;
        }
        out.push_str("}\n\n");
    }

    // metadatos
    if !def.attributes.is_empty() {
        let _ = writeln!(
            out,
            "static {attributes_static}: [AttributeSpec; {}] = [",
            def.attributes.len()
        );
        for attribute in &def.attributes {
            let _ = writeln!(
                out,
                "    AttributeSpec {{ name: {:?}, required: {}, fixed: {}, default: {}, value: {}, documentation: {:?} }},",
                attribute.name,
                attribute.required,
                option_str(attribute.fixed.as_deref()),
                option_str(attribute.default.as_deref()),
                value_literal(&attribute.value),
                attribute.doc,
            );
        }
        out.push_str("];\n\n");
    }
    if !def.children.is_empty() {
        let _ = writeln!(
            out,
            "static {children_static}: [ChildSpec; {}] = [",
            def.children.len()
        );
        for child in &def.children {
            let child_type = module.type_of(&child.element);
            let _ = writeln!(
                out,
                "    ChildSpec {{ name: {:?}, min_occurs: {}, max_occurs: {}, choice: {}, element: &{} }},",
                module.qualified(&child.element.local),
                child.min,
                option_u32(child.max),
                child
                    .choice
                    .map_or("None".to_string(), |c| format!("Some({c})")),
                static_name(&child_type.name, "SPEC"),
            );
        }
        out.push_str("];\n\n");
    }
    let choices = if def.choices.is_empty() {
        "&[]".to_string()
    } else {
        format!(
            "&[{}]",
            def.choices
                .iter()
                .map(|c| format!(
                    "ChoiceSpec {{ min_occurs: {}, max_occurs: {} }}",
                    c.min,
                    option_u32(c.max)
                ))
                .collect::<Vec<_>>()
                .join(", ")
        )
    };
    let text = def.text.as_ref().map_or("None".to_string(), |v| {
        format!("Some({})", value_literal(v))
    });
    let _ = writeln!(
        out,
        "static {spec}: ElementSpec = ElementSpec {{ name: {:?}, namespace: NAMESPACE, rust_type: {:?}, documentation: {:?}, attributes: {attributes_ref}, children: {children_ref}, choices: {choices}, any_children: {}, text: {text}, create: crate::elements::new_node::<{}> }};\n",
        qname, info.name, def.doc, def.any, info.name,
    );
    Ok(())
}

fn child_methods(module: &Module, child: &Child, out: &mut String) -> Result<()> {
    let child_def = &child.element;
    let child_type = &module.type_of(child_def).name;
    let qname = module.qualified(&child_def.local);
    let base = snake(&child_def.local);
    let multiple = child.max.is_none_or(|max| max > 1);
    let summary = first_sentence(&child_def.doc);
    let occurs = occurs_text(child.min, child.max);
    // si el nombre del hijo colisiona con un método existente (`name`, `value`...), el
    // método de lectura se llama `get_<hijo>`
    let getter = if RESERVED.contains(&base.as_str()) {
        format!("get_{base}")
    } else {
        ident(&base)
    };
    let mut names = vec![getter.clone(), format!("{base}_mut"), format!("add_{base}")];
    if multiple {
        names.push(format!("multi_{base}"));
        names.push(format!("iter_{base}"));
    }
    for name in &names {
        if RESERVED.contains(&name.as_str()) {
            return Err(format!(
                "{}: el método generado {name} colisiona con un método existente",
                module.config.module
            ));
        }
    }
    let doc_summary = |out: &mut String| {
        if !summary.is_empty() {
            out.push_str("    ///\n");
            let _ = writeln!(out, "    /// {summary}");
        }
    };

    if child_def.is_any_container() {
        let _ = writeln!(out, "    /// Nodo hijo `{qname}` ({occurs}), si existe.");
        doc_summary(out);
        let _ = writeln!(
            out,
            "    pub fn {getter}(&self) -> Option<&{child_type}> {{\n        ElementChildren::child(self)\n    }}\n"
        );
        let _ = writeln!(out, "    /// Nodo hijo `{qname}`, creándolo si no existe.");
        let _ = writeln!(
            out,
            "    pub fn {base}_mut(&mut self) -> &mut {child_type} {{\n        ElementChildren::child_mut(self)\n    }}\n"
        );
        let _ = writeln!(
            out,
            "    /// Agrega un elemento (por ejemplo un complemento) dentro de `{qname}`, creándolo si no existe,\n    /// y devuelve una referencia mutable al elemento agregado."
        );
        doc_summary(out);
        let _ = writeln!(
            out,
            "    pub fn add_{base}<E: NodeWrapper>(&mut self, element: E) -> &mut E {{\n        self.{base}_mut().node_mut().add_element(element)\n    }}\n"
        );
        return Ok(());
    }

    if child_def.is_text_only() {
        if multiple {
            let _ = writeln!(
                out,
                "    /// Agrega un nuevo nodo hijo `{qname}` ({occurs}) con el contenido de texto indicado."
            );
            doc_summary(out);
            let _ = writeln!(
                out,
                "    pub fn add_{base}(&mut self, value: impl Into<String>) -> &mut {child_type} {{\n        let mut element = {child_type}::default();\n        element.node_mut().set_value(value);\n        self.node_mut().add_element(element)\n    }}\n"
            );
            let _ = writeln!(
                out,
                "    /// Agrega varios nodos hijos `{qname}`, uno por cada texto."
            );
            let _ = writeln!(
                out,
                "    pub fn multi_{base}<V: Into<String>>(&mut self, values: impl IntoIterator<Item = V>) -> &mut Self {{\n        for value in values {{\n            self.add_{base}(value);\n        }}\n        self\n    }}\n"
            );
            let _ = writeln!(out, "    /// Itera sobre los nodos hijos `{qname}`.");
            let _ = writeln!(
                out,
                "    pub fn iter_{base}(&self) -> impl Iterator<Item = &{child_type}> {{\n        self.node().elements::<{child_type}>()\n    }}\n"
            );
        } else {
            let _ = writeln!(out, "    /// Nodo hijo `{qname}` ({occurs}), si existe.");
            doc_summary(out);
            let _ = writeln!(
                out,
                "    pub fn {getter}(&self) -> Option<&{child_type}> {{\n        ElementChildren::child(self)\n    }}\n"
            );
            let _ = writeln!(out, "    /// Nodo hijo `{qname}`, creándolo si no existe.");
            let _ = writeln!(
                out,
                "    pub fn {base}_mut(&mut self) -> &mut {child_type} {{\n        ElementChildren::child_mut(self)\n    }}\n"
            );
            let _ = writeln!(
                out,
                "    /// Establece el contenido de texto del nodo hijo `{qname}` (creándolo si no existe) y lo devuelve."
            );
            doc_summary(out);
            let _ = writeln!(
                out,
                "    pub fn add_{base}(&mut self, value: impl Into<String>) -> &mut {child_type} {{\n        let element = self.{base}_mut();\n        element.node_mut().set_value(value);\n        element\n    }}\n"
            );
        }
        return Ok(());
    }

    if multiple {
        let _ = writeln!(
            out,
            "    /// Agrega un nuevo nodo hijo `{qname}` ({occurs}) con los atributos indicados y lo devuelve."
        );
        doc_summary(out);
        let _ = writeln!(
            out,
            "    pub fn add_{base}(&mut self, attributes: impl IntoAttributes) -> &mut {child_type} {{\n        ElementChildren::new_child_with(self, attributes)\n    }}\n"
        );
        let _ = writeln!(
            out,
            "    /// Agrega varios nodos hijos `{qname}`, uno por cada conjunto de atributos."
        );
        let _ = writeln!(
            out,
            "    pub fn multi_{base}<A: IntoAttributes>(&mut self, items: impl IntoIterator<Item = A>) -> &mut Self {{\n        for attributes in items {{\n            self.add_{base}(attributes);\n        }}\n        self\n    }}\n"
        );
        let _ = writeln!(out, "    /// Itera sobre los nodos hijos `{qname}`.");
        let _ = writeln!(
            out,
            "    pub fn iter_{base}(&self) -> impl Iterator<Item = &{child_type}> {{\n        self.node().elements::<{child_type}>()\n    }}\n"
        );
    } else {
        let _ = writeln!(out, "    /// Nodo hijo `{qname}` ({occurs}), si existe.");
        doc_summary(out);
        let _ = writeln!(
            out,
            "    pub fn {getter}(&self) -> Option<&{child_type}> {{\n        ElementChildren::child(self)\n    }}\n"
        );
        let _ = writeln!(out, "    /// Nodo hijo `{qname}`, creándolo si no existe.");
        let _ = writeln!(
            out,
            "    pub fn {base}_mut(&mut self) -> &mut {child_type} {{\n        ElementChildren::child_mut(self)\n    }}\n"
        );
        let _ = writeln!(
            out,
            "    /// Obtiene (o crea) el nodo hijo `{qname}`, le agrega los atributos indicados y lo devuelve."
        );
        doc_summary(out);
        let _ = writeln!(
            out,
            "    pub fn add_{base}(&mut self, attributes: impl IntoAttributes) -> &mut {child_type} {{\n        ElementChildren::single_child_with(self, attributes)\n    }}\n"
        );
    }
    Ok(())
}

fn ident(name: &str) -> String {
    if KEYWORDS.contains(&name) {
        format!("r#{name}")
    } else {
        name.to_string()
    }
}

fn choice_letter(index: usize) -> char {
    (b'A' + u8::try_from(index % 26).unwrap_or(0)) as char
}

fn occurs_text(min: u32, max: Option<u32>) -> String {
    match (min, max) {
        (0, Some(1)) => "opcional".to_string(),
        (1, Some(1)) => "requerido".to_string(),
        (min, None) => format!("{min} o más"),
        (min, Some(max)) if min == max => format!("exactamente {min}"),
        (min, Some(max)) => format!("de {min} a {max}"),
    }
}

fn attribute_use(attribute: &Attribute) -> String {
    let mut text = if attribute.required {
        "requerido".to_string()
    } else {
        "opcional".to_string()
    };
    if let Some(fixed) = &attribute.fixed {
        let _ = write!(text, ", fijo {}", code(fixed));
    }
    if let Some(default) = &attribute.default {
        let _ = write!(text, ", por omisión {}", code(default));
    }
    text
}

/// Descripción de un tipo simple para la documentación.
fn describe_value(value: &Value) -> String {
    let mut parts = Vec::new();
    match &value.type_name {
        Some(name) if value.catalog => parts.push(format!("{} (catálogo)", code(name))),
        Some(name) => parts.push(format!("{} ({})", code(name), code(&value.base))),
        None => parts.push(code(&value.base)),
    }
    match (value.length, value.min_length, value.max_length) {
        (Some(length), _, _) => parts.push(format!("longitud {length}")),
        (None, Some(min), Some(max)) => parts.push(format!("longitud de {min} a {max}")),
        (None, Some(min), None) => parts.push(format!("longitud mínima {min}")),
        (None, None, Some(max)) => parts.push(format!("longitud máxima {max}")),
        (None, None, None) => {}
    }
    if let Some(digits) = value.total_digits {
        parts.push(format!("hasta {digits} dígitos"));
    }
    if let Some(digits) = value.fraction_digits {
        parts.push(format!("hasta {digits} decimales"));
    }
    if let Some(min) = &value.min_inclusive {
        parts.push(format!("mínimo {}", code(min)));
    }
    if let Some(min) = &value.min_exclusive {
        parts.push(format!("mayor que {}", code(min)));
    }
    if let Some(max) = &value.max_inclusive {
        parts.push(format!("máximo {}", code(max)));
    }
    if let Some(max) = &value.max_exclusive {
        parts.push(format!("menor que {}", code(max)));
    }
    if !value.enumeration.is_empty() {
        if value.enumeration.len() <= 30 {
            parts.push(format!(
                "valores: {}",
                value
                    .enumeration
                    .iter()
                    .map(|v| code(v))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        } else {
            parts.push(format!("{} valores posibles", value.enumeration.len()));
        }
    }
    for pattern in &value.patterns {
        parts.push(format!("patrón {}", code(pattern)));
    }
    parts.join("; ")
}

fn value_literal(value: &Value) -> String {
    let mut fields = Vec::new();
    if let Some(name) = &value.type_name {
        fields.push(format!("type_name: Some({name:?})"));
    }
    fields.push(format!("base: {:?}", value.base));
    if value.catalog {
        fields.push("catalog: true".to_string());
    }
    if !value.patterns.is_empty() {
        fields.push(format!("patterns: &{:?}", value.patterns));
    }
    if !value.enumeration.is_empty() {
        fields.push(format!("enumeration: &{:?}", value.enumeration));
    }
    let numbers = [
        ("length", value.length),
        ("min_length", value.min_length),
        ("max_length", value.max_length),
        ("total_digits", value.total_digits),
        ("fraction_digits", value.fraction_digits),
    ];
    for (name, number) in numbers {
        if let Some(number) = number {
            fields.push(format!("{name}: Some({number})"));
        }
    }
    let strings = [
        ("min_inclusive", &value.min_inclusive),
        ("max_inclusive", &value.max_inclusive),
        ("min_exclusive", &value.min_exclusive),
        ("max_exclusive", &value.max_exclusive),
        ("white_space", &value.white_space),
    ];
    for (name, text) in strings {
        if let Some(text) = text {
            fields.push(format!("{name}: Some({text:?})"));
        }
    }
    format!(
        "ValueSpec {{ {}, ..ValueSpec::DEFAULT }}",
        fields.join(", ")
    )
}

fn option_str(value: Option<&str>) -> String {
    value.map_or("None".to_string(), |v| format!("Some({v:?})"))
}

fn option_u32(value: Option<u32>) -> String {
    value.map_or("None".to_string(), |v| format!("Some({v})"))
}

/// Texto en un bloque de código en línea.
fn code(text: &str) -> String {
    if text.contains('`') {
        format!("`` {text} ``")
    } else {
        format!("`{text}`")
    }
}

/// Texto para una celda de tabla Markdown.
fn cell(text: &str) -> String {
    text.replace('|', "\\|")
}

/// Escapa texto libre (documentación del XSD) para Markdown/rustdoc.
fn md_text(text: &str) -> String {
    text.split(' ')
        .map(|word| {
            if word.starts_with("http://") || word.starts_with("https://") {
                let trimmed = word.trim_end_matches(['.', ',', ';', ')']);
                let rest = &word[trimmed.len()..];
                format!("<{trimmed}>{rest}")
            } else {
                let mut escaped = String::with_capacity(word.len());
                for ch in word.chars() {
                    match ch {
                        '<' => escaped.push_str("&lt;"),
                        '>' => escaped.push_str("&gt;"),
                        '[' | ']' | '*' | '`' | '\\' | '#' | '_' => {
                            escaped.push('\\');
                            escaped.push(ch);
                        }
                        _ => escaped.push(ch),
                    }
                }
                escaped
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Primera oración de la documentación (para los métodos de ayuda).
fn first_sentence(text: &str) -> String {
    let sentence = match text.find(". ") {
        Some(index) => &text[..=index],
        None => text,
    };
    md_text(sentence)
}

/// Genera `generated/mod.rs`.
pub fn index(modules: &[Module]) -> String {
    let mut out = String::new();
    out.push_str(HEADER);
    out.push_str("//! Módulos generados a partir de los XSD del SAT.\n\n");
    out.push_str("use crate::elements::spec::SchemaSpec;\n\n");
    for module in modules {
        let _ = writeln!(out, "pub mod {};", module.config.module);
    }
    out.push('\n');
    out.push_str(
        "/// Metadatos de todos los esquemas generados (CFDI, complementos y retenciones).\n",
    );
    out.push_str("pub static SCHEMAS: &[&SchemaSpec] = &[\n");
    for module in modules {
        let _ = writeln!(out, "    &{}::SCHEMA,", module.config.module);
    }
    out.push_str("];\n");
    out
}

/// Genera `generated/modules.md`: tabla de módulos incluida en la documentación de `elements`.
pub fn modules_table(modules: &[Module]) -> String {
    let mut out = String::new();
    out.push_str("| Módulo | Esquema | Prefijo | Espacio de nombres | Raíz | Uso |\n");
    out.push_str("|---|---|---|---|---|---|\n");
    for module in modules {
        let roots: Vec<String> = module
            .types
            .iter()
            .filter(|t| t.is_root)
            .map(|t| format!("[`{0}`]({1}::{0})", t.name, module.config.module))
            .collect();
        let _ = writeln!(
            out,
            "| [`{0}`]({0}) | {1} | `{2}` | `{3}` | {4} | {5} |",
            module.config.module,
            module.config.title,
            module.prefix,
            module.namespace,
            roots.join(", "),
            kind_short(module.config.kind),
        );
    }
    out
}

fn kind_short(kind: Kind) -> &'static str {
    match kind {
        Kind::Comprobante => "Comprobante",
        Kind::Timbre => "Timbre (PAC)",
        Kind::Complemento => "Complemento",
        Kind::ComplementoConcepto => "Complemento de concepto",
        Kind::Retenciones => "Retenciones",
        Kind::ComplementoRetenciones => "Complemento de retenciones",
    }
}

/// Verifica que un elemento no tenga construcciones que el generador no sepa representar.
pub fn check_definition(module: &str, def: &ElementDef) -> Result<()> {
    if def.any && def.text.is_some() {
        return Err(format!(
            "{module}: {} tiene xs:any y contenido de texto",
            def.local
        ));
    }
    for child in &def.children {
        check_definition(module, &child.element)?;
    }
    Ok(())
}
