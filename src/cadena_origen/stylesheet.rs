//! Compilación, enlace y ejecución de hojas de salida de texto.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use roxmltree::{Document, Node, NodeType};

use super::source::include_location;
use super::xpath::{Expr, Item, Name, Pattern, Value, Variables, xml_space};
use super::{CadenaOrigenError, XsltSource};

const XSL: &str = "http://www.w3.org/1999/XSL/Transform";
const XML: &str = "http://www.w3.org/XML/1998/namespace";

type CompileResult<T> = Result<T, String>;
type Body = Vec<Instruction>;
type Binding = (Name, Option<Expr>);
type Parameters = Vec<Binding>;

enum Instruction {
    Text(String),
    Value(Expr),
    Apply(Option<Expr>, Parameters),
    Call(Name, Parameters),
    ForEach(Expr, Body),
    If(Expr, Body),
    Choose(Vec<(Expr, Body)>, Body),
}

struct Template {
    name: Option<Name>,
    patterns: Vec<Pattern>,
    priority: Option<f64>,
    params: Parameters,
    body: Body,
}

enum Component {
    Include(String),
    Output(bool),
    Template(Arc<Template>),
}

#[derive(Default)]
pub(super) struct Cache {
    files: HashMap<String, Arc<Vec<Component>>>,
    stylesheets: HashMap<String, Arc<Stylesheet>>,
}

impl Cache {
    pub fn get(
        &mut self,
        source: &dyn XsltSource,
        location: &str,
    ) -> Result<Arc<Stylesheet>, CadenaOrigenError> {
        if let Some(stylesheet) = self.stylesheets.get(location) {
            return Ok(Arc::clone(stylesheet));
        }
        let mut linker = Linker {
            source,
            cache: self,
            active: Vec::new(),
            output: false,
            templates: Vec::new(),
        };
        linker.include(location)?;
        if !linker.output {
            return Err(unsupported(
                location,
                "se requiere xsl:output method=\"text\"",
            ));
        }
        let stylesheet =
            Stylesheet::link(linker.templates).map_err(|err| unsupported(location, err))?;
        let stylesheet = Arc::new(stylesheet);
        self.stylesheets
            .insert(location.to_owned(), Arc::clone(&stylesheet));
        Ok(stylesheet)
    }
}

struct Linker<'a> {
    source: &'a dyn XsltSource,
    cache: &'a mut Cache,
    active: Vec<String>,
    output: bool,
    templates: Vec<Arc<Template>>,
}

impl Linker<'_> {
    fn include(&mut self, location: &str) -> Result<(), CadenaOrigenError> {
        if self.active.iter().any(|active| active == location) {
            return Err(CadenaOrigenError::IncludeCycle(location.to_owned()));
        }
        if self.active.len() >= 64 {
            return Err(unsupported(location, "demasiados niveles de xsl:include"));
        }
        let components = if let Some(file) = self.cache.files.get(location) {
            Arc::clone(file)
        } else {
            let raw = self
                .source
                .get(location)?
                .ok_or_else(|| CadenaOrigenError::MissingStylesheet(location.to_owned()))?;
            let document = Document::parse(&raw)
                .map_err(|err| CadenaOrigenError::StylesheetXml(location.to_owned(), err))?;
            let file = Arc::new(
                compile(document.root_element()).map_err(|err| unsupported(location, err))?,
            );
            self.cache
                .files
                .insert(location.to_owned(), Arc::clone(&file));
            file
        };
        self.active.push(location.to_owned());
        for component in components.iter() {
            match component {
                Component::Include(href) => self.include(&include_location(location, href)?)?,
                Component::Output(text) => self.output |= *text,
                Component::Template(template) => self.templates.push(Arc::clone(template)),
            }
        }
        self.active.pop();
        Ok(())
    }
}

fn unsupported(location: &str, detail: impl Into<String>) -> CadenaOrigenError {
    CadenaOrigenError::UnsupportedStylesheet(location.to_owned(), detail.into())
}

