//! Compilación y evaluación del subconjunto de XPath usado por el SAT.

use std::borrow::Cow;

use roxmltree::{Node, NodeType};

pub(super) fn xml_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\r' | '\n')
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct Name {
    pub ns: Option<String>,
    pub local: String,
}

impl Name {
    pub fn parse(value: &str, site: Node<'_, '_>) -> Result<Self, String> {
        let (prefix, local) = value
            .split_once(':')
            .map_or((None, value), |(prefix, local)| (Some(prefix), local));
        if !ncname(local) || prefix.is_some_and(|prefix| !ncname(prefix)) {
            return Err(format!("nombre no admitido: {value}"));
        }
        Ok(Self {
            ns: prefix.map(|prefix| namespace(site, prefix)).transpose()?,
            local: local.to_owned(),
        })
    }
}

fn namespace(site: Node<'_, '_>, prefix: &str) -> Result<String, String> {
    site.lookup_namespace_uri(Some(prefix))
        .map(str::to_owned)
        .ok_or_else(|| format!("prefijo sin declaración: {prefix}"))
}

fn ncname(value: &str) -> bool {
    let mut chars = value.chars();
    chars.next().is_some_and(name_start) && chars.all(name_char)
}

fn name_start(c: char) -> bool {
    c == '_' || c.is_alphabetic()
}

fn name_char(c: char) -> bool {
    name_start(c) || c.is_ascii_digit() || matches!(c, '-' | '.')
}

#[derive(Clone, Copy)]
pub(super) enum Item<'a, 'xml> {
    Node(Node<'a, 'xml>),
    Attribute { owner: Node<'a, 'xml>, index: usize },
}

impl<'a, 'xml> Item<'a, 'xml> {
    fn order(self) -> (u32, usize) {
        match self {
            Self::Node(node) => (node.id().get(), 0),
            Self::Attribute { owner, index } => (owner.id().get(), 1 + index),
        }
    }

    fn parent(self) -> Option<Self> {
        match self {
            Self::Node(node) => node.parent().map(Self::Node),
            Self::Attribute { owner, .. } => Some(Self::Node(owner)),
        }
    }

    pub fn string(self) -> Cow<'a, str> {
        match self {
            Self::Node(node) => match node.node_type() {
                NodeType::Root | NodeType::Element => Cow::Owned(
                    node.descendants()
                        .filter(Node::is_text)
                        .filter_map(|child| child.text())
                        .collect(),
                ),
                NodeType::PI => Cow::Borrowed(node.pi().and_then(|pi| pi.value).unwrap_or("")),
                NodeType::Text | NodeType::Comment => Cow::Borrowed(node.text().unwrap_or("")),
            },
            Self::Attribute { owner, index } => Cow::Borrowed(
                owner
                    .attributes()
                    .nth(index)
                    .expect("atributo existente")
                    .value(),
            ),
        }
    }
}

