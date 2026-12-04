//! Lectura de XSD del SAT y construcción de un modelo simplificado de elementos.
//!
//! Solo se interpreta el subconjunto de XML Schema que usa el SAT: elementos locales,
//! `complexType` nombrados y anónimos, `sequence`/`choice`/`all` (anidados), `any`,
//! atributos, `simpleType` con `restriction`, `simpleContent` y `complexContent/extension`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use roxmltree::{Document, Node};

/// Espacio de nombres de XML Schema.
pub const XS: &str = "http://www.w3.org/2001/XMLSchema";

/// Resultado del generador: los errores son mensajes de texto.
pub type Result<T> = std::result::Result<T, String>;

/// Tipo simple (de un atributo o del contenido de texto de un elemento).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Value {
    /// Nombre del tipo nombrado más cercano (por ejemplo `tdCFDI:t_Importe`).
    pub type_name: Option<String>,
    /// Tipo base de XML Schema (por ejemplo `xs:decimal`).
    pub base: String,
    /// El tipo proviene de un catálogo del SAT (no se registran sus valores).
    pub catalog: bool,
    /// Patrones (cada uno debe coincidir con el valor completo).
    pub patterns: Vec<String>,
    /// Valores permitidos.
    pub enumeration: Vec<String>,
    pub length: Option<u32>,
    pub min_length: Option<u32>,
    pub max_length: Option<u32>,
    pub total_digits: Option<u32>,
    pub fraction_digits: Option<u32>,
    pub min_inclusive: Option<String>,
    pub max_inclusive: Option<String>,
    pub min_exclusive: Option<String>,
    pub max_exclusive: Option<String>,
    pub white_space: Option<String>,
}

/// Atributo de un elemento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute {
    pub name: String,
    pub required: bool,
    pub fixed: Option<String>,
    pub default: Option<String>,
    pub value: Value,
    pub doc: String,
}

/// Hijo de un elemento con su multiplicidad efectiva.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Child {
    pub element: ElementDef,
    pub min: u32,
    /// `None` significa ilimitado.
    pub max: Option<u32>,
    /// Índice del grupo `xs:choice` al que pertenece.
    pub choice: Option<usize>,
}

/// Grupo `xs:choice` con más de una alternativa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub min: u32,
    pub max: Option<u32>,
}

/// Definición de un elemento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElementDef {
    /// Nombre local (sin prefijo).
    pub local: String,
    pub doc: String,
    pub attributes: Vec<Attribute>,
    pub children: Vec<Child>,
    pub choices: Vec<Choice>,
    /// Acepta cualquier elemento hijo (`xs:any`).
    pub any: bool,
    /// Contenido de texto.
    pub text: Option<Value>,
}

impl ElementDef {
    fn new(local: &str) -> Self {
        Self {
            local: local.to_string(),
            doc: String::new(),
            attributes: Vec::new(),
            children: Vec::new(),
            choices: Vec::new(),
            any: false,
            text: None,
        }
    }

    /// Firma estructural (sin documentación) para decidir si dos elementos son iguales.
    pub fn signature(&self) -> String {
        fn strip(def: &ElementDef) -> ElementDef {
            let mut def = def.clone();
            def.doc.clear();
            for attribute in &mut def.attributes {
                attribute.doc.clear();
            }
            for child in &mut def.children {
                child.element = strip(&child.element);
            }
            def
        }
        format!("{:?}", strip(self))
    }

    /// El elemento solo es un contenedor de cualquier elemento (`cfdi:Complemento`).
    pub fn is_any_container(&self) -> bool {
        self.any && self.children.is_empty() && self.attributes.is_empty() && self.text.is_none()
    }

    /// El elemento solo tiene contenido de texto (sin atributos ni hijos).
    pub fn is_text_only(&self) -> bool {
        self.text.is_some() && self.attributes.is_empty() && self.children.is_empty() && !self.any
    }
}