fn compile(root: Node<'_, '_>) -> CompileResult<Vec<Component>> {
    if !root.has_tag_name((XSL, "stylesheet")) && !root.has_tag_name((XSL, "transform")) {
        return Err("se esperaba xsl:stylesheet".to_owned());
    }
    attributes(root, &["version", "exclude-result-prefixes"])?;
    if !matches!(root.attribute("version"), Some("1.0" | "2.0")) {
        return Err("versión de XSLT no admitida".to_owned());
    }
    root.children()
        .filter(|child| child.is_element() || has_non_whitespace_text(*child))
        .map(|node| match instruction_name(node)? {
            "include" => {
                attributes(node, &["href"])?;
                empty(node)?;
                Ok(Component::Include(required(node, "href")?.to_owned()))
            }
            "output" => {
                attributes(
                    node,
                    &[
                        "method",
                        "version",
                        "encoding",
                        "indent",
                        "omit-xml-declaration",
                    ],
                )?;
                empty(node)?;
                if node
                    .attribute("encoding")
                    .is_some_and(|encoding| !encoding.eq_ignore_ascii_case("utf-8"))
                {
                    return Err("solo se admite salida UTF-8".to_owned());
                }
                match node.attribute("method") {
                    None => Ok(Component::Output(false)),
                    Some("text") => Ok(Component::Output(true)),
                    _ => Err("solo se admite xsl:output method=\"text\"".to_owned()),
                }
            }
            "template" => Ok(Component::Template(Arc::new(compile_template(node)?))),
            name => Err(format!("declaración XSLT no admitida: xsl:{name}")),
        })
        .collect()
}

fn compile_template(node: Node<'_, '_>) -> CompileResult<Template> {
    attributes(node, &["match", "name", "priority"])?;
    let name = node
        .attribute("name")
        .map(|name| Name::parse(name, node))
        .transpose()?;
    let patterns = node
        .attribute("match")
        .map(|pattern| {
            Pattern::compile(pattern, node)
                .map_err(|err| format!("patrón match={pattern:?}: {err}"))
        })
        .transpose()?
        .unwrap_or_default();
    if name.is_none() && patterns.is_empty() {
        return Err("xsl:template requiere name o match".to_owned());
    }
    let priority = node
        .attribute("priority")
        .map(|priority| {
            let priority = priority
                .parse::<f64>()
                .map_err(|_| "prioridad no válida".to_owned())?;
            if !priority.is_finite() || patterns.is_empty() {
                return Err("prioridad no válida".to_owned());
            }
            Ok(priority)
        })
        .transpose()?;

    let mut children = content(node).peekable();
    let mut params = Vec::new();
    while children
        .peek()
        .is_some_and(|child| child.has_tag_name((XSL, "param")))
    {
        let param = binding(children.next().expect("parámetro disponible"))?;
        insert_binding(&mut params, param)?;
    }
    let body = children
        .map(|child| instruction(child, 0))
        .collect::<CompileResult<_>>()?;

    Ok(Template {
        name,
        patterns,
        priority,
        params,
        body,
    })
}

fn body(node: Node<'_, '_>, depth: usize) -> CompileResult<Body> {
    if depth > 64 {
        return Err("demasiados niveles de instrucciones XSLT".to_owned());
    }
    content(node)
        .map(|child| instruction(child, depth))
        .collect()
}

fn instruction(node: Node<'_, '_>, depth: usize) -> CompileResult<Instruction> {
    if node.is_text() {
        return Ok(Instruction::Text(node.text().unwrap_or("").to_owned()));
    }
    Ok(match instruction_name(node)? {
        "text" => {
            attributes(node, &["disable-output-escaping"])?;
            if node.children().any(|child| child.is_element()) {
                return Err("xsl:text solo admite texto".to_owned());
            }
            Instruction::Text(
                node.children()
                    .filter(Node::is_text)
                    .filter_map(|child| child.text())
                    .collect(),
            )
        }
        "value-of" => {
            attributes(node, &["select", "disable-output-escaping"])?;
            empty(node)?;
            Instruction::Value(expr(node, "select")?)
        }
        "apply-templates" => {
            attributes(node, &["select"])?;
            let select = node
                .attribute("select")
                .map(|expr| Expr::compile(expr, node))
                .transpose()?;
            Instruction::Apply(select, with_params(node)?)
        }
        "call-template" => {
            attributes(node, &["name"])?;
            Instruction::Call(
                Name::parse(required(node, "name")?, node)?,
                with_params(node)?,
            )
        }
        "for-each" => {
            attributes(node, &["select"])?;
            Instruction::ForEach(expr(node, "select")?, body(node, depth + 1)?)
        }
        "if" => {
            attributes(node, &["test"])?;
            Instruction::If(expr(node, "test")?, body(node, depth + 1)?)
        }
        "choose" => {
            attributes(node, &[])?;
            let mut choices = Vec::new();
            let mut otherwise = None;
            for choice in content(node) {
                match instruction_name(choice)? {
                    "when" if otherwise.is_none() => {
                        attributes(choice, &["test"])?;
                        choices.push((expr(choice, "test")?, body(choice, depth + 1)?));
                    }
                    "otherwise" if otherwise.is_none() && !choices.is_empty() => {
                        attributes(choice, &[])?;
                        otherwise = Some(body(choice, depth + 1)?);
                    }
                    _ => {
                        return Err(
                            "xsl:choose requiere xsl:when y un xsl:otherwise final opcional"
                                .to_owned(),
                        );
                    }
                }
            }
            if choices.is_empty() {
                return Err("xsl:choose requiere xsl:when".to_owned());
            }
            Instruction::Choose(choices, otherwise.unwrap_or_default())
        }
        name => return Err(format!("instrucción XSLT no admitida: xsl:{name}")),
    })
}