pub(super) type Variables<'a, 'xml> = Vec<(&'a Name, Value<'a, 'xml>)>;

#[derive(Clone)]
pub(super) enum Value<'a, 'xml> {
    Nodes(Vec<Item<'a, 'xml>>),
    String(Cow<'a, str>),
    Number(f64),
    Boolean(bool),
}

impl<'a, 'xml> Value<'a, 'xml> {
    pub fn nodes(self) -> Result<Vec<Item<'a, 'xml>>, String> {
        match self {
            Self::Nodes(nodes) => Ok(nodes),
            _ => Err("se esperaba un conjunto de nodos".to_owned()),
        }
    }

    pub fn boolean(&self) -> bool {
        match self {
            Self::Nodes(nodes) => !nodes.is_empty(),
            Self::String(text) => !text.is_empty(),
            Self::Number(value) => *value != 0.0 && !value.is_nan(),
            Self::Boolean(value) => *value,
        }
    }

    pub fn string(&self) -> Cow<'_, str> {
        match self {
            Self::Nodes(nodes) => nodes
                .first()
                .map_or(Cow::Borrowed(""), |item| item.string()),
            Self::String(text) => Cow::Borrowed(text),
            Self::Number(n) if *n == 0.0 => Cow::Borrowed("0"),
            Self::Number(n) if *n == f64::INFINITY => Cow::Borrowed("Infinity"),
            Self::Number(n) if *n == f64::NEG_INFINITY => Cow::Borrowed("-Infinity"),
            Self::Number(n) => Cow::Owned(n.to_string()),
            Self::Boolean(value) => Cow::Borrowed(if *value { "true" } else { "false" }),
        }
    }

    fn number(&self) -> f64 {
        match self {
            Self::Number(n) => *n,
            Self::Boolean(value) => f64::from(*value),
            _ => xpath_number(&self.string()),
        }
    }
}

fn xpath_number(value: &str) -> f64 {
    let value = value.trim_matches(xml_space);
    if !value
        .trim_start_matches('-')
        .bytes()
        .all(|b| b.is_ascii_digit() || b == b'.')
    {
        return f64::NAN;
    }
    value.parse().unwrap_or(f64::NAN)
}

#[derive(Clone, Copy)]
enum Binary {
    Equal,
    Less,
    Subtract,
}

impl Binary {
    fn compare(self, left: &Value<'_, '_>, right: &Value<'_, '_>) -> bool {
        match (self, left, right) {
            (Self::Equal, Value::Boolean(_), _) | (Self::Equal, _, Value::Boolean(_)) => {
                left.boolean() == right.boolean()
            }
            (_, Value::Nodes(nodes), _) => nodes
                .iter()
                .any(|node| self.compare(&Value::String(node.string()), right)),
            (_, _, Value::Nodes(nodes)) => nodes
                .iter()
                .any(|node| self.compare(left, &Value::String(node.string()))),
            (Self::Equal, Value::String(left), Value::String(right)) => left == right,
            (Self::Equal, _, _) => left.number() == right.number(),
            (Self::Less, _, _) => left.number() < right.number(),
            (Self::Subtract, _, _) => unreachable!(),
        }
    }
}

#[derive(Clone, Copy)]
enum Function {
    String,
    NormalizeSpace,
    StringLength,
    Concat,
    Substring,
    SubstringAfter,
    Translate,
}

impl Function {
    fn parse(name: &str, count: usize) -> Result<Self, String> {
        let function = match (name, count) {
            ("string", 0..=1) => Self::String,
            ("normalize-space", 0..=1) => Self::NormalizeSpace,
            ("string-length", 0..=1) => Self::StringLength,
            ("concat", 2..) => Self::Concat,
            ("substring", 2..=3) => Self::Substring,
            ("substring-after", 2) => Self::SubstringAfter,
            ("translate", 3) => Self::Translate,
            _ => {
                return Err(format!(
                    "función XPath o aridad no admitida: {name}/{count}"
                ));
            }
        };
        Ok(function)
    }

    fn eval<'a, 'xml>(
        self,
        mut args: Vec<Value<'a, 'xml>>,
        current: Item<'a, 'xml>,
    ) -> Value<'a, 'xml> {
        if args.is_empty() {
            args.push(Value::String(current.string()));
        }
        if matches!(self, Self::String) {
            let value = args.pop().expect("argumento de string()");
            let text = match value {
                Value::String(text) => text,
                Value::Nodes(nodes) => nodes
                    .first()
                    .map_or(Cow::Borrowed(""), |item| item.string()),
                _ => Cow::Owned(value.string().into_owned()),
            };
            return Value::String(text);
        }
        let first = args[0].string();
        let text = match self {
            Self::String => unreachable!(),
            Self::NormalizeSpace => {
                let mut output = String::with_capacity(first.len());
                for word in first.split(xml_space).filter(|word| !word.is_empty()) {
                    if !output.is_empty() {
                        output.push(' ');
                    }
                    output.push_str(word);
                }
                output
            }
            Self::StringLength => return Value::Number(first.chars().count() as f64),
            Self::Concat => args.iter().map(|arg| arg.string()).collect(),
            Self::Substring => {
                let start = xpath_round(args[1].number());
                let end = args
                    .get(2)
                    .map_or(f64::INFINITY, |len| start + xpath_round(len.number()));
                first
                    .chars()
                    .enumerate()
                    .filter_map(|(index, ch)| {
                        let position = (index + 1) as f64;
                        (position >= start && position < end).then_some(ch)
                    })
                    .collect()
            }
            Self::SubstringAfter => {
                let needle = args[1].string();
                first
                    .split_once(needle.as_ref())
                    .map_or("", |(_, tail)| tail)
                    .to_owned()
            }
            Self::Translate => {
                let from = args[1].string();
                let to: Vec<_> = args[2].string().chars().collect();
                first
                    .chars()
                    .filter_map(
                        |ch| match from.chars().position(|candidate| candidate == ch) {
                            Some(index) => to.get(index).copied(),
                            None => Some(ch),
                        },
                    )
                    .collect()
            }
        };
        Value::String(Cow::Owned(text))
    }
}

fn xpath_round(number: f64) -> f64 {
    let lower = number.floor();
    if number - lower >= 0.5 {
        lower + 1.0
    } else {
        lower
    }
}

#[derive(PartialEq)]
enum Axis {
    Child,
    Attribute,
}

enum Test {
    Name(Name),
    Namespace(String),
    AnyName,
    Node,
    Text,
    Comment,
    ProcessingInstruction,
}

struct Step {
    axis: Axis,
    test: Test,
    descendant: bool,
}

impl Step {
    fn matches(&self, item: Item<'_, '_>) -> bool {
        let name = match (item, &self.axis) {
            (Item::Attribute { owner, index }, Axis::Attribute) => {
                let attr = owner.attributes().nth(index).expect("atributo existente");
                (attr.namespace(), attr.name())
            }
            (Item::Node(node), Axis::Child) => {
                match self.test {
                    Test::Node => return true,
                    Test::Text => return node.is_text(),
                    Test::Comment => return node.is_comment(),
                    Test::ProcessingInstruction => return node.is_pi(),
                    _ if !node.is_element() => return false,
                    _ => {}
                }
                (node.tag_name().namespace(), node.tag_name().name())
            }
            _ => return false,
        };

        match &self.test {
            Test::Name(expected) => (expected.ns.as_deref(), expected.local.as_str()) == name,
            Test::Namespace(uri) => Some(uri.as_str()) == name.0,
            Test::AnyName | Test::Node => true,
            _ => false,
        }
    }

    fn select<'a, 'xml>(&self, node: Node<'a, 'xml>, output: &mut Vec<Item<'a, 'xml>>) {
        match self.axis {
            Axis::Child => output.extend(
                node.children()
                    .map(Item::Node)
                    .filter(|item| self.matches(*item)),
            ),
            Axis::Attribute => {
                output.extend(node.attributes().enumerate().filter_map(|(index, _)| {
                    let item = Item::Attribute { owner: node, index };
                    self.matches(item).then_some(item)
                }))
            }
        }
    }
}

pub(super) struct Pattern {
    absolute: bool,
    steps: Vec<Step>,
}

impl Pattern {
    pub fn compile(pattern: &str, site: Node<'_, '_>) -> Result<Vec<Self>, String> {
        let mut parser = Parser::new(pattern, site);
        let mut rules = Vec::new();
        loop {
            let descendant = parser.take("//");
            let absolute = descendant || parser.take("/");
            let steps = if absolute
                && !descendant
                && (parser.rest.is_empty() || parser.rest.starts_with('|'))
            {
                Vec::new()
            } else {
                parser.steps(descendant)?
            };
            rules.push(Self { absolute, steps });
            if !parser.take("|") {
                break;
            }
        }
        parser.end()?;
        Ok(rules)
    }

    pub fn element_name(&self) -> Option<&Name> {
        match self.steps.last()? {
            Step {
                axis: Axis::Child,
                test: Test::Name(name),
                ..
            } => Some(name),
            _ => None,
        }
    }

    pub fn priority(&self) -> f64 {
        if self.absolute || self.steps.len() != 1 {
            return 0.5;
        }
        match self.steps[0].test {
            Test::Name(_) => 0.0,
            Test::Namespace(_) => -0.25,
            _ => -0.5,
        }
    }

    pub fn matches(&self, item: Item<'_, '_>) -> bool {
        self.matches_steps(item, &self.steps)
    }

    fn matches_steps(&self, item: Item<'_, '_>, steps: &[Step]) -> bool {
        let Some((last, previous)) = steps.split_last() else {
            return matches!(item, Item::Node(node) if node.is_root());
        };
        if !last.matches(item) {
            return false;
        }
        let Some(parent) = item.parent() else {
            return false;
        };
        if previous.is_empty() && !self.absolute {
            return true;
        }
        if last.descendant {
            std::iter::successors(Some(parent), |item| item.parent())
                .any(|item| self.matches_steps(item, previous))
        } else {
            self.matches_steps(parent, previous)
        }
    }
}

pub(super) struct Expr(Expression);

enum Expression {
    Current,
    Root,
    Variable(Name),
    Literal(String),
    Number(f64),
    Path(Box<Expression>, Vec<Step>),
    Function(Function, Vec<Expression>),
    Binary(Binary, Box<Expression>, Box<Expression>),
}

impl Expr {
    pub fn compile(expression: &str, site: Node<'_, '_>) -> Result<Self, String> {
        let compile = || {
            let mut parser = Parser::new(expression, site);
            let expression = parser.expression(0)?;
            parser.end()?;
            Ok(Self(expression))
        };
        compile().map_err(|err: String| format!("XPath {expression:?}: {err}"))
    }

    pub fn eval<'a, 'xml>(
        &'a self,
        current: Item<'a, 'xml>,
        root: Node<'a, 'xml>,
        variables: &Variables<'a, 'xml>,
    ) -> Result<Value<'a, 'xml>, String> {
        self.0.eval(current, root, variables)
    }
}

impl Expression {
    fn eval<'a, 'xml>(
        &'a self,
        current: Item<'a, 'xml>,
        root: Node<'a, 'xml>,
        variables: &Variables<'a, 'xml>,
    ) -> Result<Value<'a, 'xml>, String> {
        let eval = |expr: &'a Self| expr.eval(current, root, variables);
        Ok(match self {
            Self::Current => Value::Nodes(vec![current]),
            Self::Root => Value::Nodes(vec![Item::Node(root)]),
            Self::Variable(name) => variables
                .iter()
                .find(|(binding, _)| *binding == name)
                .map(|(_, value)| value.clone())
                .ok_or_else(|| format!("variable XPath sin valor: ${}", name.local))?,
            Self::Literal(text) => Value::String(Cow::Borrowed(text)),
            Self::Number(n) => Value::Number(*n),
            Self::Path(base, steps) => {
                let mut nodes = eval(base)?.nodes()?;
                for step in steps {
                    let mut selected = Vec::new();
                    for item in nodes {
                        if let Item::Node(node) = item {
                            if step.descendant {
                                for descendant in node.descendants() {
                                    step.select(descendant, &mut selected);
                                }
                            } else {
                                step.select(node, &mut selected);
                            }
                        }
                    }
                    if step.descendant || selected.len() > 1 {
                        selected.sort_unstable_by_key(|item| item.order());
                        selected.dedup_by_key(|item| item.order());
                    }
                    nodes = selected;
                }
                Value::Nodes(nodes)
            }
            Self::Function(function, args) => {
                function.eval(args.iter().map(eval).collect::<Result<_, _>>()?, current)
            }
            Self::Binary(op, left, right) => {
                let left = eval(left)?;
                let right = eval(right)?;
                match op {
                    Binary::Subtract => Value::Number(left.number() - right.number()),
                    _ => Value::Boolean(op.compare(&left, &right)),
                }
            }
        })
    }
}

struct Parser<'site, 'xml, 'expr> {
    rest: &'expr str,
    site: Node<'site, 'xml>,
}

