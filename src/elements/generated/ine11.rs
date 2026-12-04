// Código generado por `cargo run -p xtask -- elements`. No editar.
//! INE 1.1.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/ine/ine11.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/ine` |
//! | Prefijo | `ine` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/ine/ine11.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`Ine`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de INE 1.1.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/ine";
/// Prefijo canónico del SAT para INE 1.1.
pub const PREFIX: &str = "ine";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/sitio_internet/cfd/ine/ine11.xsd";

/// Metadatos del esquema de INE 1.1.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "ine11",
    title: "INE 1.1",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&INE_SPEC],
};

define_element! {
    /// Nodo `ine:INE` (INE 1.1).
    ///
    /// Complemento al Comprobante Fiscal Digital por Internet (CFDI) para incluir los datos que identifiquen el tipo de proceso al que van dirigidos los gastos que realizan los partidos o las Asociaciones Civiles.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:ine="http://www.sat.gob.mx/ine"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/ine http://www.sat.gob.mx/sitio_internet/cfd/ine/ine11.xsd"`
    /// - `Version="1.1"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.1` | `xs:string` | Atributo requerido que indica la versión del complemento. |
    /// | `TipoProceso` | requerido | `ine:t_TipoProc` (`xs:string`); valores: `Ordinario`, `Precampaña`, `Campaña` | Atributo requerido para expresar el tipo de proceso de que se trate. |
    /// | `TipoComite` | opcional | `ine:t_TipoComite` (`xs:string`); valores: `Ejecutivo Nacional`, `Ejecutivo Estatal`, `Directivo Estatal` | Atributo condicional para expresar el tipo de comité de que se trate. |
    /// | `IdContabilidad` | opcional | `xs:int`; hasta 6 dígitos; hasta 0 decimales | Atributo opcional para registrar la clave de contabilidad de aspirantes precandidatos, candidatos y concentradoras, si se trata de un tipo de proceso ordinario y un comité ejecutivo nacional.Para los otros casos, la clave de contabilidad se registra en el atributo ine:Entidad:Contabilidad:IdContabilidad. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `ine:Entidad` | de 0 a 76 | [`Entidad`] |
    pub struct Ine = "ine:INE";
    order = [
        "ine:Entidad",
    ];
    fixed = [
        ("xmlns:ine", "http://www.sat.gob.mx/ine"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/ine http://www.sat.gob.mx/sitio_internet/cfd/ine/ine11.xsd"),
        ("Version", "1.1"),
    ];
    spec = INE_SPEC, attributes = &INE_ATTRIBUTES, children = &INE_CHILDREN;
}

impl Ine {
    /// Agrega un nuevo nodo hijo `ine:Entidad` (de 0 a 76) con los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para expresar los datos correspondientes a las entidades federativas o circunscripciones en las que se va a aplicar el gasto.
    pub fn add_entidad(&mut self, attributes: impl IntoAttributes) -> &mut Entidad {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `ine:Entidad`, uno por cada conjunto de atributos.
    pub fn multi_entidad<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_entidad(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `ine:Entidad`.
    pub fn iter_entidad(&self) -> impl Iterator<Item = &Entidad> {
        self.node().elements::<Entidad>()
    }
}

static INE_ATTRIBUTES: [AttributeSpec; 4] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("1.1"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que indica la versión del complemento.",
    },
    AttributeSpec {
        name: "TipoProceso",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("ine:t_TipoProc"),
            base: "xs:string",
            enumeration: &["Ordinario", "Precampaña", "Campaña"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el tipo de proceso de que se trate.",
    },
    AttributeSpec {
        name: "TipoComite",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("ine:t_TipoComite"),
            base: "xs:string",
            enumeration: &[
                "Ejecutivo Nacional",
                "Ejecutivo Estatal",
                "Directivo Estatal",
            ],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el tipo de comité de que se trate.",
    },
    AttributeSpec {
        name: "IdContabilidad",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:int",
            total_digits: Some(6),
            fraction_digits: Some(0),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar la clave de contabilidad de aspirantes precandidatos, candidatos y concentradoras, si se trata de un tipo de proceso ordinario y un comité ejecutivo nacional.Para los otros casos, la clave de contabilidad se registra en el atributo ine:Entidad:Contabilidad:IdContabilidad.",
    },
];

static INE_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "ine:Entidad",
    min_occurs: 0,
    max_occurs: Some(76),
    choice: None,
    element: &ENTIDAD_SPEC,
}];

static INE_SPEC: ElementSpec = ElementSpec {
    name: "ine:INE",
    namespace: NAMESPACE,
    rust_type: "Ine",
    documentation: "Complemento al Comprobante Fiscal Digital por Internet (CFDI) para incluir los datos que identifiquen el tipo de proceso al que van dirigidos los gastos que realizan los partidos o las Asociaciones Civiles.",
    attributes: &INE_ATTRIBUTES,
    children: &INE_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Ine>,
};

define_element! {
    /// Nodo `ine:Entidad` (INE 1.1).
    ///
    /// Nodo condicional para expresar los datos correspondientes a las entidades federativas o circunscripciones en las que se va a aplicar el gasto.
    ///
    /// Se usa dentro de: [`Ine`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `ClaveEntidad` | requerido | `ine:t_ClaveEntidad` (`xs:string`); 38 valores posibles | Atributo requerido para registrar la clave de la entidad o circunscripción a la que aplica el gasto. |
    /// | `Ambito` | opcional | `ine:t_Ambito` (`xs:string`); valores: `Local`, `Federal` | Atributo condicional para registrar el tipo de ámbito de un proceso de tipo Campaña o Precampaña. este atributo no se debe registrar para los procesos de tipo Ordinario. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `ine:Contabilidad` | 0 o más | [`Contabilidad`] |
    pub struct Entidad = "ine:Entidad";
    order = [
        "ine:Contabilidad",
    ];
    spec = ENTIDAD_SPEC, attributes = &ENTIDAD_ATTRIBUTES, children = &ENTIDAD_CHILDREN;
}

impl Entidad {
    /// Agrega un nuevo nodo hijo `ine:Contabilidad` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo para expresar la clave de contabilidad de aspirantes precandidatos, candidatos y concentradoras.
    pub fn add_contabilidad(&mut self, attributes: impl IntoAttributes) -> &mut Contabilidad {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `ine:Contabilidad`, uno por cada conjunto de atributos.
    pub fn multi_contabilidad<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_contabilidad(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `ine:Contabilidad`.
    pub fn iter_contabilidad(&self) -> impl Iterator<Item = &Contabilidad> {
        self.node().elements::<Contabilidad>()
    }
}

static ENTIDAD_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "ClaveEntidad",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("ine:t_ClaveEntidad"),
            base: "xs:string",
            enumeration: &[
                "AGU", "BCN", "BCS", "CAM", "CHP", "CHH", "COA", "COL", "CR1", "CR2", "CR3", "CR4",
                "CR5", "DIF", "DUR", "GUA", "GRO", "HID", "JAL", "MEX", "MIC", "MOR", "NAC", "NAY",
                "NLE", "OAX", "PUE", "QUE", "ROO", "SLP", "SIN", "SON", "TAB", "TAM", "TLA", "VER",
                "YUC", "ZAC",
            ],
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la clave de la entidad o circunscripción a la que aplica el gasto.",
    },
    AttributeSpec {
        name: "Ambito",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("ine:t_Ambito"),
            base: "xs:string",
            enumeration: &["Local", "Federal"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar el tipo de ámbito de un proceso de tipo Campaña o Precampaña. este atributo no se debe registrar para los procesos de tipo Ordinario.",
    },
];

static ENTIDAD_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "ine:Contabilidad",
    min_occurs: 0,
    max_occurs: None,
    choice: None,
    element: &CONTABILIDAD_SPEC,
}];