/// Esquema cargado.
pub struct Schema {
    pub path: PathBuf,
    pub doc: &'static Document<'static>,
    pub target_namespace: String,
}

impl Schema {
    fn root(&self) -> Node<'static, 'static> {
        self.doc.root_element()
    }

    /// Nombres de los elementos globales.
    pub fn global_elements(&self) -> Vec<String> {
        xs_children(self.root(), "element")
            .filter_map(|node| node.attribute("name"))
            .map(str::to_string)
            .collect()
    }

    fn global(&self, tag: &'static str, name: &str) -> Option<Node<'static, 'static>> {
        xs_children(self.root(), tag).find(|node| node.attribute("name") == Some(name))
    }

    fn is_catalog(&self) -> bool {
        self.path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.to_ascii_lowercase().starts_with("cat"))
    }
}

/// Cargador de esquemas con caché.
pub struct Loader {
    schemas: BTreeMap<PathBuf, &'static Schema>,
}

impl Loader {
    pub fn new() -> Self {
        Self {
            schemas: BTreeMap::new(),
        }
    }

    /// Carga (o devuelve de la caché) el esquema en la ruta indicada.
    pub fn load(&mut self, path: &Path) -> Result<&'static Schema> {
        let path = normalize(path);
        if let Some(schema) = self.schemas.get(&path) {
            return Ok(schema);
        }
        let text = std::fs::read_to_string(&path)
            .map_err(|error| format!("no se pudo leer {}: {error}", path.display()))?;
        let text: &'static str = Box::leak(text.into_boxed_str());
        let doc = Document::parse(text)
            .map_err(|error| format!("XML inválido en {}: {error}", path.display()))?;
        let doc: &'static Document<'static> = Box::leak(Box::new(doc));
        let target_namespace = doc
            .root_element()
            .attribute("targetNamespace")
            .unwrap_or_default()
            .to_string();
        let schema: &'static Schema = Box::leak(Box::new(Schema {
            path: path.clone(),
            doc,
            target_namespace,
        }));
        self.schemas.insert(path, schema);
        Ok(schema)
    }

    /// Esquema que define el espacio de nombres indicado desde el esquema `from`.
    fn schema_for(&mut self, from: &'static Schema, namespace: &str) -> Result<&'static Schema> {
        if from.target_namespace == namespace {
            return Ok(from);
        }
        let import = xs_children(from.root(), "import")
            .find(|node| node.attribute("namespace") == Some(namespace))
            .ok_or_else(|| {
                format!(
                    "{}: no hay xs:import para el espacio de nombres {namespace}",
                    from.path.display()
                )
            })?;
        let location = import
            .attribute("schemaLocation")
            .ok_or_else(|| format!("{}: xs:import sin schemaLocation", from.path.display()))?;
        let path = from.path.parent().unwrap_or(Path::new("")).join(location);
        self.load(&path)
    }

    /// Construye la definición del elemento global indicado.
    pub fn global_element(&mut self, schema: &'static Schema, name: &str) -> Result<ElementDef> {
        let node = schema
            .global("element", name)
            .ok_or_else(|| format!("{}: no existe el elemento {name}", schema.path.display()))?;
        self.element(schema, node)
    }

    fn element(
        &mut self,
        schema: &'static Schema,
        node: Node<'static, 'static>,
    ) -> Result<ElementDef> {
        let name = node.attribute("name").ok_or_else(|| {
            format!(
                "{}: elemento sin nombre (xs:element ref no soportado)",
                schema.path.display()
            )
        })?;
        let mut def = ElementDef::new(name);
        def.doc = documentation(node);
        if let Some(type_name) = node.attribute("type") {
            let (namespace, local) = resolve_qname(node, type_name)?;
            if namespace == XS {
                def.text = Some(Value {
                    base: format!("xs:{local}"),
                    ..Value::default()
                });
            } else {
                let type_schema = self.schema_for(schema, &namespace)?;
                if let Some(complex) = type_schema.global("complexType", &local) {
                    self.complex_type(type_schema, complex, &mut def)?;
                    if def.doc.is_empty() {
                        def.doc = documentation(complex);
                    }
                } else {
                    def.text = Some(self.simple_ref(schema, node, type_name)?);
                }
            }
        } else if let Some(complex) = xs_child(node, "complexType") {
            self.complex_type(schema, complex, &mut def)?;
        } else if let Some(simple) = xs_child(node, "simpleType") {
            def.text = Some(self.simple_type(schema, simple)?);
        } else {
            // sin tipo: xs:anyType
            def.any = true;
        }
        Ok(def)
    }

    fn complex_type(
        &mut self,
        schema: &'static Schema,
        node: Node<'static, 'static>,
        def: &mut ElementDef,
    ) -> Result<()> {
        for child in node.children().filter(is_xs) {
            match child.tag_name().name() {
                "annotation" | "anyAttribute" => {}
                "sequence" | "choice" | "all" => {
                    self.particle(schema, child, 1, Some(1), None, def)?
                }
                "attribute" => def.attributes.push(self.attribute(schema, child)?),
                "simpleContent" => {
                    let derivation = child
                        .children()
                        .find(|node| is_xs(node) && node.tag_name().name() != "annotation")
                        .ok_or("simpleContent vacío")?;
                    let base = derivation
                        .attribute("base")
                        .ok_or("simpleContent sin base")?;
                    let mut value = self.simple_ref(schema, derivation, base)?;
                    if derivation.tag_name().name() == "restriction" {
                        apply_facets(derivation, &mut value)?;
                    }
                    def.text = Some(value);
                    for attribute in xs_children(derivation, "attribute") {
                        def.attributes.push(self.attribute(schema, attribute)?);
                    }
                }
                "complexContent" => {
                    let extension = xs_child(child, "extension")
                        .ok_or("complexContent sin xs:extension no soportado")?;
                    let base = extension.attribute("base").ok_or("extension sin base")?;
                    let (namespace, local) = resolve_qname(extension, base)?;
                    let base_schema = self.schema_for(schema, &namespace)?;
                    let base_node = base_schema
                        .global("complexType", &local)
                        .ok_or_else(|| format!("no existe el complexType {base}"))?;
                    self.complex_type(base_schema, base_node, def)?;
                    self.complex_type(schema, extension, def)?;
                }
                "extension" => {
                    // contenido de complexContent/extension (procesado por la rama anterior)
                }
                other => {
                    return Err(format!(
                        "{}: xs:{other} no soportado",
                        schema.path.display()
                    ));
                }
            }
        }
        Ok(())
    }

    fn particle(
        &mut self,
        schema: &'static Schema,
        node: Node<'static, 'static>,
        min_mul: u32,
        max_mul: Option<u32>,
        choice: Option<usize>,
        def: &mut ElementDef,
    ) -> Result<()> {
        let (min, max) = occurs(node)?;
        let min = min_mul * min;
        let max = multiply(max_mul, max);
        match node.tag_name().name() {
            "annotation" => {}
            "sequence" | "all" => {
                for child in node.children().filter(is_xs) {
                    self.particle(schema, child, min, max, choice, def)?;
                }
            }
            "choice" => {
                let branches: Vec<_> = node
                    .children()
                    .filter(|child| is_xs(child) && child.tag_name().name() != "annotation")
                    .collect();
                if branches.len() > 1 {
                    let id = def.choices.len();
                    def.choices.push(Choice { min, max });
                    for branch in branches {
                        self.particle(schema, branch, 0, max, Some(id), def)?;
                    }
                } else {
                    for branch in branches {
                        self.particle(schema, branch, min, max, choice, def)?;
                    }
                }
            }
            "element" => {
                let element = self.element(schema, node)?;
                if let Some(previous) = def
                    .children
                    .iter_mut()
                    .find(|c| c.element.local == element.local)
                {
                    if previous.element.signature() != element.signature() {
                        return Err(format!(
                            "{}: el elemento {} aparece dos veces con definiciones distintas en {}",
                            schema.path.display(),
                            element.local,
                            def.local
                        ));
                    }
                    previous.min += min;
                    previous.max = match (previous.max, max) {
                        (Some(a), Some(b)) => Some(a + b),
                        _ => None,
                    };
                } else {
                    def.children.push(Child {
                        element,
                        min,
                        max,
                        choice,
                    });
                }
            }
            "any" => def.any = true,
            other => {
                return Err(format!(
                    "{}: partícula xs:{other} no soportada",
                    schema.path.display()
                ));
            }
        }
        Ok(())
    }

    fn attribute(
        &mut self,
        schema: &'static Schema,
        node: Node<'static, 'static>,
    ) -> Result<Attribute> {
        let name = node
            .attribute("name")
            .ok_or_else(|| format!("{}: xs:attribute ref no soportado", schema.path.display()))?;
        let value = if let Some(type_name) = node.attribute("type") {
            self.simple_ref(schema, node, type_name)?
        } else if let Some(simple) = xs_child(node, "simpleType") {
            self.simple_type(schema, simple)?
        } else {
            Value {
                base: "xs:anySimpleType".to_string(),
                ..Value::default()
            }
        };
        Ok(Attribute {
            name: name.to_string(),
            required: node.attribute("use") == Some("required"),
            fixed: node.attribute("fixed").map(str::to_string),
            default: node.attribute("default").map(str::to_string),
            value,
            doc: documentation(node),
        })
    }

    /// Resuelve una referencia a un tipo simple.
    fn simple_ref(
        &mut self,
        schema: &'static Schema,
        context: Node<'static, 'static>,
        qname: &str,
    ) -> Result<Value> {
        let (namespace, local) = resolve_qname(context, qname)?;
        if namespace == XS {
            return Ok(Value {
                base: format!("xs:{local}"),
                ..Value::default()
            });
        }
        let type_schema = self.schema_for(schema, &namespace)?;
        let node = type_schema.global("simpleType", &local).ok_or_else(|| {
            format!(
                "{}: no existe el tipo simple {qname}",
                schema.path.display()
            )
        })?;
        let mut value = if type_schema.is_catalog() {
            // catálogo: solo se registra el nombre y el tipo base
            let base = xs_child(node, "restriction")
                .and_then(|restriction| restriction.attribute("base"))
                .and_then(|base| resolve_qname(node, base).ok())
                .filter(|(namespace, _)| namespace == XS)
                .map_or_else(
                    || "xs:string".to_string(),
                    |(_, local)| format!("xs:{local}"),
                );
            Value {
                base,
                catalog: true,
                ..Value::default()
            }
        } else {
            self.simple_type(type_schema, node)?
        };
        value.type_name = Some(qname.to_string());
        Ok(value)
    }

    fn simple_type(
        &mut self,
        schema: &'static Schema,
        node: Node<'static, 'static>,
    ) -> Result<Value> {
        let restriction = xs_child(node, "restriction").ok_or_else(|| {
            format!(
                "{}: xs:simpleType sin xs:restriction no soportado",
                schema.path.display()
            )
        })?;
        let mut value = if let Some(base) = restriction.attribute("base") {
            self.simple_ref(schema, restriction, base)?
        } else if let Some(simple) = xs_child(restriction, "simpleType") {
            self.simple_type(schema, simple)?
        } else {
            return Err("xs:restriction sin base".to_string());
        };
        apply_facets(restriction, &mut value)?;
        Ok(value)
    }
}