fn insert_binding(params: &mut Parameters, binding: Binding) -> CompileResult<()> {
    if params.iter().any(|(name, _)| *name == binding.0) {
        return Err(format!("parámetro duplicado: {}", binding.0.local));
    }
    params.push(binding);
    Ok(())
}

fn with_params(node: Node<'_, '_>) -> CompileResult<Parameters> {
    let mut params = Vec::new();
    for child in content(node) {
        if !child.has_tag_name((XSL, "with-param")) {
            return Err("se esperaba xsl:with-param".to_owned());
        }
        insert_binding(&mut params, binding(child)?)?;
    }
    Ok(params)
}

fn binding(node: Node<'_, '_>) -> CompileResult<Binding> {
    attributes(node, &["name", "select"])?;
    empty(node)?;
    let name = Name::parse(required(node, "name")?, node)?;
    let value = node
        .attribute("select")
        .map(|select| Expr::compile(select, node))
        .transpose()?;
    Ok((name, value))
}

fn content<'a, 'xml>(node: Node<'a, 'xml>) -> impl Iterator<Item = Node<'a, 'xml>> {
    let preserve = node
        .ancestors()
        .find_map(|ancestor| ancestor.attribute((XML, "space")))
        == Some("preserve");
    node.children().filter(move |child| {
        child.is_element() || child.is_text() && (preserve || has_non_whitespace_text(*child))
    })
}

fn has_non_whitespace_text(node: Node<'_, '_>) -> bool {
    node.is_text() && node.text().is_some_and(|text| !text.chars().all(xml_space))
}

fn empty(node: Node<'_, '_>) -> CompileResult<()> {
    if content(node).next().is_some() {
        return Err(format!(
            "contenido no admitido en xsl:{}",
            node.tag_name().name()
        ));
    }
    Ok(())
}

fn instruction_name<'a>(node: Node<'a, '_>) -> CompileResult<&'a str> {
    if node.is_element() && node.tag_name().namespace() == Some(XSL) {
        return Ok(node.tag_name().name());
    }
    Err(if node.is_element() {
        format!("elemento literal no admitido: {}", node.tag_name().name())
    } else {
        "texto literal fuera de una plantilla".to_owned()
    })
}

fn attributes(node: Node<'_, '_>, accepted: &[&str]) -> CompileResult<()> {
    for attr in node.attributes() {
        match (attr.namespace(), attr.name()) {
            (None, name) if accepted.contains(&name) => {}
            (Some(XML), "space") if matches!(attr.value(), "default" | "preserve") => {}
            _ => {
                return Err(format!(
                    "atributo no admitido en xsl:{}: {}",
                    node.tag_name().name(),
                    attr.name()
                ));
            }
        }
    }
    Ok(())
}

fn required<'a>(node: Node<'a, '_>, name: &str) -> CompileResult<&'a str> {
    node.attribute(name)
        .ok_or_else(|| format!("falta el atributo {name} en xsl:{}", node.tag_name().name()))
}

fn expr(node: Node<'_, '_>, attr: &str) -> CompileResult<Expr> {
    Expr::compile(required(node, attr)?, node)
}

