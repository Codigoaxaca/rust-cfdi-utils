// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Fideicomiso No Empresarial 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/esquemas/retencionpago/1/fideicomisonoempresarial/fideicomisonoempresarial.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/esquemas/retencionpago/1/fideicomisonoempresarial` |
//! | Prefijo | `fideicomisonoempresarial` |
//! | Esquema XSD | <http://www.sat.gob.mx/esquemas/retencionpago/1/fideicomisonoempresarial/fideicomisonoempresarial.xsd> |
//! | Uso | Complemento del comprobante de retenciones (`retenciones:Complemento`) |
//! | Elemento raíz | [`Fideicomisonoempresarial`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Fideicomiso No Empresarial 1.0.
pub const NAMESPACE: &str =
    "http://www.sat.gob.mx/esquemas/retencionpago/1/fideicomisonoempresarial";
/// Prefijo canónico del SAT para Fideicomiso No Empresarial 1.0.
pub const PREFIX: &str = "fideicomisonoempresarial";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/esquemas/retencionpago/1/fideicomisonoempresarial/fideicomisonoempresarial.xsd";

/// Metadatos del esquema de Fideicomiso No Empresarial 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "fideicomisonoempresarial10",
    title: "Fideicomiso No Empresarial 1.0",
    kind: SchemaKind::ComplementoRetenciones,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&FIDEICOMISONOEMPRESARIAL_SPEC],
};

