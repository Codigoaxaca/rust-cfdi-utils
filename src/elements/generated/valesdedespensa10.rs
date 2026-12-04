// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Vales de Despensa 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/valesdedespensa/valesdedespensa.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/valesdedespensa` |
//! | Prefijo | `valesdedespensa` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/valesdedespensa/valesdedespensa.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`ValesDeDespensa`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Vales de Despensa 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/valesdedespensa";
/// Prefijo canónico del SAT para Vales de Despensa 1.0.
pub const PREFIX: &str = "valesdedespensa";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/sitio_internet/cfd/valesdedespensa/valesdedespensa.xsd";

/// Metadatos del esquema de Vales de Despensa 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "valesdedespensa10",
    title: "Vales de Despensa 1.0",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&VALES_DE_DESPENSA_SPEC],
};

define_element! {
    /// Nodo `valesdedespensa:ValesDeDespensa` (Vales de Despensa 1.0).
    ///
    /// Complemento al Comprobante Fiscal Digital por Internet (CFDI) para integrar la información emitida por un prestador de servicios de monedero electrónico de vales de despensa.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:valesdedespensa="http://www.sat.gob.mx/valesdedespensa"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/valesdedespensa http://www.sat.gob.mx/sitio_internet/cfd/valesdedespensa/valesdedespensa.xsd"`
    /// - `version="1.0"`
    /// - `tipoOperacion="monedero electrónico"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `version` | requerido, fijo `1.0` | `xs:string` | Atributo requerido con valor prefijado a 1.0 que indica la versión del estándar bajo el que se encuentra expresado el comprobante. |
    /// | `tipoOperacion` | requerido, fijo `monedero electrónico` | `xs:string`; longitud mínima 1 | Atributo requerido para expresar el tipo de operación de acuerdo con el medio de pago. |
    /// | `registroPatronal` | opcional | `xs:string`; longitud de 1 a 20 | Atributo opcional para expresar el registro patronal del adquirente del monedero electrónico. |
    /// | `numeroDeCuenta` | requerido | `xs:string`; longitud de 1 a 20 | Atributo requerido para expresar el numero de cuenta del adquiriente del monedero electrónico. |
    /// | `total` | requerido | `xs:decimal`; hasta 2 decimales | Atributo requerido para expresar el monto total de vales de despensa otorgados. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `valesdedespensa:Conceptos` | requerido | [`Conceptos`] |
    pub struct ValesDeDespensa = "valesdedespensa:ValesDeDespensa";
    order = [
        "valesdedespensa:Conceptos",
    ];
    fixed = [
        ("xmlns:valesdedespensa", "http://www.sat.gob.mx/valesdedespensa"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/valesdedespensa http://www.sat.gob.mx/sitio_internet/cfd/valesdedespensa/valesdedespensa.xsd"),
        ("version", "1.0"),
        ("tipoOperacion", "monedero electrónico"),
    ];
    spec = VALES_DE_DESPENSA_SPEC, attributes = &VALES_DE_DESPENSA_ATTRIBUTES, children = &VALES_DE_DESPENSA_CHILDREN;
}

impl ValesDeDespensa {
    /// Nodo hijo `valesdedespensa:Conceptos` (requerido), si existe.
    ///
    /// Nodo requerido para enlistar los conceptos cubiertos por los monederos electrónicos de vales de despensa.
    pub fn conceptos(&self) -> Option<&Conceptos> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `valesdedespensa:Conceptos`, creándolo si no existe.
    pub fn conceptos_mut(&mut self) -> &mut Conceptos {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `valesdedespensa:Conceptos`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para enlistar los conceptos cubiertos por los monederos electrónicos de vales de despensa.
    pub fn add_conceptos(&mut self, attributes: impl IntoAttributes) -> &mut Conceptos {
        ElementChildren::single_child_with(self, attributes)
    }
}

static VALES_DE_DESPENSA_ATTRIBUTES: [AttributeSpec; 5] = [
    AttributeSpec {
        name: "version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido con valor prefijado a 1.0 que indica la versión del estándar bajo el que se encuentra expresado el comprobante.",
    },
    AttributeSpec {
        name: "tipoOperacion",
        required: true,
        fixed: Some("monedero electrónico"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el tipo de operación de acuerdo con el medio de pago.",
    },
    AttributeSpec {
        name: "registroPatronal",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(20),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el registro patronal del adquirente del monedero electrónico.",
    },
    AttributeSpec {
        name: "numeroDeCuenta",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(20),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el numero de cuenta del adquiriente del monedero electrónico.",
    },
    AttributeSpec {
        name: "total",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(2),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el monto total de vales de despensa otorgados.",
    },
];

static VALES_DE_DESPENSA_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "valesdedespensa:Conceptos",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &CONCEPTOS_SPEC,
}];

static VALES_DE_DESPENSA_SPEC: ElementSpec = ElementSpec {
    name: "valesdedespensa:ValesDeDespensa",
    namespace: NAMESPACE,
    rust_type: "ValesDeDespensa",
    documentation: "Complemento al Comprobante Fiscal Digital por Internet (CFDI) para integrar la información emitida por un prestador de servicios de monedero electrónico de vales de despensa.",
    attributes: &VALES_DE_DESPENSA_ATTRIBUTES,
    children: &VALES_DE_DESPENSA_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ValesDeDespensa>,
};

define_element! {
    /// Nodo `valesdedespensa:Conceptos` (Vales de Despensa 1.0).
    ///
    /// Nodo requerido para enlistar los conceptos cubiertos por los monederos electrónicos de vales de despensa.
    ///
    /// Se usa dentro de: [`ValesDeDespensa`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `valesdedespensa:Concepto` | 1 o más | [`Concepto`] |
    pub struct Conceptos = "valesdedespensa:Conceptos";
    order = [
        "valesdedespensa:Concepto",
    ];
    spec = CONCEPTOS_SPEC, attributes = &[], children = &CONCEPTOS_CHILDREN;
}

impl Conceptos {
    /// Agrega un nuevo nodo hijo `valesdedespensa:Concepto` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para la expresión de una transacción a ser reportada por el proveedor del monedero electrónico de vales de despensa.
    pub fn add_concepto(&mut self, attributes: impl IntoAttributes) -> &mut Concepto {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `valesdedespensa:Concepto`, uno por cada conjunto de atributos.
    pub fn multi_concepto<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_concepto(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `valesdedespensa:Concepto`.
    pub fn iter_concepto(&self) -> impl Iterator<Item = &Concepto> {
        self.node().elements::<Concepto>()
    }
}

static CONCEPTOS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "valesdedespensa:Concepto",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &CONCEPTO_SPEC,
}];

static CONCEPTOS_SPEC: ElementSpec = ElementSpec {
    name: "valesdedespensa:Conceptos",
    namespace: NAMESPACE,
    rust_type: "Conceptos",
    documentation: "Nodo requerido para enlistar los conceptos cubiertos por los monederos electrónicos de vales de despensa.",
    attributes: &[],
    children: &CONCEPTOS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Conceptos>,
};

define_element! {
    /// Nodo `valesdedespensa:Concepto` (Vales de Despensa 1.0).
    ///
    /// Nodo requerido para la expresión de una transacción a ser reportada por el proveedor del monedero electrónico de vales de despensa.
    ///
    /// Se usa dentro de: [`Conceptos`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `identificador` | requerido | `xs:string`; longitud de 1 a 20 | Atributo requerido para expresar el identificador o numero del monedero electrónico. |
    /// | `fecha` | requerido | `xs:dateTime` | Atributo requerido para la expresión de la Fecha y hora de expedición de la operación reportada. Se expresa en la forma aaaa-mm-ddThh:mm:ss, de acuerdo con la especificación ISO 8601. |
    /// | `rfc` | requerido | `valesdedespensa:t_RFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z,Ñ,&]{3,4}[0-9]{2}[0-1][0-9][0-3][0-9][A-Z,0-9]?[A-Z,0-9]?[0-9,A-Z]?` | Atributo requerido para la expresión del Registro Federal de Contribuyentes del trabajador al que se le otorgó el monedero electrónico sin guiones o espacios |
    /// | `curp` | requerido | `valesdedespensa:t_CURP` (`xs:string`); longitud 18; patrón `[A-Z][A,E,I,O,U,X][A-Z]{2}[0-9]{2}[0-1][0-9][0-3][0-9][M,H,X][A-Z]{2}[B,C,D,F,G,H,J,K,L,M,N,Ñ,P,Q,R,S,T,V,W,X,Y,Z]{3}[0-9,A-Z][0-9]` | Atributo requerido para la expresión de la CURP del trabajador al que se le otorgó el monedero electrónico. |
    /// | `nombre` | requerido | `xs:string`; longitud de 1 a 100 | Atributo requerido para la expresión del Nombre del trabajador al que se le otorgó el monedero electrónico sin guiones o espacios |
    /// | `numSeguridadSocial` | opcional | `xs:string`; longitud de 1 a 15 | Atributo opcional para la expresión del numero de seguridad social aplicable al trabajador. |
    /// | `importe` | requerido | `xs:decimal`; hasta 2 decimales | Atributo requerido para expresar el importe del depósito efectuado al trabajador en el monedero electrónico. |
    pub struct Concepto = "valesdedespensa:Concepto";
    spec = CONCEPTO_SPEC, attributes = &CONCEPTO_ATTRIBUTES, children = &[];
}

static CONCEPTO_ATTRIBUTES: [AttributeSpec; 7] = [
    AttributeSpec {
        name: "identificador",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(20),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el identificador o numero del monedero electrónico.",
    },
    AttributeSpec {
        name: "fecha",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:dateTime",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la expresión de la Fecha y hora de expedición de la operación reportada. Se expresa en la forma aaaa-mm-ddThh:mm:ss, de acuerdo con la especificación ISO 8601.",
    },
    AttributeSpec {
        name: "rfc",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("valesdedespensa:t_RFC"),
            base: "xs:string",
            patterns: &["[A-Z,Ñ,&]{3,4}[0-9]{2}[0-1][0-9][0-3][0-9][A-Z,0-9]?[A-Z,0-9]?[0-9,A-Z]?"],
            min_length: Some(12),
            max_length: Some(13),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la expresión del Registro Federal de Contribuyentes del trabajador al que se le otorgó el monedero electrónico sin guiones o espacios",
    },
    AttributeSpec {
        name: "curp",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("valesdedespensa:t_CURP"),
            base: "xs:string",
            patterns: &[
                "[A-Z][A,E,I,O,U,X][A-Z]{2}[0-9]{2}[0-1][0-9][0-3][0-9][M,H,X][A-Z]{2}[B,C,D,F,G,H,J,K,L,M,N,Ñ,P,Q,R,S,T,V,W,X,Y,Z]{3}[0-9,A-Z][0-9]",
            ],
            length: Some(18),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la expresión de la CURP del trabajador al que se le otorgó el monedero electrónico.",
    },
    AttributeSpec {
        name: "nombre",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(100),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la expresión del Nombre del trabajador al que se le otorgó el monedero electrónico sin guiones o espacios",
    },
    AttributeSpec {
        name: "numSeguridadSocial",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(15),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para la expresión del numero de seguridad social aplicable al trabajador.",
    },
    AttributeSpec {
        name: "importe",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(2),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el importe del depósito efectuado al trabajador en el monedero electrónico.",
    },
];

static CONCEPTO_SPEC: ElementSpec = ElementSpec {
    name: "valesdedespensa:Concepto",
    namespace: NAMESPACE,
    rust_type: "Concepto",
    documentation: "Nodo requerido para la expresión de una transacción a ser reportada por el proveedor del monedero electrónico de vales de despensa.",
    attributes: &CONCEPTO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Concepto>,
};