pub(super) struct Stylesheet {
    templates: Vec<Arc<Template>>,
    named: HashMap<Name, usize>,
    rules: Vec<Rule>,
    elements: HashMap<String, HashMap<String, Vec<usize>>>,
    other: Vec<usize>,
}

struct Rule {
    template: usize,
    pattern: usize,
    priority: f64,
}

impl Stylesheet {
    fn link(templates: Vec<Arc<Template>>) -> CompileResult<Self> {
        let mut named = HashMap::new();
        let mut rules = Vec::new();
        for (index, template) in templates.iter().enumerate() {
            if let Some(name) = &template.name {
                if named.insert(name.clone(), index).is_some() {
                    return Err(format!("plantilla nombrada duplicada: {}", name.local));
                }
            }
            rules.extend(
                template
                    .patterns
                    .iter()
                    .enumerate()
                    .map(|(pattern, rule)| Rule {
                        template: index,
                        pattern,
                        priority: template.priority.unwrap_or_else(|| rule.priority()),
                    }),
            );
        }
        for template in &templates {
            validate_calls(&template.body, &named)?;
        }

        rules.sort_by(|left, right| {
            right
                .priority
                .partial_cmp(&left.priority)
                .expect("prioridades finitas")
                .then_with(|| right.template.cmp(&left.template))
        });
        let mut elements: HashMap<String, HashMap<String, Vec<usize>>> = HashMap::new();
        let mut other = Vec::new();
        for (rank, rule) in rules.iter().enumerate() {
            let pattern = &templates[rule.template].patterns[rule.pattern];
            if let Some(name) = pattern.element_name() {
                elements
                    .entry(name.ns.clone().unwrap_or_default())
                    .or_default()
                    .entry(name.local.clone())
                    .or_default()
                    .push(rank);
            } else {
                other.push(rank);
            }
        }
        Ok(Self {
            templates,
            named,
            rules,
            elements,
            other,
        })
    }

    fn lookup(&self, item: Item<'_, '_>) -> Option<&Template> {
        let find = |ranks: &[usize]| {
            ranks.iter().copied().find(|&rank| {
                let rule = &self.rules[rank];
                self.templates[rule.template].patterns[rule.pattern].matches(item)
            })
        };
        let mut best = None;
        if let Item::Node(node) = item {
            if node.is_element() {
                let name = node.tag_name();
                best = self
                    .elements
                    .get(name.namespace().unwrap_or_default())
                    .and_then(|local| local.get(name.name()))
                    .and_then(|ranks| find(ranks));
            }
        }
        let other = find(&self.other);
        let rank = best.into_iter().chain(other).min()?;
        Some(&self.templates[self.rules[rank].template])
    }

    pub fn transform(&self, document: &Document<'_>) -> Result<String, CadenaOrigenError> {
        let mut evaluator = Evaluator {
            stylesheet: self,
            root: document.root(),
            output: String::new(),
        };
        evaluator
            .apply(Item::Node(evaluator.root), &Variables::new(), 0)
            .map_err(CadenaOrigenError::Evaluation)?;
        Ok(evaluator.output)
    }
}

fn validate_calls(body: &[Instruction], named: &HashMap<Name, usize>) -> CompileResult<()> {
    for op in body {
        match op {
            Instruction::Call(name, _) if !named.contains_key(name) => {
                return Err(format!("plantilla nombrada ausente: {}", name.local));
            }
            Instruction::ForEach(_, body) | Instruction::If(_, body) => {
                validate_calls(body, named)?
            }
            Instruction::Choose(branches, fallback) => {
                for (_, body) in branches {
                    validate_calls(body, named)?;
                }
                validate_calls(fallback, named)?;
            }
            _ => {}
        }
    }
    Ok(())
}

struct Evaluator<'a, 'xml> {
    stylesheet: &'a Stylesheet,
    root: Node<'a, 'xml>,
    output: String,
}

impl<'a, 'xml> Evaluator<'a, 'xml> {
    fn apply(
        &mut self,
        item: Item<'a, 'xml>,
        params: &Variables<'a, 'xml>,
        depth: usize,
    ) -> CompileResult<()> {
        if depth >= 256 {
            return Err("demasiados niveles de plantillas XSLT".to_owned());
        }
        if let Some(template) = self.stylesheet.lookup(item) {
            return self.template(template, item, params, depth + 1);
        }
        match item {
            Item::Node(node) => match node.node_type() {
                NodeType::Root | NodeType::Element => {
                    for child in node.children() {
                        self.apply(Item::Node(child), params, depth + 1)?;
                    }
                }
                NodeType::Text => self.output.push_str(node.text().unwrap_or("")),
                NodeType::PI | NodeType::Comment => {}
            },
            Item::Attribute { .. } => self.output.push_str(&item.string()),
        }
        Ok(())
    }