define_element! {
    /// Nodo `fideicomisonoempresarial:Fideicomisonoempresarial` (Fideicomiso No Empresarial 1.0).
    ///
    /// Complemento para expresar la información sobre los fideicomisos que no realizan actividades empresariales
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:fideicomisonoempresarial="http://www.sat.gob.mx/esquemas/retencionpago/1/fideicomisonoempresarial"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/esquemas/retencionpago/1/fideicomisonoempresarial http://www.sat.gob.mx/esquemas/retencionpago/1/fideicomisonoempresarial/fideicomisonoempresarial.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:anySimpleType` | Atributo requerido con valor prefijado que indica la versión del complemento sobre los fideicomisos que no realizan actividades empresariales |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `fideicomisonoempresarial:IngresosOEntradas` | requerido | [`IngresosOEntradas`] |
    /// | `fideicomisonoempresarial:DeduccOSalidas` | requerido | [`DeduccOSalidas`] |
    /// | `fideicomisonoempresarial:RetEfectFideicomiso` | requerido | [`RetEfectFideicomiso`] |
    pub struct Fideicomisonoempresarial = "fideicomisonoempresarial:Fideicomisonoempresarial";
    order = [
        "fideicomisonoempresarial:IngresosOEntradas",
        "fideicomisonoempresarial:DeduccOSalidas",
        "fideicomisonoempresarial:RetEfectFideicomiso",
    ];
    fixed = [
        ("xmlns:fideicomisonoempresarial", "http://www.sat.gob.mx/esquemas/retencionpago/1/fideicomisonoempresarial"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/esquemas/retencionpago/1/fideicomisonoempresarial http://www.sat.gob.mx/esquemas/retencionpago/1/fideicomisonoempresarial/fideicomisonoempresarial.xsd"),
        ("Version", "1.0"),
    ];
    spec = FIDEICOMISONOEMPRESARIAL_SPEC, attributes = &FIDEICOMISONOEMPRESARIAL_ATTRIBUTES, children = &FIDEICOMISONOEMPRESARIAL_CHILDREN;
}

impl Fideicomisonoempresarial {
    /// Nodo hijo `fideicomisonoempresarial:IngresosOEntradas` (requerido), si existe.
    ///
    /// Nodo requerido para expresar el importe de los ingresos del periodo de fideicomisos que no realizan actividades empresariales
    pub fn ingresos_o_entradas(&self) -> Option<&IngresosOEntradas> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `fideicomisonoempresarial:IngresosOEntradas`, creándolo si no existe.
    pub fn ingresos_o_entradas_mut(&mut self) -> &mut IngresosOEntradas {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `fideicomisonoempresarial:IngresosOEntradas`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar el importe de los ingresos del periodo de fideicomisos que no realizan actividades empresariales
    pub fn add_ingresos_o_entradas(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut IngresosOEntradas {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `fideicomisonoempresarial:DeduccOSalidas` (requerido), si existe.
    ///
    /// Nodo requerido para expresar el importe de los egresos del periodo de fideicomisos que no realizan actividades empresariales
    pub fn deducc_o_salidas(&self) -> Option<&DeduccOSalidas> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `fideicomisonoempresarial:DeduccOSalidas`, creándolo si no existe.
    pub fn deducc_o_salidas_mut(&mut self) -> &mut DeduccOSalidas {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `fideicomisonoempresarial:DeduccOSalidas`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar el importe de los egresos del periodo de fideicomisos que no realizan actividades empresariales
    pub fn add_deducc_o_salidas(&mut self, attributes: impl IntoAttributes) -> &mut DeduccOSalidas {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `fideicomisonoempresarial:RetEfectFideicomiso` (requerido), si existe.
    ///
    /// Nodo requerido para expresar las retenciones efectuadas al fideicomiso
    pub fn ret_efect_fideicomiso(&self) -> Option<&RetEfectFideicomiso> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `fideicomisonoempresarial:RetEfectFideicomiso`, creándolo si no existe.
    pub fn ret_efect_fideicomiso_mut(&mut self) -> &mut RetEfectFideicomiso {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `fideicomisonoempresarial:RetEfectFideicomiso`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar las retenciones efectuadas al fideicomiso
    pub fn add_ret_efect_fideicomiso(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut RetEfectFideicomiso {
        ElementChildren::single_child_with(self, attributes)
    }
}

static FIDEICOMISONOEMPRESARIAL_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "Version",
    required: true,
    fixed: Some("1.0"),
    default: None,
    value: ValueSpec {
        base: "xs:anySimpleType",
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo requerido con valor prefijado que indica la versión del complemento sobre los fideicomisos que no realizan actividades empresariales",
}];

static FIDEICOMISONOEMPRESARIAL_CHILDREN: [ChildSpec; 3] = [
    ChildSpec {
        name: "fideicomisonoempresarial:IngresosOEntradas",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &INGRESOS_O_ENTRADAS_SPEC,
    },
    ChildSpec {
        name: "fideicomisonoempresarial:DeduccOSalidas",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &DEDUCC_O_SALIDAS_SPEC,
    },
    ChildSpec {
        name: "fideicomisonoempresarial:RetEfectFideicomiso",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &RET_EFECT_FIDEICOMISO_SPEC,
    },
];

static FIDEICOMISONOEMPRESARIAL_SPEC: ElementSpec = ElementSpec {
    name: "fideicomisonoempresarial:Fideicomisonoempresarial",
    namespace: NAMESPACE,
    rust_type: "Fideicomisonoempresarial",
    documentation: "Complemento para expresar la información sobre los fideicomisos que no realizan actividades empresariales",
    attributes: &FIDEICOMISONOEMPRESARIAL_ATTRIBUTES,
    children: &FIDEICOMISONOEMPRESARIAL_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Fideicomisonoempresarial>,
};

define_element! {
    /// Nodo `fideicomisonoempresarial:IngresosOEntradas` (Fideicomiso No Empresarial 1.0).
    ///
    /// Nodo requerido para expresar el importe de los ingresos del periodo de fideicomisos que no realizan actividades empresariales
    ///
    /// Se usa dentro de: [`Fideicomisonoempresarial`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `MontTotEntradasPeriodo` | requerido | `fideicomisonoempresarial:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el importe total de los ingresos del periodo de los fideicomisos que no realizan actividades empresariales |
    /// | `PartPropAcumDelFideicom` | requerido | `fideicomisonoempresarial:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar la parte proporcional de los ingresos acumulables del periodo que correspondan al fideicomisario o fideicomitente |
    /// | `PropDelMontTot` | requerido | `xs:decimal`; hasta 6 decimales; máximo `9999999999` | Atributo requerido para expresar la proporción de participación del fideicomisario o fideicomitente de acuerdo al contrato |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `fideicomisonoempresarial:IntegracIngresos` | requerido | [`IntegracIngresos`] |
    pub struct IngresosOEntradas = "fideicomisonoempresarial:IngresosOEntradas";
    order = [
        "fideicomisonoempresarial:IntegracIngresos",
    ];
    spec = INGRESOS_O_ENTRADAS_SPEC, attributes = &INGRESOS_O_ENTRADAS_ATTRIBUTES, children = &INGRESOS_O_ENTRADAS_CHILDREN;
}

impl IngresosOEntradas {
    /// Nodo hijo `fideicomisonoempresarial:IntegracIngresos` (requerido), si existe.
    ///
    /// Nodo requerido para expresar el detalle de la integración de los ingresos obtenidos en el periodo por fideicomisos que no realizan actividades empresariales
    pub fn integrac_ingresos(&self) -> Option<&IntegracIngresos> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `fideicomisonoempresarial:IntegracIngresos`, creándolo si no existe.
    pub fn integrac_ingresos_mut(&mut self) -> &mut IntegracIngresos {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `fideicomisonoempresarial:IntegracIngresos`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar el detalle de la integración de los ingresos obtenidos en el periodo por fideicomisos que no realizan actividades empresariales
    pub fn add_integrac_ingresos(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut IntegracIngresos {
        ElementChildren::single_child_with(self, attributes)
    }
}

static INGRESOS_O_ENTRADAS_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "MontTotEntradasPeriodo",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("fideicomisonoempresarial:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el importe total de los ingresos del periodo de los fideicomisos que no realizan actividades empresariales",
    },
    AttributeSpec {
        name: "PartPropAcumDelFideicom",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("fideicomisonoempresarial:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la parte proporcional de los ingresos acumulables del periodo que correspondan al fideicomisario o fideicomitente",
    },
    AttributeSpec {
        name: "PropDelMontTot",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(6),
            max_inclusive: Some("9999999999"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la proporción de participación del fideicomisario o fideicomitente de acuerdo al contrato",
    },
];

static INGRESOS_O_ENTRADAS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "fideicomisonoempresarial:IntegracIngresos",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &INTEGRAC_INGRESOS_SPEC,
}];

static INGRESOS_O_ENTRADAS_SPEC: ElementSpec = ElementSpec {
    name: "fideicomisonoempresarial:IngresosOEntradas",
    namespace: NAMESPACE,
    rust_type: "IngresosOEntradas",
    documentation: "Nodo requerido para expresar el importe de los ingresos del periodo de fideicomisos que no realizan actividades empresariales",
    attributes: &INGRESOS_O_ENTRADAS_ATTRIBUTES,
    children: &INGRESOS_O_ENTRADAS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<IngresosOEntradas>,
};

define_element! {
    /// Nodo `fideicomisonoempresarial:DeduccOSalidas` (Fideicomiso No Empresarial 1.0).
    ///
    /// Nodo requerido para expresar el importe de los egresos del periodo de fideicomisos que no realizan actividades empresariales
    ///
    /// Se usa dentro de: [`Fideicomisonoempresarial`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `MontTotEgresPeriodo` | requerido | `fideicomisonoempresarial:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el importe total de los egresos del periodo de fideicomiso que no realizan actividades empresariales |
    /// | `PartPropDelFideicom` | requerido | `fideicomisonoempresarial:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar la parte proporcional de las deducciones autorizadas del periodo que corresponden al fideicomisario o fideicomitente |
    /// | `PropDelMontTot` | requerido | `xs:decimal`; patrón `\d{1,3}\.\d{1,6}` | Atributo requerido para expresar la proporción de participación del fideicomisario o fideicomitente de acuerdo al contrato |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `fideicomisonoempresarial:IntegracEgresos` | requerido | [`IntegracEgresos`] |
    pub struct DeduccOSalidas = "fideicomisonoempresarial:DeduccOSalidas";
    order = [
        "fideicomisonoempresarial:IntegracEgresos",
    ];
    spec = DEDUCC_O_SALIDAS_SPEC, attributes = &DEDUCC_O_SALIDAS_ATTRIBUTES, children = &DEDUCC_O_SALIDAS_CHILDREN;
}

impl DeduccOSalidas {
    /// Nodo hijo `fideicomisonoempresarial:IntegracEgresos` (requerido), si existe.
    ///
    /// Nodo requerido para expresar la integración de las deducciones en los ingresos obtenidos por fideicomisos que no realizan actividades empresariales
    pub fn integrac_egresos(&self) -> Option<&IntegracEgresos> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `fideicomisonoempresarial:IntegracEgresos`, creándolo si no existe.
    pub fn integrac_egresos_mut(&mut self) -> &mut IntegracEgresos {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `fideicomisonoempresarial:IntegracEgresos`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar la integración de las deducciones en los ingresos obtenidos por fideicomisos que no realizan actividades empresariales
    pub fn add_integrac_egresos(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut IntegracEgresos {
        ElementChildren::single_child_with(self, attributes)
    }
}

static DEDUCC_O_SALIDAS_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "MontTotEgresPeriodo",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("fideicomisonoempresarial:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el importe total de los egresos del periodo de fideicomiso que no realizan actividades empresariales",
    },
    AttributeSpec {
        name: "PartPropDelFideicom",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("fideicomisonoempresarial:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la parte proporcional de las deducciones autorizadas del periodo que corresponden al fideicomisario o fideicomitente",
    },
    AttributeSpec {
        name: "PropDelMontTot",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            patterns: &["\\d{1,3}\\.\\d{1,6}"],
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la proporción de participación del fideicomisario o fideicomitente de acuerdo al contrato",
    },
];

static DEDUCC_O_SALIDAS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "fideicomisonoempresarial:IntegracEgresos",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &INTEGRAC_EGRESOS_SPEC,
}];

static DEDUCC_O_SALIDAS_SPEC: ElementSpec = ElementSpec {
    name: "fideicomisonoempresarial:DeduccOSalidas",
    namespace: NAMESPACE,
    rust_type: "DeduccOSalidas",
    documentation: "Nodo requerido para expresar el importe de los egresos del periodo de fideicomisos que no realizan actividades empresariales",
    attributes: &DEDUCC_O_SALIDAS_ATTRIBUTES,
    children: &DEDUCC_O_SALIDAS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DeduccOSalidas>,
};

define_element! {
    /// Nodo `fideicomisonoempresarial:RetEfectFideicomiso` (Fideicomiso No Empresarial 1.0).
    ///
    /// Nodo requerido para expresar las retenciones efectuadas al fideicomiso
    ///
    /// Se usa dentro de: [`Fideicomisonoempresarial`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `MontRetRelPagFideic` | requerido | `fideicomisonoempresarial:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el monto de la retenciones con relación al fideicomiso |
    /// | `DescRetRelPagFideic` | requerido | `xs:string`; longitud de 1 a 100 | Atributo requerido para expresar la descripción de las retenciones con relación al fideicomiso |
    pub struct RetEfectFideicomiso = "fideicomisonoempresarial:RetEfectFideicomiso";
    spec = RET_EFECT_FIDEICOMISO_SPEC, attributes = &RET_EFECT_FIDEICOMISO_ATTRIBUTES, children = &[];
}

static RET_EFECT_FIDEICOMISO_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "MontRetRelPagFideic",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("fideicomisonoempresarial:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el monto de la retenciones con relación al fideicomiso",
    },
    AttributeSpec {
        name: "DescRetRelPagFideic",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(100),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la descripción de las retenciones con relación al fideicomiso",
    },
];

static RET_EFECT_FIDEICOMISO_SPEC: ElementSpec = ElementSpec {
    name: "fideicomisonoempresarial:RetEfectFideicomiso",
    namespace: NAMESPACE,
    rust_type: "RetEfectFideicomiso",
    documentation: "Nodo requerido para expresar las retenciones efectuadas al fideicomiso",
    attributes: &RET_EFECT_FIDEICOMISO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<RetEfectFideicomiso>,
};

define_element! {
    /// Nodo `fideicomisonoempresarial:IntegracIngresos` (Fideicomiso No Empresarial 1.0).
    ///
    /// Nodo requerido para expresar el detalle de la integración de los ingresos obtenidos en el periodo por fideicomisos que no realizan actividades empresariales
    ///
    /// Se usa dentro de: [`IngresosOEntradas`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Concepto` | requerido | `xs:string`; longitud de 1 a 100 | Atributo requerido para expresar la descripción del concepto de ingresos de los fideicomisos que no realizan actividades empresariales |
    pub struct IntegracIngresos = "fideicomisonoempresarial:IntegracIngresos";
    spec = INTEGRAC_INGRESOS_SPEC, attributes = &INTEGRAC_INGRESOS_ATTRIBUTES, children = &[];
}

static INTEGRAC_INGRESOS_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "Concepto",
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
    documentation: "Atributo requerido para expresar la descripción del concepto de ingresos de los fideicomisos que no realizan actividades empresariales",
}];

static INTEGRAC_INGRESOS_SPEC: ElementSpec = ElementSpec {
    name: "fideicomisonoempresarial:IntegracIngresos",
    namespace: NAMESPACE,
    rust_type: "IntegracIngresos",
    documentation: "Nodo requerido para expresar el detalle de la integración de los ingresos obtenidos en el periodo por fideicomisos que no realizan actividades empresariales",
    attributes: &INTEGRAC_INGRESOS_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<IntegracIngresos>,
};

define_element! {
    /// Nodo `fideicomisonoempresarial:IntegracEgresos` (Fideicomiso No Empresarial 1.0).
    ///
    /// Nodo requerido para expresar la integración de las deducciones en los ingresos obtenidos por fideicomisos que no realizan actividades empresariales
    ///
    /// Se usa dentro de: [`DeduccOSalidas`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `ConceptoS` | requerido | `xs:string`; longitud de 1 a 100 | Atributo requerido para expresar la descripción del concepto de egresos de los fideicomisos que no realizan actividades empresariales |
    pub struct IntegracEgresos = "fideicomisonoempresarial:IntegracEgresos";
    spec = INTEGRAC_EGRESOS_SPEC, attributes = &INTEGRAC_EGRESOS_ATTRIBUTES, children = &[];
}

static INTEGRAC_EGRESOS_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "ConceptoS",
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
    documentation: "Atributo requerido para expresar la descripción del concepto de egresos de los fideicomisos que no realizan actividades empresariales",
}];

static INTEGRAC_EGRESOS_SPEC: ElementSpec = ElementSpec {
    name: "fideicomisonoempresarial:IntegracEgresos",
    namespace: NAMESPACE,
    rust_type: "IntegracEgresos",
    documentation: "Nodo requerido para expresar la integración de las deducciones en los ingresos obtenidos por fideicomisos que no realizan actividades empresariales",
    attributes: &INTEGRAC_EGRESOS_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<IntegracEgresos>,
};