fn apply_facets(restriction: Node, value: &mut Value) -> Result<()> {
    let mut enumeration = Vec::new();
    let mut patterns = Vec::new();
    for facet in restriction.children().filter(is_xs) {
        let Some(facet_value) = facet.attribute("value") else {
            continue;
        };
        let number = || {
            facet_value
                .parse::<u32>()
                .map_err(|_| format!("faceta numérica inválida: {facet_value}"))
        };
        match facet.tag_name().name() {
            "enumeration" => enumeration.push(facet_value.to_string()),
            "pattern" => patterns.push(facet_value.to_string()),
            "length" => value.length = Some(number()?),
            "minLength" => value.min_length = Some(number()?),
            "maxLength" => value.max_length = Some(number()?),
            "totalDigits" => value.total_digits = Some(number()?),
            "fractionDigits" => value.fraction_digits = Some(number()?),
            "minInclusive" => value.min_inclusive = Some(facet_value.to_string()),
            "maxInclusive" => value.max_inclusive = Some(facet_value.to_string()),
            "minExclusive" => value.min_exclusive = Some(facet_value.to_string()),
            "maxExclusive" => value.max_exclusive = Some(facet_value.to_string()),
            "whiteSpace" => value.white_space = Some(facet_value.to_string()),
            other => return Err(format!("faceta xs:{other} no soportada")),
        }
    }
    if !enumeration.is_empty() {
        value.enumeration = enumeration;
    }
    if !patterns.is_empty() {
        value.patterns.push(patterns.join("|"));
    }
    Ok(())
}

