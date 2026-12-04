//! Metadatos de los elementos tomados de los XSD del SAT.
//!
//! Cada elemento generado expone su especificación ([`ElementSpec`]) con sus atributos
//! ([`AttributeSpec`]), el tipo y las restricciones de cada valor ([`ValueSpec`]) y sus
//! hijos ([`ChildSpec`]) con su multiplicidad. Con esta información se puede hacer una
//! validación estructural en Rust puro, sin un validador de XSD.
//!
//! ```
//! use cfdiutils::elements::{Element, cfdi40};
//!
//! let spec = cfdi40::Comprobante::SPEC.unwrap();
//! assert_eq!(spec.name, "cfdi:Comprobante");
//! let total = spec.attribute("Total").unwrap();
//! assert!(total.required);
//! assert_eq!(total.value.type_name, Some("tdCFDI:t_Importe"));
//! let emisor = spec.child("cfdi:Emisor").unwrap();
//! assert_eq!((emisor.min_occurs, emisor.max_occurs), (1, Some(1)));
//! assert!(emisor.element.attribute("Rfc").unwrap().required);
//! ```

use crate::nodes::Node;

/// Tipo de un valor simple (atributo o contenido de texto) y sus restricciones (facetas).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ValueSpec {
    /// Nombre del tipo con nombre más cercano tal como aparece en el XSD
    /// (por ejemplo `tdCFDI:t_Importe` o `catCFDI:c_FormaPago`), si lo hay.
    pub type_name: Option<&'static str>,
    /// Tipo primitivo de XML Schema del que deriva (por ejemplo `xs:decimal`).
    pub base: &'static str,
    /// El tipo es un catálogo del SAT: sus valores no se incluyen (ver `type_name`).
    pub catalog: bool,
    /// Expresiones regulares (sintaxis de XML Schema) que el valor completo debe cumplir.
    ///
    /// Se deben cumplir todas; cada una puede tener alternativas separadas por `|`.
    pub patterns: &'static [&'static str],
    /// Valores permitidos (vacío: sin enumeración).
    pub enumeration: &'static [&'static str],
    /// Longitud exacta.
    pub length: Option<u32>,
    /// Longitud mínima.
    pub min_length: Option<u32>,
    /// Longitud máxima.
    pub max_length: Option<u32>,
    /// Cantidad máxima de dígitos.
    pub total_digits: Option<u32>,
    /// Cantidad máxima de decimales.
    pub fraction_digits: Option<u32>,
    /// Valor mínimo (inclusivo).
    pub min_inclusive: Option<&'static str>,
    /// Valor máximo (inclusivo).
    pub max_inclusive: Option<&'static str>,
    /// Valor mínimo (exclusivo).
    pub min_exclusive: Option<&'static str>,
    /// Valor máximo (exclusivo).
    pub max_exclusive: Option<&'static str>,
    /// Tratamiento de espacios: `preserve`, `replace` o `collapse`.
    pub white_space: Option<&'static str>,
}

impl ValueSpec {
    /// Valor sin restricciones de tipo `xs:string`.
    pub const DEFAULT: Self = Self {
        type_name: None,
        base: "xs:string",
        catalog: false,
        patterns: &[],
        enumeration: &[],
        length: None,
        min_length: None,
        max_length: None,
        total_digits: None,
        fraction_digits: None,
        min_inclusive: None,
        max_inclusive: None,
        min_exclusive: None,
        max_exclusive: None,
        white_space: None,
    };
}

impl Default for ValueSpec {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Atributo de un elemento.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct AttributeSpec {
    /// Nombre del atributo.
    pub name: &'static str,
    /// El atributo es requerido (`use="required"`).
    pub required: bool,
    /// Valor fijo (`fixed`), si lo tiene.
    pub fixed: Option<&'static str>,
    /// Valor por omisión (`default`), si lo tiene.
    pub default: Option<&'static str>,
    /// Tipo y restricciones del valor.
    pub value: ValueSpec,
    /// Descripción tomada del XSD.
    pub documentation: &'static str,
}

/// Hijo permitido de un elemento.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct ChildSpec {
    /// Nombre del hijo con prefijo (por ejemplo `cfdi:Emisor`).
    pub name: &'static str,
    /// Ocurrencias mínimas.
    ///
    /// Los hijos que forman parte de una opción ([`ChildSpec::choice`]) tienen mínimo `0`:
    /// la obligatoriedad se expresa en [`ChoiceSpec`].
    pub min_occurs: u32,
    /// Ocurrencias máximas (`None`: ilimitadas).
    pub max_occurs: Option<u32>,
    /// Índice en [`ElementSpec::choices`] si el hijo es una alternativa de un `xs:choice`.
    pub choice: Option<u8>,
    /// Especificación del elemento hijo.
    pub element: &'static ElementSpec,
}