impl<'expr> Parser<'_, '_, 'expr> {
    fn new<'site, 'xml>(
        expression: &'expr str,
        site: Node<'site, 'xml>,
    ) -> Parser<'site, 'xml, 'expr> {
        Parser {
            rest: expression.trim_matches(xml_space),
            site,
        }
    }

    fn take(&mut self, token: &str) -> bool {
        if let Some(rest) = self.rest.strip_prefix(token) {
            self.rest = rest.trim_start_matches(xml_space);
            true
        } else {
            false
        }
    }

    fn require(&mut self, token: &str) -> Result<(), String> {
        if self.take(token) {
            Ok(())
        } else {
            Err(format!("se esperaba {token:?} en {:?}", self.rest))
        }
    }

    fn end(&self) -> Result<(), String> {
        if self.rest.is_empty() {
            Ok(())
        } else {
            Err(format!("sintaxis no admitida: {:?}", self.rest))
        }
    }

    fn expression(&mut self, depth: usize) -> Result<Expression, String> {
        if depth > 64 {
            return Err("expresión XPath demasiado anidada".to_owned());
        }
        let mut left = self.relational(depth)?;
        for _ in 0..64 {
            if !self.take("=") {
                return Ok(left);
            }
            let right = self.relational(depth)?;
            left = Expression::Binary(Binary::Equal, Box::new(left), Box::new(right));
        }
        Err("demasiadas comparaciones XPath".to_owned())
    }

    fn relational(&mut self, depth: usize) -> Result<Expression, String> {
        let mut left = self.additive(depth)?;
        for _ in 0..64 {
            if !self.take("<") {
                return Ok(left);
            }
            let right = self.additive(depth)?;
            left = Expression::Binary(Binary::Less, Box::new(left), Box::new(right));
        }
        Err("demasiadas comparaciones XPath".to_owned())
    }

    fn additive(&mut self, depth: usize) -> Result<Expression, String> {
        let mut left = self.path(depth)?;
        for _ in 0..64 {
            if !self.take("-") {
                return Ok(left);
            }
            let right = self.path(depth)?;
            left = Expression::Binary(Binary::Subtract, Box::new(left), Box::new(right));
        }
        Err("demasiadas operaciones XPath".to_owned())
    }

    fn path(&mut self, depth: usize) -> Result<Expression, String> {
        if self.take("//") {
            return Ok(Expression::Path(
                Box::new(Expression::Root),
                self.steps(true)?,
            ));
        }
        if self.take("/") {
            if self.starts_step() {
                return Ok(Expression::Path(
                    Box::new(Expression::Root),
                    self.steps(false)?,
                ));
            }
            return Ok(Expression::Root);
        }

        let base = if self.take("$") {
            Expression::Variable(Name::parse(self.name()?, self.site)?)
        } else if self.take("(") {
            let expression = self.expression(depth + 1)?;
            self.require(")")?;
            expression
        } else if let Some(quote @ ('"' | '\'')) = self.rest.chars().next() {
            let (value, rest) = self.rest[1..]
                .split_once(quote)
                .ok_or_else(|| "literal XPath sin cierre".to_owned())?;
            self.rest = rest.trim_start_matches(xml_space);
            Expression::Literal(value.to_owned())
        } else if self.rest.starts_with(|c: char| c.is_ascii_digit())
            || self
                .rest
                .strip_prefix('.')
                .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
        {
            let end = self
                .rest
                .find(|c: char| !(c.is_ascii_digit() || c == '.'))
                .unwrap_or(self.rest.len());
            let number = self.rest[..end]
                .parse()
                .map_err(|_| "número XPath no válido".to_owned())?;
            self.rest = self.rest[end..].trim_start_matches(xml_space);
            Expression::Number(number)
        } else if self.take(".") {
            Expression::Current
        } else if let Some(function) = self.function_start() {
            let mut args = Vec::new();
            if !self.take(")") {
                loop {
                    args.push(self.expression(depth + 1)?);
                    if !self.take(",") {
                        break;
                    }
                }
                self.require(")")?;
            }
            Expression::Function(Function::parse(function, args.len())?, args)
        } else {
            return Ok(Expression::Path(
                Box::new(Expression::Current),
                self.steps(false)?,
            ));
        };

        if self.take("//") {
            Ok(Expression::Path(Box::new(base), self.steps(true)?))
        } else if self.take("/") {
            Ok(Expression::Path(Box::new(base), self.steps(false)?))
        } else {
            Ok(base)
        }
    }

    fn function_start(&mut self) -> Option<&'expr str> {
        let saved = self.rest;
        if let Ok(name) = self.name() {
            if node_test(name).is_none() && self.take("(") {
                return Some(name);
            }
        }
        self.rest = saved;
        None
    }

    fn starts_step(&self) -> bool {
        self.rest
            .starts_with(|c| c == '@' || c == '*' || name_start(c))
    }

    fn steps(&mut self, mut descendant: bool) -> Result<Vec<Step>, String> {
        let mut steps = Vec::new();
        for _ in 0..64 {
            let axis = if self.take("@") {
                Axis::Attribute
            } else {
                Axis::Child
            };
            let test = if self.take("*") {
                Test::AnyName
            } else {
                let name = self.name()?;
                if let Some(prefix) = name.strip_suffix(':') {
                    self.require("*")?;
                    Test::Namespace(namespace(self.site, prefix)?)
                } else if self.take("(") {
                    self.require(")")?;
                    node_test(name)
                        .ok_or_else(|| format!("prueba de nodo no admitida: {name}()"))?
                } else {
                    Test::Name(Name::parse(name, self.site)?)
                }
            };
            steps.push(Step {
                axis,
                test,
                descendant,
            });

            descendant = self.take("//");
            if !descendant && !self.take("/") {
                return Ok(steps);
            }
        }
        Err("ruta XPath demasiado larga".to_owned())
    }

    fn name(&mut self) -> Result<&'expr str, String> {
        if !self.rest.starts_with(name_start) {
            return Err(format!("se esperaba un nombre XPath en {:?}", self.rest));
        }
        let end = self
            .rest
            .find(|c| c != ':' && !name_char(c))
            .unwrap_or(self.rest.len());
        let name = &self.rest[..end];
        self.rest = self.rest[end..].trim_start_matches(xml_space);
        Ok(name)
    }
}

fn node_test(name: &str) -> Option<Test> {
    match name {
        "node" => Some(Test::Node),
        "text" => Some(Test::Text),
        "comment" => Some(Test::Comment),
        "processing-instruction" => Some(Test::ProcessingInstruction),
        _ => None,
    }
}
