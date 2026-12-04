// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Estado de Cuenta de Combustibles 1.2.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/EstadoDeCuentaCombustible/ecc12.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/EstadoDeCuentaCombustible12` |
//! | Prefijo | `ecc12` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/EstadoDeCuentaCombustible/ecc12.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`EstadoDeCuentaCombustible`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Estado de Cuenta de Combustibles 1.2.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/EstadoDeCuentaCombustible12";
/// Prefijo canónico del SAT para Estado de Cuenta de Combustibles 1.2.
pub const PREFIX: &str = "ecc12";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/sitio_internet/cfd/EstadoDeCuentaCombustible/ecc12.xsd";

/// Metadatos del esquema de Estado de Cuenta de Combustibles 1.2.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "ecc12",
    title: "Estado de Cuenta de Combustibles 1.2",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&ESTADO_DE_CUENTA_COMBUSTIBLE_SPEC],
};

define_element! {
    /// Nodo `ecc12:EstadoDeCuentaCombustible` (Estado de Cuenta de Combustibles 1.2).
    ///
    /// Complemento para el Comprobante Fiscal Digital por Internet (CFDI) para integrar la información aplicable al estado de cuenta emitido por un prestador de servicios de monedero electrónico
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:ecc12="http://www.sat.gob.mx/EstadoDeCuentaCombustible12"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/EstadoDeCuentaCombustible12 http://www.sat.gob.mx/sitio_internet/cfd/EstadoDeCuentaCombustible/ecc12.xsd"`
    /// - `Version="1.2"`
    /// - `TipoOperacion="Tarjeta"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.2` | `xs:string` | Atributo requerido que indica la versión del complemento. |
    /// | `TipoOperacion` | requerido, fijo `Tarjeta` | `xs:string` | Atributo requerido para expresar el tipo de operación de acuerdo con el medio de pago. |
    /// | `NumeroDeCuenta` | requerido | `xs:string`; longitud de 1 a 50 | Atributo requerido para expresar el número de cuenta del adquirente del monedero electrónico |
    /// | `SubTotal` | requerido | `xs:decimal`; hasta 2 decimales; patrón `[0-9]{1,14}(.([0-9]{1,2}))` | Atributo requerido para representar la suma de todos los importes tipo ConceptoEstadoDeCuentaCombustible. |
    /// | `Total` | requerido | `xs:decimal`; hasta 2 decimales; patrón `[0-9]{1,14}(.([0-9]{1,2}))` | Atributo requerido para expresar el monto total de consumo de combustible. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `ecc12:Conceptos` | requerido | [`Conceptos`] |
    pub struct EstadoDeCuentaCombustible = "ecc12:EstadoDeCuentaCombustible";
    order = [
        "ecc12:Conceptos",
    ];
    fixed = [
        ("xmlns:ecc12", "http://www.sat.gob.mx/EstadoDeCuentaCombustible12"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/EstadoDeCuentaCombustible12 http://www.sat.gob.mx/sitio_internet/cfd/EstadoDeCuentaCombustible/ecc12.xsd"),
        ("Version", "1.2"),
        ("TipoOperacion", "Tarjeta"),
    ];
    spec = ESTADO_DE_CUENTA_COMBUSTIBLE_SPEC, attributes = &ESTADO_DE_CUENTA_COMBUSTIBLE_ATTRIBUTES, children = &ESTADO_DE_CUENTA_COMBUSTIBLE_CHILDREN;
}

impl EstadoDeCuentaCombustible {
    /// Nodo hijo `ecc12:Conceptos` (requerido), si existe.
    ///
    /// Nodo requerido para enlistar los conceptos cubiertos por Estado de Cuenta de Combustible.
    pub fn conceptos(&self) -> Option<&Conceptos> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `ecc12:Conceptos`, creándolo si no existe.
    pub fn conceptos_mut(&mut self) -> &mut Conceptos {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `ecc12:Conceptos`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para enlistar los conceptos cubiertos por Estado de Cuenta de Combustible.
    pub fn add_conceptos(&mut self, attributes: impl IntoAttributes) -> &mut Conceptos {
        ElementChildren::single_child_with(self, attributes)
    }
}

static ESTADO_DE_CUENTA_COMBUSTIBLE_ATTRIBUTES: [AttributeSpec; 5] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("1.2"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que indica la versión del complemento.",
    },
    AttributeSpec {
        name: "TipoOperacion",
        required: true,
        fixed: Some("Tarjeta"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el tipo de operación de acuerdo con el medio de pago.",
    },
    AttributeSpec {
        name: "NumeroDeCuenta",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(50),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el número de cuenta del adquirente del monedero electrónico",
    },
    AttributeSpec {
        name: "SubTotal",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            patterns: &["[0-9]{1,14}(.([0-9]{1,2}))"],
            fraction_digits: Some(2),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para representar la suma de todos los importes tipo ConceptoEstadoDeCuentaCombustible.",
    },
    AttributeSpec {
        name: "Total",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            patterns: &["[0-9]{1,14}(.([0-9]{1,2}))"],
            fraction_digits: Some(2),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el monto total de consumo de combustible.",
    },
];

static ESTADO_DE_CUENTA_COMBUSTIBLE_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "ecc12:Conceptos",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &CONCEPTOS_SPEC,
}];