    fn template(
        &mut self,
        template: &'a Template,
        item: Item<'a, 'xml>,
        params: &Variables<'a, 'xml>,
        depth: usize,
    ) -> CompileResult<()> {
        if depth >= 256 {
            return Err("demasiados niveles de plantillas XSLT".to_owned());
        }
        let mut scope = Variables::with_capacity(template.params.len());
        for (name, default) in &template.params {
            let value = match params.iter().find(|(param, _)| *param == name) {
                Some((_, value)) => value.clone(),
                None => self.value(default.as_ref(), item, &scope)?,
            };
            scope.push((name, value));
        }
        self.run(&template.body, item, &scope, depth)
    }

    fn value(
        &self,
        expr: Option<&'a Expr>,
        item: Item<'a, 'xml>,
        scope: &Variables<'a, 'xml>,
    ) -> CompileResult<Value<'a, 'xml>> {
        expr.map_or(Ok(Value::String(Cow::Borrowed(""))), |expr| {
            expr.eval(item, self.root, scope)
        })
    }

    fn arguments(
        &self,
        bindings: &'a Parameters,
        item: Item<'a, 'xml>,
        scope: &Variables<'a, 'xml>,
    ) -> CompileResult<Variables<'a, 'xml>> {
        bindings
            .iter()
            .map(|(name, expr)| Ok((name, self.value(expr.as_ref(), item, scope)?)))
            .collect()
    }

    fn run(
        &mut self,
        body: &'a [Instruction],
        item: Item<'a, 'xml>,
        scope: &Variables<'a, 'xml>,
        depth: usize,
    ) -> CompileResult<()> {
        let root = self.root;
        let eval = |expr: &'a Expr| expr.eval(item, root, scope);
        for op in body {
            match op {
                Instruction::Text(text) => self.output.push_str(text),
                Instruction::Value(value) => self.output.push_str(&eval(value)?.string()),
                Instruction::Apply(select, bindings) => {
                    let params = self.arguments(bindings, item, scope)?;
                    if let Some(select) = select {
                        for node in eval(select)?.nodes()? {
                            self.apply(node, &params, depth)?;
                        }
                    } else if let Item::Node(node) = item {
                        for child in node.children() {
                            self.apply(Item::Node(child), &params, depth)?;
                        }
                    }
                }
                Instruction::Call(name, bindings) => {
                    let params = self.arguments(bindings, item, scope)?;
                    let template = &self.stylesheet.templates[self.stylesheet.named[name]];
                    self.template(template, item, &params, depth + 1)?;
                }
                Instruction::ForEach(select, body) => {
                    for node in eval(select)?.nodes()? {
                        self.run(body, node, scope, depth)?;
                    }
                }
                Instruction::If(test, body) => {
                    if eval(test)?.boolean() {
                        self.run(body, item, scope, depth)?;
                    }
                }
                Instruction::Choose(choices, fallback) => {
                    let mut branch = fallback;
                    for (test, body) in choices {
                        if eval(test)?.boolean() {
                            branch = body;
                            break;
                        }
                    }
                    self.run(branch, item, scope, depth)?;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cadena_origen::bundled::STYLESHEETS;

    #[test]
    fn se_pueden_compilar_todas_las_hojas_del_espejo() {
        assert!(STYLESHEETS.windows(2).all(|pair| pair[0].0 < pair[1].0));
        for (location, text) in STYLESHEETS {
            let document = Document::parse(text).unwrap();
            for part in
                compile(document.root_element()).unwrap_or_else(|err| panic!("{location}: {err}"))
            {
                if let Component::Include(href) = part {
                    let key = include_location(location, &href).unwrap();
                    assert!(
                        STYLESHEETS
                            .binary_search_by_key(&key.as_str(), |(url, _)| *url)
                            .is_ok(),
                        "include de {location}: {href}"
                    );
                }
            }
        }
    }
}