static ENTIDAD_SPEC: ElementSpec = ElementSpec {
    name: "ine:Entidad",
    namespace: NAMESPACE,
    rust_type: "Entidad",
    documentation: "Nodo condicional para expresar los datos correspondientes a las entidades federativas o circunscripciones en las que se va a aplicar el gasto.",
    attributes: &ENTIDAD_ATTRIBUTES,
    children: &ENTIDAD_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Entidad>,
};

define_element! {
    /// Nodo `ine:Contabilidad` (INE 1.1).
    ///
    /// Nodo para expresar la clave de contabilidad de aspirantes precandidatos, candidatos y concentradoras.
    ///
    /// Se usa dentro de: [`Entidad`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `IdContabilidad` | requerido | `xs:int`; hasta 6 dígitos; hasta 0 decimales | Atributo para registrar la clave de contabilidad de aspirantes precandidatos, candidatos y concentradoras, si se trata de un tipo de proceso Campaña o Precampaña; o se trata de un proceso Ordinario con comité Ejecutivo Estatal. |
    pub struct Contabilidad = "ine:Contabilidad";
    spec = CONTABILIDAD_SPEC, attributes = &CONTABILIDAD_ATTRIBUTES, children = &[];
}

static CONTABILIDAD_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "IdContabilidad",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:int",
        total_digits: Some(6),
        fraction_digits: Some(0),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo para registrar la clave de contabilidad de aspirantes precandidatos, candidatos y concentradoras, si se trata de un tipo de proceso Campaña o Precampaña; o se trata de un proceso Ordinario con comité Ejecutivo Estatal.",
}];

static CONTABILIDAD_SPEC: ElementSpec = ElementSpec {
    name: "ine:Contabilidad",
    namespace: NAMESPACE,
    rust_type: "Contabilidad",
    documentation: "Nodo para expresar la clave de contabilidad de aspirantes precandidatos, candidatos y concentradoras.",
    attributes: &CONTABILIDAD_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Contabilidad>,
};