static ESTADO_DE_CUENTA_COMBUSTIBLE_SPEC: ElementSpec = ElementSpec {
    name: "ecc12:EstadoDeCuentaCombustible",
    namespace: NAMESPACE,
    rust_type: "EstadoDeCuentaCombustible",
    documentation: "Complemento para el Comprobante Fiscal Digital por Internet (CFDI) para integrar la información aplicable al estado de cuenta emitido por un prestador de servicios de monedero electrónico",
    attributes: &ESTADO_DE_CUENTA_COMBUSTIBLE_ATTRIBUTES,
    children: &ESTADO_DE_CUENTA_COMBUSTIBLE_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<EstadoDeCuentaCombustible>,
};

define_element! {
    /// Nodo `ecc12:Conceptos` (Estado de Cuenta de Combustibles 1.2).
    ///
    /// Nodo requerido para enlistar los conceptos cubiertos por Estado de Cuenta de Combustible.
    ///
    /// Se usa dentro de: [`EstadoDeCuentaCombustible`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `ecc12:ConceptoEstadoDeCuentaCombustible` | 1 o más | [`ConceptoEstadoDeCuentaCombustible`] |
    pub struct Conceptos = "ecc12:Conceptos";
    order = [
        "ecc12:ConceptoEstadoDeCuentaCombustible",
    ];
    spec = CONCEPTOS_SPEC, attributes = &[], children = &CONCEPTOS_CHILDREN;
}

