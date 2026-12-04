// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Consumo de Combustibles 1.1.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/consumodecombustibles/consumodeCombustibles11.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/ConsumoDeCombustibles11` |
//! | Prefijo | `consumodecombustibles11` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/consumodecombustibles/consumodeCombustibles11.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`ConsumoDeCombustibles`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Consumo de Combustibles 1.1.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/ConsumoDeCombustibles11";
/// Prefijo canónico del SAT para Consumo de Combustibles 1.1.
pub const PREFIX: &str = "consumodecombustibles11";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/sitio_internet/cfd/consumodecombustibles/consumodeCombustibles11.xsd";

/// Metadatos del esquema de Consumo de Combustibles 1.1.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "consumodecombustibles11",
    title: "Consumo de Combustibles 1.1",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&CONSUMO_DE_COMBUSTIBLES_SPEC],
};

define_element! {
    /// Nodo `consumodecombustibles11:ConsumoDeCombustibles` (Consumo de Combustibles 1.1).
    ///
    /// Complemento al Comprobante Fiscal Digital por Internet (CFDI) para integrar la información de consumo de combustibles por monedero electrónico.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:consumodecombustibles11="http://www.sat.gob.mx/ConsumoDeCombustibles11"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/ConsumoDeCombustibles11 http://www.sat.gob.mx/sitio_internet/cfd/consumodecombustibles/consumodeCombustibles11.xsd"`
    /// - `version="1.1"`
    /// - `tipoOperacion="monedero electrónico"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `version` | requerido, fijo `1.1` | `xs:string` | Atributo requerido para la expresión de la versión del complemento |
    /// | `tipoOperacion` | requerido, fijo `monedero electrónico` | `xs:string`; longitud mínima 1 | Atributo requerido para expresar el tipo de operación de acuerdo con el medio de pago. |
    /// | `numeroDeCuenta` | requerido | `xs:string`; longitud mínima 1 | Nodo requerido para expresar el número de cuenta del adquirente del monedero electrónico |
    /// | `subTotal` | opcional | `xs:decimal`; hasta 2 decimales | Atributo opcional para representar la suma de todos los importes tipo ConceptoConsumoDeCombustibles. |
    /// | `total` | requerido | `xs:decimal`; hasta 2 decimales | Atributo requerido para expresar el monto total de consumo de combustibles. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `consumodecombustibles11:Conceptos` | requerido | [`Conceptos`] |
    pub struct ConsumoDeCombustibles = "consumodecombustibles11:ConsumoDeCombustibles";
    order = [
        "consumodecombustibles11:Conceptos",
    ];
    fixed = [
        ("xmlns:consumodecombustibles11", "http://www.sat.gob.mx/ConsumoDeCombustibles11"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/ConsumoDeCombustibles11 http://www.sat.gob.mx/sitio_internet/cfd/consumodecombustibles/consumodeCombustibles11.xsd"),
        ("version", "1.1"),
        ("tipoOperacion", "monedero electrónico"),
    ];
    spec = CONSUMO_DE_COMBUSTIBLES_SPEC, attributes = &CONSUMO_DE_COMBUSTIBLES_ATTRIBUTES, children = &CONSUMO_DE_COMBUSTIBLES_CHILDREN;
}

impl ConsumoDeCombustibles {
    /// Nodo hijo `consumodecombustibles11:Conceptos` (requerido), si existe.
    ///
    /// Nodo requerido para enlistar los conceptos cubiertos por Consumo de Combustibles.
    pub fn conceptos(&self) -> Option<&Conceptos> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `consumodecombustibles11:Conceptos`, creándolo si no existe.
    pub fn conceptos_mut(&mut self) -> &mut Conceptos {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `consumodecombustibles11:Conceptos`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para enlistar los conceptos cubiertos por Consumo de Combustibles.
    pub fn add_conceptos(&mut self, attributes: impl IntoAttributes) -> &mut Conceptos {
        ElementChildren::single_child_with(self, attributes)
    }
}

static CONSUMO_DE_COMBUSTIBLES_ATTRIBUTES: [AttributeSpec; 5] = [
    AttributeSpec {
        name: "version",
        required: true,
        fixed: Some("1.1"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la expresión de la versión del complemento",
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
        name: "numeroDeCuenta",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Nodo requerido para expresar el número de cuenta del adquirente del monedero electrónico",
    },
    AttributeSpec {
        name: "subTotal",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(2),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para representar la suma de todos los importes tipo ConceptoConsumoDeCombustibles.",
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
        documentation: "Atributo requerido para expresar el monto total de consumo de combustibles.",
    },
];

static CONSUMO_DE_COMBUSTIBLES_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "consumodecombustibles11:Conceptos",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &CONCEPTOS_SPEC,
}];

static CONSUMO_DE_COMBUSTIBLES_SPEC: ElementSpec = ElementSpec {
    name: "consumodecombustibles11:ConsumoDeCombustibles",
    namespace: NAMESPACE,
    rust_type: "ConsumoDeCombustibles",
    documentation: "Complemento al Comprobante Fiscal Digital por Internet (CFDI) para integrar la información de consumo de combustibles por monedero electrónico.",
    attributes: &CONSUMO_DE_COMBUSTIBLES_ATTRIBUTES,
    children: &CONSUMO_DE_COMBUSTIBLES_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ConsumoDeCombustibles>,
};

define_element! {
    /// Nodo `consumodecombustibles11:Conceptos` (Consumo de Combustibles 1.1).
    ///
    /// Nodo requerido para enlistar los conceptos cubiertos por Consumo de Combustibles.
    ///
    /// Se usa dentro de: [`ConsumoDeCombustibles`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `consumodecombustibles11:ConceptoConsumoDeCombustibles` | 1 o más | [`ConceptoConsumoDeCombustibles`] |
    pub struct Conceptos = "consumodecombustibles11:Conceptos";
    order = [
        "consumodecombustibles11:ConceptoConsumoDeCombustibles",
    ];
    spec = CONCEPTOS_SPEC, attributes = &[], children = &CONCEPTOS_CHILDREN;
}

impl Conceptos {
    /// Agrega un nuevo nodo hijo `consumodecombustibles11:ConceptoConsumoDeCombustibles` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para la expresión de una transacción para operaciones de compra de combustibles.
    pub fn add_concepto_consumo_de_combustibles(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut ConceptoConsumoDeCombustibles {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `consumodecombustibles11:ConceptoConsumoDeCombustibles`, uno por cada conjunto de atributos.
    pub fn multi_concepto_consumo_de_combustibles<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_concepto_consumo_de_combustibles(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `consumodecombustibles11:ConceptoConsumoDeCombustibles`.
    pub fn iter_concepto_consumo_de_combustibles(
        &self,
    ) -> impl Iterator<Item = &ConceptoConsumoDeCombustibles> {
        self.node().elements::<ConceptoConsumoDeCombustibles>()
    }
}

static CONCEPTOS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "consumodecombustibles11:ConceptoConsumoDeCombustibles",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &CONCEPTO_CONSUMO_DE_COMBUSTIBLES_SPEC,
}];

static CONCEPTOS_SPEC: ElementSpec = ElementSpec {
    name: "consumodecombustibles11:Conceptos",
    namespace: NAMESPACE,
    rust_type: "Conceptos",
    documentation: "Nodo requerido para enlistar los conceptos cubiertos por Consumo de Combustibles.",
    attributes: &[],
    children: &CONCEPTOS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Conceptos>,
};

define_element! {
    /// Nodo `consumodecombustibles11:ConceptoConsumoDeCombustibles` (Consumo de Combustibles 1.1).
    ///
    /// Nodo requerido para la expresión de una transacción para operaciones de compra de combustibles.
    ///
    /// Se usa dentro de: [`Conceptos`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `identificador` | requerido | `xs:string`; longitud mínima 1 | Atributo requerido para la expresión del identificador o número del monedero electrónico |
    /// | `fecha` | requerido | `tdCFDI:t_FechaH` (`xs:dateTime`); patrón `(20[1-9][0-9])-(0[1-9]\|1[0-2])-(0[1-9]\|[12][0-9]\|3[01])T(([01][0-9]\|2[0-3]):[0-5][0-9]:[0-5][0-9])` | Atributo requerido para la expresión de la Fecha y hora de expedición de la operación reportada. Se expresa en la forma aaaa-mm-ddThh:mm:ss, de acuerdo con la especificación ISO 8601. |
    /// | `rfc` | requerido | `tdCFDI:t_RFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z&Ñ]{3,4}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[A-Z0-9]{2}[0-9A]` | Atributo requerido del RFC del enajenante del combustible |
    /// | `claveEstacion` | requerido | `xs:string`; longitud de 1 a 10 | Atributo requerido para expresar la clave de cliente de la estación de servicio, a 10 caracteres, cuando sea requerido. |
    /// | `tipoCombustible` | requerido | `catCombustible:c_ClaveTipoCombustible` (catálogo) | Atributo requerido para indicar la clave del tipo de combustible. |
    /// | `cantidad` | requerido | `xs:decimal`; mínimo `0.001`; patrón `[0-9]{1,14}(.([0-9]{3}))` | Atributo requerido para definir el volumen de combustible adquirido. |
    /// | `nombreCombustible` | requerido | `xs:string`; longitud de 1 a 300 | Atributo requerido para expresar el nombre del combustible adquirido. |
    /// | `folioOperacion` | requerido | `xs:string`; longitud mínima 1 | Atributo requerido para referir el número de folio de cada operación realizada por cada monedero electrónico. |
    /// | `valorUnitario` | requerido | `xs:decimal`; hasta 2 decimales | Atributo requerido para definir el precio unitario del combustible adquirido. |
    /// | `importe` | requerido | `xs:decimal`; hasta 2 decimales | Atributo requerido para definir el monto total de consumo de combustible. Debe ser equivalente al resultado de multiplicar la cantidad por el valor unitario. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `consumodecombustibles11:Determinados` | requerido | [`Determinados`] |
    pub struct ConceptoConsumoDeCombustibles = "consumodecombustibles11:ConceptoConsumoDeCombustibles";
    order = [
        "consumodecombustibles11:Determinados",
    ];
    spec = CONCEPTO_CONSUMO_DE_COMBUSTIBLES_SPEC, attributes = &CONCEPTO_CONSUMO_DE_COMBUSTIBLES_ATTRIBUTES, children = &CONCEPTO_CONSUMO_DE_COMBUSTIBLES_CHILDREN;
}

impl ConceptoConsumoDeCombustibles {
    /// Nodo hijo `consumodecombustibles11:Determinados` (requerido), si existe.
    ///
    /// Nodo requerido para enlistar los impuestos determinados aplicables de combustibles.
    pub fn determinados(&self) -> Option<&Determinados> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `consumodecombustibles11:Determinados`, creándolo si no existe.
    pub fn determinados_mut(&mut self) -> &mut Determinados {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `consumodecombustibles11:Determinados`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para enlistar los impuestos determinados aplicables de combustibles.
    pub fn add_determinados(&mut self, attributes: impl IntoAttributes) -> &mut Determinados {
        ElementChildren::single_child_with(self, attributes)
    }
}

static CONCEPTO_CONSUMO_DE_COMBUSTIBLES_ATTRIBUTES: [AttributeSpec; 10] = [
    AttributeSpec {
        name: "identificador",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la expresión del identificador o número del monedero electrónico",
    },
    AttributeSpec {
        name: "fecha",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_FechaH"),
            base: "xs:dateTime",
            patterns: &[
                "(20[1-9][0-9])-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T(([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9])",
            ],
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
            type_name: Some("tdCFDI:t_RFC"),
            base: "xs:string",
            patterns: &[
                "[A-Z&Ñ]{3,4}[0-9]{2}(0[1-9]|1[012])(0[1-9]|[12][0-9]|3[01])[A-Z0-9]{2}[0-9A]",
            ],
            min_length: Some(12),
            max_length: Some(13),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido del RFC del enajenante del combustible",
    },
    AttributeSpec {
        name: "claveEstacion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(10),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave de cliente de la estación de servicio, a 10 caracteres, cuando sea requerido.",
    },
    AttributeSpec {
        name: "tipoCombustible",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCombustible:c_ClaveTipoCombustible"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para indicar la clave del tipo de combustible.",
    },
    AttributeSpec {
        name: "cantidad",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            patterns: &["[0-9]{1,14}(.([0-9]{3}))"],
            min_inclusive: Some("0.001"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para definir el volumen de combustible adquirido.",
    },
    AttributeSpec {
        name: "nombreCombustible",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(300),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el nombre del combustible adquirido.",
    },
    AttributeSpec {
        name: "folioOperacion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para referir el número de folio de cada operación realizada por cada monedero electrónico.",
    },
    AttributeSpec {
        name: "valorUnitario",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(2),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para definir el precio unitario del combustible adquirido.",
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
        documentation: "Atributo requerido para definir el monto total de consumo de combustible. Debe ser equivalente al resultado de multiplicar la cantidad por el valor unitario.",
    },
];

static CONCEPTO_CONSUMO_DE_COMBUSTIBLES_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "consumodecombustibles11:Determinados",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &DETERMINADOS_SPEC,
}];

static CONCEPTO_CONSUMO_DE_COMBUSTIBLES_SPEC: ElementSpec = ElementSpec {
    name: "consumodecombustibles11:ConceptoConsumoDeCombustibles",
    namespace: NAMESPACE,
    rust_type: "ConceptoConsumoDeCombustibles",
    documentation: "Nodo requerido para la expresión de una transacción para operaciones de compra de combustibles.",
    attributes: &CONCEPTO_CONSUMO_DE_COMBUSTIBLES_ATTRIBUTES,
    children: &CONCEPTO_CONSUMO_DE_COMBUSTIBLES_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ConceptoConsumoDeCombustibles>,
};

define_element! {
    /// Nodo `consumodecombustibles11:Determinados` (Consumo de Combustibles 1.1).
    ///
    /// Nodo requerido para enlistar los impuestos determinados aplicables de combustibles.
    ///
    /// Se usa dentro de: [`ConceptoConsumoDeCombustibles`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `consumodecombustibles11:Determinado` | 1 o más | [`Determinado`] |
    pub struct Determinados = "consumodecombustibles11:Determinados";
    order = [
        "consumodecombustibles11:Determinado",
    ];
    spec = DETERMINADOS_SPEC, attributes = &[], children = &DETERMINADOS_CHILDREN;
}

impl Determinados {
    /// Agrega un nuevo nodo hijo `consumodecombustibles11:Determinado` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo para la definición de información detallada de un impuesto específico
    pub fn add_determinado(&mut self, attributes: impl IntoAttributes) -> &mut Determinado {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `consumodecombustibles11:Determinado`, uno por cada conjunto de atributos.
    pub fn multi_determinado<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_determinado(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `consumodecombustibles11:Determinado`.
    pub fn iter_determinado(&self) -> impl Iterator<Item = &Determinado> {
        self.node().elements::<Determinado>()
    }
}

static DETERMINADOS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "consumodecombustibles11:Determinado",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &DETERMINADO_SPEC,
}];

static DETERMINADOS_SPEC: ElementSpec = ElementSpec {
    name: "consumodecombustibles11:Determinados",
    namespace: NAMESPACE,
    rust_type: "Determinados",
    documentation: "Nodo requerido para enlistar los impuestos determinados aplicables de combustibles.",
    attributes: &[],
    children: &DETERMINADOS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Determinados>,
};

define_element! {
    /// Nodo `consumodecombustibles11:Determinado` (Consumo de Combustibles 1.1).
    ///
    /// Nodo para la definición de información detallada de un impuesto específico
    ///
    /// Se usa dentro de: [`Determinados`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `impuesto` | requerido | `xs:string`; valores: `IVA`, `IEPS` | Atributo requerido para definir el tipo de impuesto |
    /// | `tasaOCuota` | requerido | `xs:decimal`; hasta 6 decimales | Atributo requerido para señalar la tasa del impuesto por cada concepto amparado en el comprobante |
    /// | `importe` | requerido | `xs:decimal`; hasta 2 decimales | Atributo requerido para definir el importe o monto del impuesto |
    pub struct Determinado = "consumodecombustibles11:Determinado";
    spec = DETERMINADO_SPEC, attributes = &DETERMINADO_ATTRIBUTES, children = &[];
}

static DETERMINADO_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "impuesto",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["IVA", "IEPS"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para definir el tipo de impuesto",
    },
    AttributeSpec {
        name: "tasaOCuota",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar la tasa del impuesto por cada concepto amparado en el comprobante",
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
        documentation: "Atributo requerido para definir el importe o monto del impuesto",
    },
];

static DETERMINADO_SPEC: ElementSpec = ElementSpec {
    name: "consumodecombustibles11:Determinado",
    namespace: NAMESPACE,
    rust_type: "Determinado",
    documentation: "Nodo para la definición de información detallada de un impuesto específico",
    attributes: &DETERMINADO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Determinado>,
};
