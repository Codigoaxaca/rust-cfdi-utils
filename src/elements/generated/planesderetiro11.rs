// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Planes de Retiro 1.1.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/esquemas/retencionpago/1/planesderetiro11/planesderetiro11.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/esquemas/retencionpago/1/planesderetiro11` |
//! | Prefijo | `planesderetiro11` |
//! | Esquema XSD | <http://www.sat.gob.mx/esquemas/retencionpago/1/planesderetiro11/planesderetiro11.xsd> |
//! | Uso | Complemento del comprobante de retenciones (`retenciones:Complemento`) |
//! | Elemento raíz | [`Planesderetiro`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Planes de Retiro 1.1.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/esquemas/retencionpago/1/planesderetiro11";
/// Prefijo canónico del SAT para Planes de Retiro 1.1.
pub const PREFIX: &str = "planesderetiro11";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/esquemas/retencionpago/1/planesderetiro11/planesderetiro11.xsd";

/// Metadatos del esquema de Planes de Retiro 1.1.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "planesderetiro11",
    title: "Planes de Retiro 1.1",
    kind: SchemaKind::ComplementoRetenciones,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&PLANESDERETIRO_SPEC],
};

define_element! {
    /// Nodo `planesderetiro11:Planesderetiro` (Planes de Retiro 1.1).
    ///
    /// Complemento para expresar la información sobre los planes personales de retiro
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:planesderetiro11="http://www.sat.gob.mx/esquemas/retencionpago/1/planesderetiro11"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/esquemas/retencionpago/1/planesderetiro11 http://www.sat.gob.mx/esquemas/retencionpago/1/planesderetiro11/planesderetiro11.xsd"`
    /// - `Version="1.1"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.1` | `xs:anySimpleType` | Atributo requerido con valor prefijado que indica la versión del complemento de planes personales de retiro |
    /// | `SistemaFinanc` | requerido | `xs:string`; valores: `SI`, `NO` | Atributo requerido para expresar si los planes personales de retiro son del sistema financiero |
    /// | `MontTotAportAnioInmAnterior` | opcional | `planesderetiro11:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo opcional que expresa el monto total de las aportaciones actualizadas en el año inmediato anterior de los planes personales de retiro |
    /// | `MontIntRealesDevengAniooInmAnt` | requerido | `planesderetiro11:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el monto de los intereses reales devengados o percibidos durante el año inmediato anterior de los planes personales de retiro |
    /// | `HuboRetirosAnioInmAntPer` | requerido | `xs:string`; valores: `SI`, `NO` | Atributo requerido para expresar si se realizaron retiros de recursos invertidos y sus rendimientos en el ejercicio inmediato anterior antes de cumplir los requisitos de permanencia |
    /// | `MontTotRetiradoAnioInmAntPer` | opcional | `planesderetiro11:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo condicional que expresa el monto total del retiro realizado antes de cumplir con los requisitos de permanencia |
    /// | `MontTotExentRetiradoAnioInmAnt` | opcional | `planesderetiro11:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo condicional que expresa el monto total exento del retiro realizado en el ejercicio inmediato anterior |
    /// | `MontTotExedenteAnioInmAnt` | opcional | `planesderetiro11:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo condicional que expresa el monto total excedente del monto exento del retiro realizado en el ejercicio inmediato anterior |
    /// | `HuboRetirosAnioInmAnt` | requerido | `xs:string`; valores: `SI`, `NO` | Atributo requerido que expresa si se realizaron retiros en el ejercicio inmediato anterior |
    /// | `MontTotRetiradoAnioInmAnt` | opcional | `planesderetiro11:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo opcional que expresa el monto total de retiros realizados en el ejercicio inmediato anterior |
    /// | `NumReferencia` | opcional | `xs:string`; longitud de 1 a 300 | Atributo opcional que expresa el número de referencia, contrato o cuenta con la que identifica la institución a su cliente. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `planesderetiro11:AportacionesODepositos` | de 0 a 3 | [`AportacionesODepositos`] |
    pub struct Planesderetiro = "planesderetiro11:Planesderetiro";
    order = [
        "planesderetiro11:AportacionesODepositos",
    ];
    fixed = [
        ("xmlns:planesderetiro11", "http://www.sat.gob.mx/esquemas/retencionpago/1/planesderetiro11"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/esquemas/retencionpago/1/planesderetiro11 http://www.sat.gob.mx/esquemas/retencionpago/1/planesderetiro11/planesderetiro11.xsd"),
        ("Version", "1.1"),
    ];
    spec = PLANESDERETIRO_SPEC, attributes = &PLANESDERETIRO_ATTRIBUTES, children = &PLANESDERETIRO_CHILDREN;
}

impl Planesderetiro {
    /// Agrega un nuevo nodo hijo `planesderetiro11:AportacionesODepositos` (de 0 a 3) con los atributos indicados y lo devuelve.
    ///
    /// Nodo para identificar el tipo de aportación o depósito que realiza el aportante a su plan de retiro, conforme a los artículos 151, 185 de la Ley el Impuesto sobre la Renta, y 258 del Reglamento de la Ley del Impuesto Sobre la Renta.
    pub fn add_aportaciones_o_depositos(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut AportacionesODepositos {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `planesderetiro11:AportacionesODepositos`, uno por cada conjunto de atributos.
    pub fn multi_aportaciones_o_depositos<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_aportaciones_o_depositos(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `planesderetiro11:AportacionesODepositos`.
    pub fn iter_aportaciones_o_depositos(&self) -> impl Iterator<Item = &AportacionesODepositos> {
        self.node().elements::<AportacionesODepositos>()
    }
}

static PLANESDERETIRO_ATTRIBUTES: [AttributeSpec; 11] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("1.1"),
        default: None,
        value: ValueSpec {
            base: "xs:anySimpleType",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido con valor prefijado que indica la versión del complemento de planes personales de retiro",
    },
    AttributeSpec {
        name: "SistemaFinanc",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["SI", "NO"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar si los planes personales de retiro son del sistema financiero",
    },
    AttributeSpec {
        name: "MontTotAportAnioInmAnterior",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("planesderetiro11:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que expresa el monto total de las aportaciones actualizadas en el año inmediato anterior de los planes personales de retiro",
    },
    AttributeSpec {
        name: "MontIntRealesDevengAniooInmAnt",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("planesderetiro11:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el monto de los intereses reales devengados o percibidos durante el año inmediato anterior de los planes personales de retiro",
    },
    AttributeSpec {
        name: "HuboRetirosAnioInmAntPer",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["SI", "NO"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar si se realizaron retiros de recursos invertidos y sus rendimientos en el ejercicio inmediato anterior antes de cumplir los requisitos de permanencia",
    },
    AttributeSpec {
        name: "MontTotRetiradoAnioInmAntPer",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("planesderetiro11:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional que expresa el monto total del retiro realizado antes de cumplir con los requisitos de permanencia",
    },
    AttributeSpec {
        name: "MontTotExentRetiradoAnioInmAnt",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("planesderetiro11:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional que expresa el monto total exento del retiro realizado en el ejercicio inmediato anterior",
    },
    AttributeSpec {
        name: "MontTotExedenteAnioInmAnt",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("planesderetiro11:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional que expresa el monto total excedente del monto exento del retiro realizado en el ejercicio inmediato anterior",
    },
    AttributeSpec {
        name: "HuboRetirosAnioInmAnt",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["SI", "NO"],
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que expresa si se realizaron retiros en el ejercicio inmediato anterior",
    },
    AttributeSpec {
        name: "MontTotRetiradoAnioInmAnt",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("planesderetiro11:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que expresa el monto total de retiros realizados en el ejercicio inmediato anterior",
    },
    AttributeSpec {
        name: "NumReferencia",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(300),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que expresa el número de referencia, contrato o cuenta con la que identifica la institución a su cliente.",
    },
];

static PLANESDERETIRO_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "planesderetiro11:AportacionesODepositos",
    min_occurs: 0,
    max_occurs: Some(3),
    choice: None,
    element: &APORTACIONES_O_DEPOSITOS_SPEC,
}];

static PLANESDERETIRO_SPEC: ElementSpec = ElementSpec {
    name: "planesderetiro11:Planesderetiro",
    namespace: NAMESPACE,
    rust_type: "Planesderetiro",
    documentation: "Complemento para expresar la información sobre los planes personales de retiro",
    attributes: &PLANESDERETIRO_ATTRIBUTES,
    children: &PLANESDERETIRO_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Planesderetiro>,
};

define_element! {
    /// Nodo `planesderetiro11:AportacionesODepositos` (Planes de Retiro 1.1).
    ///
    /// Nodo para identificar el tipo de aportación o depósito que realiza el aportante a su plan de retiro, conforme a los artículos 151, 185 de la Ley el Impuesto sobre la Renta, y 258 del Reglamento de la Ley del Impuesto Sobre la Renta.
    ///
    /// Se usa dentro de: [`Planesderetiro`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TipoAportacionODeposito` | requerido | `CatPlanesderetiro:c_TipoAportODep` (catálogo) | Atributo requerido que identifica el tipo de aportación o depósito que se realiza al plan de retiro. |
    /// | `MontAportODep` | requerido | `planesderetiro11:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido que expresa el monto de las aportaciones o depósitos efectuados al plan de retiro. |
    /// | `RFCFiduciaria` | opcional | `planesderetiro11:t_RFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z&Ñ]{3,4}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[A-Z0-9]{2}[0-9A]` | Atributo opcional que expresa el RFC de la fiduciaria de fungió como administrador del plan de pensiones, cuando se trate de aportaciones realizadas de conformidad con el artículo 258 del Reglamento de la LISR, se vuelve requerido cuando el administrador del plan es una fiduciaria. |
    pub struct AportacionesODepositos = "planesderetiro11:AportacionesODepositos";
    spec = APORTACIONES_O_DEPOSITOS_SPEC, attributes = &APORTACIONES_O_DEPOSITOS_ATTRIBUTES, children = &[];
}

static APORTACIONES_O_DEPOSITOS_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "TipoAportacionODeposito",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("CatPlanesderetiro:c_TipoAportODep"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que identifica el tipo de aportación o depósito que se realiza al plan de retiro.",
    },
    AttributeSpec {
        name: "MontAportODep",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("planesderetiro11:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que expresa el monto de las aportaciones o depósitos efectuados al plan de retiro.",
    },
    AttributeSpec {
        name: "RFCFiduciaria",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("planesderetiro11:t_RFC"),
            base: "xs:string",
            patterns: &[
                "[A-Z&Ñ]{3,4}[0-9]{2}(0[1-9]|1[012])(0[1-9]|[12][0-9]|3[01])[A-Z0-9]{2}[0-9A]",
            ],
            min_length: Some(12),
            max_length: Some(13),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que expresa el RFC de la fiduciaria de fungió como administrador del plan de pensiones, cuando se trate de aportaciones realizadas de conformidad con el artículo 258 del Reglamento de la LISR, se vuelve requerido cuando el administrador del plan es una fiduciaria.",
    },
];

static APORTACIONES_O_DEPOSITOS_SPEC: ElementSpec = ElementSpec {
    name: "planesderetiro11:AportacionesODepositos",
    namespace: NAMESPACE,
    rust_type: "AportacionesODepositos",
    documentation: "Nodo para identificar el tipo de aportación o depósito que realiza el aportante a su plan de retiro, conforme a los artículos 151, 185 de la Ley el Impuesto sobre la Renta, y 258 del Reglamento de la Ley del Impuesto Sobre la Renta.",
    attributes: &APORTACIONES_O_DEPOSITOS_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<AportacionesODepositos>,
};