impl Conceptos {
    /// Agrega un nuevo nodo hijo `ecc12:ConceptoEstadoDeCuentaCombustible` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para la expresión de una transacción a ser reportada en el estado de cuenta del proveedor de monedero electrónico para operaciones de compra de combustibles.
    pub fn add_concepto_estado_de_cuenta_combustible(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut ConceptoEstadoDeCuentaCombustible {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `ecc12:ConceptoEstadoDeCuentaCombustible`, uno por cada conjunto de atributos.
    pub fn multi_concepto_estado_de_cuenta_combustible<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_concepto_estado_de_cuenta_combustible(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `ecc12:ConceptoEstadoDeCuentaCombustible`.
    pub fn iter_concepto_estado_de_cuenta_combustible(
        &self,
    ) -> impl Iterator<Item = &ConceptoEstadoDeCuentaCombustible> {
        self.node().elements::<ConceptoEstadoDeCuentaCombustible>()
    }
}

static CONCEPTOS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "ecc12:ConceptoEstadoDeCuentaCombustible",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &CONCEPTO_ESTADO_DE_CUENTA_COMBUSTIBLE_SPEC,
}];

static CONCEPTOS_SPEC: ElementSpec = ElementSpec {
    name: "ecc12:Conceptos",
    namespace: NAMESPACE,
    rust_type: "Conceptos",
    documentation: "Nodo requerido para enlistar los conceptos cubiertos por Estado de Cuenta de Combustible.",
    attributes: &[],
    children: &CONCEPTOS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Conceptos>,
};

define_element! {
    /// Nodo `ecc12:ConceptoEstadoDeCuentaCombustible` (Estado de Cuenta de Combustibles 1.2).
    ///
    /// Nodo requerido para la expresión de una transacción a ser reportada en el estado de cuenta del proveedor de monedero electrónico para operaciones de compra de combustibles.
    ///
    /// Se usa dentro de: [`Conceptos`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Identificador` | requerido | `xs:string`; longitud mínima 1 | Atributo requerido para la expresión del identificador o número del monedero electrónico. |
    /// | `Fecha` | requerido | `tdCFDI:t_FechaH` (`xs:dateTime`); patrón `(20[1-9][0-9])-(0[1-9]\|1[0-2])-(0[1-9]\|[12][0-9]\|3[01])T(([01][0-9]\|2[0-3]):[0-5][0-9]:[0-5][0-9])` | Atributo requerido para la expresión de la Fecha y hora de expedición de la operación reportada. Se expresa en la forma aaaa-mm-ddThh:mm:ss, de acuerdo con la especificación ISO 8601. |
    /// | `Rfc` | requerido | `tdCFDI:t_RFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z&Ñ]{3,4}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[A-Z0-9]{2}[0-9A]` | Atributo requerido del RFC del enajenante del combustible. |
    /// | `ClaveEstacion` | requerido | `xs:string`; longitud de 1 a 10 | Atributo requerido para expresar la clave de cliente de la estación de servicio, a 10 caracteres. |
    /// | `Cantidad` | requerido | `xs:decimal`; hasta 3 decimales; mínimo `0.001`; patrón `[0-9]{1,14}(.([0-9]{1,3}))` | Atributo requerido para definir el volumen de combustible adquirido. |
    /// | `TipoCombustible` | requerido | `catCombustible:c_ClaveTipoCombustible` (catálogo) | Atributo requerido para indicar la clave del tipo de combustible. |
    /// | `Unidad` | opcional | `xs:string`; longitud de 1 a 25 | Atributo condicional para precisar la unidad de medida. |
    /// | `NombreCombustible` | requerido | `xs:string`; longitud de 1 a 300 | Atributo requerido para expresar el nombre del combustible adquirido. |
    /// | `FolioOperacion` | requerido | `xs:string`; longitud de 1 a 50 | Atributo requerido para referir el número de folio de cada operación realizada por cada monedero electrónico. |
    /// | `ValorUnitario` | requerido | `xs:decimal`; hasta 3 decimales; mínimo `0.001`; patrón `[0-9]{1,14}(.([0-9]{1,3}))` | Atributo requerido para definir el precio unitario del combustible adquirido. |
    /// | `Importe` | requerido | `xs:decimal`; hasta 2 decimales; patrón `[0-9]{1,14}(.([0-9]{1,2}))` | Atributo requerido para definir el monto total de consumo de combustible. Debe ser equivalente al resultado de multiplicar la cantidad por el valor unitario, redondeado a centésimas. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `ecc12:Traslados` | requerido | [`Traslados`] |
    pub struct ConceptoEstadoDeCuentaCombustible = "ecc12:ConceptoEstadoDeCuentaCombustible";
    order = [
        "ecc12:Traslados",
    ];
    spec = CONCEPTO_ESTADO_DE_CUENTA_COMBUSTIBLE_SPEC, attributes = &CONCEPTO_ESTADO_DE_CUENTA_COMBUSTIBLE_ATTRIBUTES, children = &CONCEPTO_ESTADO_DE_CUENTA_COMBUSTIBLE_CHILDREN;
}

impl ConceptoEstadoDeCuentaCombustible {
    /// Nodo hijo `ecc12:Traslados` (requerido), si existe.
    ///
    /// Nodo requerido para enlistar los impuestos trasladados aplicables de combustibles.
    pub fn traslados(&self) -> Option<&Traslados> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `ecc12:Traslados`, creándolo si no existe.
    pub fn traslados_mut(&mut self) -> &mut Traslados {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `ecc12:Traslados`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para enlistar los impuestos trasladados aplicables de combustibles.
    pub fn add_traslados(&mut self, attributes: impl IntoAttributes) -> &mut Traslados {
        ElementChildren::single_child_with(self, attributes)
    }
}

static CONCEPTO_ESTADO_DE_CUENTA_COMBUSTIBLE_ATTRIBUTES: [AttributeSpec; 11] = [
    AttributeSpec {
        name: "Identificador",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la expresión del identificador o número del monedero electrónico.",
    },
    AttributeSpec {
        name: "Fecha",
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
        name: "Rfc",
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
        documentation: "Atributo requerido del RFC del enajenante del combustible.",
    },
    AttributeSpec {
        name: "ClaveEstacion",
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
        documentation: "Atributo requerido para expresar la clave de cliente de la estación de servicio, a 10 caracteres.",
    },
    AttributeSpec {
        name: "Cantidad",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            patterns: &["[0-9]{1,14}(.([0-9]{1,3}))"],
            fraction_digits: Some(3),
            min_inclusive: Some("0.001"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para definir el volumen de combustible adquirido.",
    },
    AttributeSpec {
        name: "TipoCombustible",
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
        name: "Unidad",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(25),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para precisar la unidad de medida.",
    },
    AttributeSpec {
        name: "NombreCombustible",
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
        name: "FolioOperacion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(50),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para referir el número de folio de cada operación realizada por cada monedero electrónico.",
    },
    AttributeSpec {
        name: "ValorUnitario",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            patterns: &["[0-9]{1,14}(.([0-9]{1,3}))"],
            fraction_digits: Some(3),
            min_inclusive: Some("0.001"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para definir el precio unitario del combustible adquirido.",
    },
    AttributeSpec {
        name: "Importe",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            patterns: &["[0-9]{1,14}(.([0-9]{1,2}))"],
            fraction_digits: Some(2),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para definir el monto total de consumo de combustible. Debe ser equivalente al resultado de multiplicar la cantidad por el valor unitario, redondeado a centésimas.",
    },
];

static CONCEPTO_ESTADO_DE_CUENTA_COMBUSTIBLE_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "ecc12:Traslados",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &TRASLADOS_SPEC,
}];

static CONCEPTO_ESTADO_DE_CUENTA_COMBUSTIBLE_SPEC: ElementSpec = ElementSpec {
    name: "ecc12:ConceptoEstadoDeCuentaCombustible",
    namespace: NAMESPACE,
    rust_type: "ConceptoEstadoDeCuentaCombustible",
    documentation: "Nodo requerido para la expresión de una transacción a ser reportada en el estado de cuenta del proveedor de monedero electrónico para operaciones de compra de combustibles.",
    attributes: &CONCEPTO_ESTADO_DE_CUENTA_COMBUSTIBLE_ATTRIBUTES,
    children: &CONCEPTO_ESTADO_DE_CUENTA_COMBUSTIBLE_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ConceptoEstadoDeCuentaCombustible>,
};

define_element! {
    /// Nodo `ecc12:Traslados` (Estado de Cuenta de Combustibles 1.2).
    ///
    /// Nodo requerido para enlistar los impuestos trasladados aplicables de combustibles.
    ///
    /// Se usa dentro de: [`ConceptoEstadoDeCuentaCombustible`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `ecc12:Traslado` | 1 o más | [`Traslado`] |
    pub struct Traslados = "ecc12:Traslados";
    order = [
        "ecc12:Traslado",
    ];
    spec = TRASLADOS_SPEC, attributes = &[], children = &TRASLADOS_CHILDREN;
}

impl Traslados {
    /// Agrega un nuevo nodo hijo `ecc12:Traslado` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo para la definición de información detallada de un traslado de impuesto específico.
    pub fn add_traslado(&mut self, attributes: impl IntoAttributes) -> &mut Traslado {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `ecc12:Traslado`, uno por cada conjunto de atributos.
    pub fn multi_traslado<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_traslado(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `ecc12:Traslado`.
    pub fn iter_traslado(&self) -> impl Iterator<Item = &Traslado> {
        self.node().elements::<Traslado>()
    }
}

static TRASLADOS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "ecc12:Traslado",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &TRASLADO_SPEC,
}];

static TRASLADOS_SPEC: ElementSpec = ElementSpec {
    name: "ecc12:Traslados",
    namespace: NAMESPACE,
    rust_type: "Traslados",
    documentation: "Nodo requerido para enlistar los impuestos trasladados aplicables de combustibles.",
    attributes: &[],
    children: &TRASLADOS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Traslados>,
};

define_element! {
    /// Nodo `ecc12:Traslado` (Estado de Cuenta de Combustibles 1.2).
    ///
    /// Nodo para la definición de información detallada de un traslado de impuesto específico.
    ///
    /// Se usa dentro de: [`Traslados`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Impuesto` | requerido | `xs:string`; valores: `IVA`, `IEPS` | Atributo requerido para definir el tipo de impuesto trasladado. |
    /// | `TasaOCuota` | requerido | `xs:decimal`; hasta 6 decimales | Atributo requerido para señalar la tasa o la cuota del impuesto que se traslada por cada concepto amparado en el comprobante. Cuando se registre un porcentaje, por ejemplo 16%, debe expresarse como 0.16 y no como 16.00 |
    /// | `Importe` | requerido | `xs:decimal`; hasta 2 decimales; mínimo `0.01`; patrón `[0-9]{1,14}(.([0-9]{1,2}))` | Atributo requerido para definir el importe o monto del impuesto trasladado. |
    pub struct Traslado = "ecc12:Traslado";
    spec = TRASLADO_SPEC, attributes = &TRASLADO_ATTRIBUTES, children = &[];
}

static TRASLADO_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "Impuesto",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["IVA", "IEPS"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para definir el tipo de impuesto trasladado.",
    },
    AttributeSpec {
        name: "TasaOCuota",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar la tasa o la cuota del impuesto que se traslada por cada concepto amparado en el comprobante. Cuando se registre un porcentaje, por ejemplo 16%, debe expresarse como 0.16 y no como 16.00",
    },
    AttributeSpec {
        name: "Importe",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            patterns: &["[0-9]{1,14}(.([0-9]{1,2}))"],
            fraction_digits: Some(2),
            min_inclusive: Some("0.01"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para definir el importe o monto del impuesto trasladado.",
    },
];

static TRASLADO_SPEC: ElementSpec = ElementSpec {
    name: "ecc12:Traslado",
    namespace: NAMESPACE,
    rust_type: "Traslado",
    documentation: "Nodo para la definición de información detallada de un traslado de impuesto específico.",
    attributes: &TRASLADO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Traslado>,
};