/// Grupo de hijos excluyentes (`xs:choice`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ChoiceSpec {
    /// Cantidad mínima de alternativas que deben aparecer.
    pub min_occurs: u32,
    /// Cantidad máxima de alternativas (`None`: ilimitadas).
    pub max_occurs: Option<u32>,
}

/// Especificación de un elemento.
#[derive(Debug)]
#[non_exhaustive]
pub struct ElementSpec {
    /// Nombre con prefijo (por ejemplo `cfdi:Concepto`).
    pub name: &'static str,
    /// Espacio de nombres XML.
    pub namespace: &'static str,
    /// Nombre del tipo de Rust que lo representa.
    pub rust_type: &'static str,
    /// Descripción tomada del XSD.
    pub documentation: &'static str,
    /// Atributos en el orden del XSD.
    pub attributes: &'static [AttributeSpec],
    /// Hijos en el orden del XSD.
    pub children: &'static [ChildSpec],
    /// Grupos de hijos excluyentes.
    pub choices: &'static [ChoiceSpec],
    /// Acepta cualquier elemento hijo (`xs:any`), como `cfdi:Complemento`.
    pub any_children: bool,
    /// Tipo del contenido de texto, si el elemento lo tiene.
    pub text: Option<ValueSpec>,
    /// Crea un nodo vacío del elemento con sus atributos fijos y su orden de hijos.
    ///
    /// Permite crear nodos tipados de forma dinámica a partir de la especificación.
    pub create: fn() -> Node,
}

impl ElementSpec {
    /// Nombre local (sin prefijo).
    pub fn local_name(&self) -> &'static str {
        self.name
            .split_once(':')
            .map_or(self.name, |(_, local)| local)
    }

    /// Especificación de un atributo por nombre.
    pub fn attribute(&self, name: &str) -> Option<&'static AttributeSpec> {
        self.attributes
            .iter()
            .find(|attribute| attribute.name == name)
    }

    /// Especificación de un hijo por nombre con prefijo.
    pub fn child(&self, name: &str) -> Option<&'static ChildSpec> {
        self.children.iter().find(|child| child.name == name)
    }

    /// Especificación de un hijo por nombre local (sin importar el prefijo).
    pub fn child_by_local_name(&self, local_name: &str) -> Option<&'static ChildSpec> {
        self.children
            .iter()
            .find(|child| child.element.local_name() == local_name)
    }
}

/// Tipo de esquema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SchemaKind {
    /// Comprobante fiscal digital (CFDI).
    Comprobante,
    /// Timbre fiscal digital (lo agrega el PAC dentro de `cfdi:Complemento`).
    Timbre,
    /// Complemento del comprobante (`cfdi:Complemento`).
    Complemento,
    /// Complemento de concepto (`cfdi:ComplementoConcepto`).
    ComplementoConcepto,
    /// Comprobante de retenciones e información de pagos.
    Retenciones,
    /// Complemento del comprobante de retenciones (`retenciones:Complemento`).
    ComplementoRetenciones,
}

/// Metadatos de un esquema (módulo generado).
#[derive(Debug)]
#[non_exhaustive]
pub struct SchemaSpec {
    /// Nombre del módulo de Rust (por ejemplo `pagos20`).
    pub module: &'static str,
    /// Nombre descriptivo.
    pub title: &'static str,
    /// Tipo de esquema.
    pub kind: SchemaKind,
    /// Prefijo canónico del SAT.
    pub prefix: &'static str,
    /// Espacio de nombres XML.
    pub namespace: &'static str,
    /// Ubicación pública del XSD.
    pub xsd_location: &'static str,
    /// Elementos raíz.
    pub roots: &'static [&'static ElementSpec],
}

impl SchemaSpec {
    /// Busca un elemento raíz por nombre local.
    pub fn root(&self, local_name: &str) -> Option<&'static ElementSpec> {
        self.roots
            .iter()
            .copied()
            .find(|root| root.local_name() == local_name)
    }
}

/// Busca los metadatos de un esquema por su espacio de nombres XML.
///
/// ```
/// let schema = cfdiutils::elements::find_schema("http://www.sat.gob.mx/Pagos20").unwrap();
/// assert_eq!(schema.module, "pagos20");
/// assert_eq!(schema.prefix, "pago20");
/// ```
pub fn find_schema(namespace: &str) -> Option<&'static SchemaSpec> {
    super::SCHEMAS
        .iter()
        .copied()
        .find(|schema| schema.namespace == namespace)
}