fn occurs(node: Node) -> Result<(u32, Option<u32>)> {
    let min = match node.attribute("minOccurs") {
        None => 1,
        Some(value) => value
            .parse()
            .map_err(|_| format!("minOccurs inválido: {value}"))?,
    };
    let max = match node.attribute("maxOccurs") {
        None => Some(1),
        Some("unbounded") => None,
        Some(value) => Some(
            value
                .parse()
                .map_err(|_| format!("maxOccurs inválido: {value}"))?,
        ),
    };
    Ok((min, max))
}

fn multiply(a: Option<u32>, b: Option<u32>) -> Option<u32> {
    match (a, b) {
        (Some(0), _) | (_, Some(0)) => Some(0),
        (Some(a), Some(b)) => Some(a * b),
        _ => None,
    }
}

/// Texto de `xs:annotation/xs:documentation` con espacios normalizados.
pub fn documentation(node: Node) -> String {
    let mut parts = Vec::new();
    if let Some(annotation) = xs_child(node, "annotation") {
        for doc in xs_children(annotation, "documentation") {
            let text: String = doc
                .descendants()
                .filter(Node::is_text)
                .filter_map(|text| text.text())
                .collect();
            let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
            if !text.is_empty() {
                parts.push(text);
            }
        }
    }
    parts.join(" ")
}

fn resolve_qname(context: Node, qname: &str) -> Result<(String, String)> {
    let (prefix, local) = match qname.split_once(':') {
        Some((prefix, local)) => (Some(prefix), local),
        None => (None, qname),
    };
    let namespace = context
        .lookup_namespace_uri(prefix)
        .ok_or_else(|| format!("prefijo no declarado en {qname}"))?;
    Ok((namespace.to_string(), local.to_string()))
}

fn is_xs(node: &Node) -> bool {
    node.is_element() && node.tag_name().namespace() == Some(XS)
}

fn xs_children<'a, 'input>(
    node: Node<'a, 'input>,
    name: &'static str,
) -> impl Iterator<Item = Node<'a, 'input>> {
    node.children()
        .filter(move |child| is_xs(child) && child.tag_name().name() == name)
}

fn xs_child<'a, 'input>(node: Node<'a, 'input>, name: &'static str) -> Option<Node<'a, 'input>> {
    xs_children(node, name).next()
}

/// Normaliza una ruta eliminando componentes `..` y `.`.
fn normalize(path: &Path) -> PathBuf {
    let mut result = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::ParentDir => {
                result.pop();
            }
            std::path::Component::CurDir => {}
            other => result.push(other),
        }
    }
    result
}
