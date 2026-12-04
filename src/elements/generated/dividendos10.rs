// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Dividendos 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/esquemas/retencionpago/1/dividendos/dividendos.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/esquemas/retencionpago/1/dividendos` |
//! | Prefijo | `dividendos` |
//! | Esquema XSD | <http://www.sat.gob.mx/esquemas/retencionpago/1/dividendos/dividendos.xsd> |
//! | Uso | Complemento del comprobante de retenciones (`retenciones:Complemento`) |
//! | Elemento raíz | [`Dividendos`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Dividendos 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/esquemas/retencionpago/1/dividendos";
/// Prefijo canónico del SAT para Dividendos 1.0.
pub const PREFIX: &str = "dividendos";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/esquemas/retencionpago/1/dividendos/dividendos.xsd";

/// Metadatos del esquema de Dividendos 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "dividendos10",
    title: "Dividendos 1.0",
    kind: SchemaKind::ComplementoRetenciones,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&DIVIDENDOS_SPEC],
};

define_element! {
    /// Nodo `dividendos:Dividendos` (Dividendos 1.0).
    ///
    /// Complemento para expresar el total de ganancias y utilidades generadas por rendimientos en base a inversiones en instrumentos de inversión
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:dividendos="http://www.sat.gob.mx/esquemas/retencionpago/1/dividendos"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/esquemas/retencionpago/1/dividendos http://www.sat.gob.mx/esquemas/retencionpago/1/dividendos/dividendos.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:anySimpleType` | Atributo requerido con valor prefijado que indica la versión del complemento de dividendos y/o dividendos distribuidos |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `dividendos:DividOUtil` | opcional | [`DividOUtil`] |
    /// | `dividendos:Remanente` | opcional | [`Remanente`] |
    pub struct Dividendos = "dividendos:Dividendos";
    order = [
        "dividendos:DividOUtil",
        "dividendos:Remanente",
    ];
    fixed = [
        ("xmlns:dividendos", "http://www.sat.gob.mx/esquemas/retencionpago/1/dividendos"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/esquemas/retencionpago/1/dividendos http://www.sat.gob.mx/esquemas/retencionpago/1/dividendos/dividendos.xsd"),
        ("Version", "1.0"),
    ];
    spec = DIVIDENDOS_SPEC, attributes = &DIVIDENDOS_ATTRIBUTES, children = &DIVIDENDOS_CHILDREN;
}

impl Dividendos {
    /// Nodo hijo `dividendos:DividOUtil` (opcional), si existe.
    ///
    /// Nodo opcional que expresa los dividendos o utilidades distribuidas del periodo o ejercicio
    pub fn divid_o_util(&self) -> Option<&DividOUtil> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `dividendos:DividOUtil`, creándolo si no existe.
    pub fn divid_o_util_mut(&mut self) -> &mut DividOUtil {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `dividendos:DividOUtil`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que expresa los dividendos o utilidades distribuidas del periodo o ejercicio
    pub fn add_divid_o_util(&mut self, attributes: impl IntoAttributes) -> &mut DividOUtil {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `dividendos:Remanente` (opcional), si existe.
    ///
    /// Nodo opcional que expresa el resultado obtenido de la diferencia entre ingresos y egresos de las personas morales que distribuyan anticipos o rendimientos o sociedades de producción, sociedades y asociaciones civiles.
    pub fn remanente(&self) -> Option<&Remanente> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `dividendos:Remanente`, creándolo si no existe.
    pub fn remanente_mut(&mut self) -> &mut Remanente {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `dividendos:Remanente`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que expresa el resultado obtenido de la diferencia entre ingresos y egresos de las personas morales que distribuyan anticipos o rendimientos o sociedades de producción, sociedades y asociaciones civiles.
    pub fn add_remanente(&mut self, attributes: impl IntoAttributes) -> &mut Remanente {
        ElementChildren::single_child_with(self, attributes)
    }
}

static DIVIDENDOS_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "Version",
    required: true,
    fixed: Some("1.0"),
    default: None,
    value: ValueSpec {
        base: "xs:anySimpleType",
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo requerido con valor prefijado que indica la versión del complemento de dividendos y/o dividendos distribuidos",
}];

static DIVIDENDOS_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "dividendos:DividOUtil",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &DIVID_O_UTIL_SPEC,
    },
    ChildSpec {
        name: "dividendos:Remanente",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &REMANENTE_SPEC,
    },
];

static DIVIDENDOS_SPEC: ElementSpec = ElementSpec {
    name: "dividendos:Dividendos",
    namespace: NAMESPACE,
    rust_type: "Dividendos",
    documentation: "Complemento para expresar el total de ganancias y utilidades generadas por rendimientos en base a inversiones en instrumentos de inversión",
    attributes: &DIVIDENDOS_ATTRIBUTES,
    children: &DIVIDENDOS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Dividendos>,
};

define_element! {
    /// Nodo `dividendos:DividOUtil` (Dividendos 1.0).
    ///
    /// Nodo opcional que expresa los dividendos o utilidades distribuidas del periodo o ejercicio
    ///
    /// Se usa dentro de: [`Dividendos`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `CveTipDivOUtil` | requerido | `c_retenciones:c_TipoDividendoOUtilidadDistribuida` (catálogo) | Atributo requerido para expresar la clave del tipo de dividendo o utilidad distribuida de acuerdo al catálogo. |
    /// | `MontISRAcredRetMexico` | requerido | `dividendos:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el importe o retención del dividendo o utilidad en territorio nacional |
    /// | `MontISRAcredRetExtranjero` | requerido | `dividendos:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el importe o retención del dividendo o utilidad en territorio extranjero |
    /// | `MontRetExtDivExt` | opcional | `dividendos:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo opcional para expresar el monto de la retención en el extranjero sobre dividendos del extranjero |
    /// | `TipoSocDistrDiv` | requerido | `xs:string`; valores: `Sociedad Nacional`, `Sociedad Extranjera` | Atributo requerido para expresar si el dividendo es distribuido por sociedades nacionales o extranjeras. |
    /// | `MontISRAcredNal` | opcional | `dividendos:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo opcional para expresar el monto del ISR acreditable nacional |
    /// | `MontDivAcumNal` | opcional | `dividendos:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo opcional para expresar el monto del dividendo acumulable nacional |
    /// | `MontDivAcumExt` | opcional | `dividendos:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo opcional para expresar el monto del dividendo acumulable extranjero |
    pub struct DividOUtil = "dividendos:DividOUtil";
    spec = DIVID_O_UTIL_SPEC, attributes = &DIVID_O_UTIL_ATTRIBUTES, children = &[];
}

static DIVID_O_UTIL_ATTRIBUTES: [AttributeSpec; 8] = [
    AttributeSpec {
        name: "CveTipDivOUtil",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("c_retenciones:c_TipoDividendoOUtilidadDistribuida"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave del tipo de dividendo o utilidad distribuida de acuerdo al catálogo.",
    },
    AttributeSpec {
        name: "MontISRAcredRetMexico",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("dividendos:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el importe o retención del dividendo o utilidad en territorio nacional",
    },
    AttributeSpec {
        name: "MontISRAcredRetExtranjero",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("dividendos:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el importe o retención del dividendo o utilidad en territorio extranjero",
    },
    AttributeSpec {
        name: "MontRetExtDivExt",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("dividendos:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el monto de la retención en el extranjero sobre dividendos del extranjero",
    },
    AttributeSpec {
        name: "TipoSocDistrDiv",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["Sociedad Nacional", "Sociedad Extranjera"],
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar si el dividendo es distribuido por sociedades nacionales o extranjeras.",
    },
    AttributeSpec {
        name: "MontISRAcredNal",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("dividendos:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el monto del ISR acreditable nacional",
    },
    AttributeSpec {
        name: "MontDivAcumNal",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("dividendos:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el monto del dividendo acumulable nacional",
    },
    AttributeSpec {
        name: "MontDivAcumExt",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("dividendos:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el monto del dividendo acumulable extranjero",
    },
];

static DIVID_O_UTIL_SPEC: ElementSpec = ElementSpec {
    name: "dividendos:DividOUtil",
    namespace: NAMESPACE,
    rust_type: "DividOUtil",
    documentation: "Nodo opcional que expresa los dividendos o utilidades distribuidas del periodo o ejercicio",
    attributes: &DIVID_O_UTIL_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DividOUtil>,
};

define_element! {
    /// Nodo `dividendos:Remanente` (Dividendos 1.0).
    ///
    /// Nodo opcional que expresa el resultado obtenido de la diferencia entre ingresos y egresos de las personas morales que distribuyan anticipos o rendimientos o sociedades de producción, sociedades y asociaciones civiles.
    ///
    /// Se usa dentro de: [`Dividendos`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `ProporcionRem` | opcional | `xs:decimal`; hasta 6 decimales; máximo `9999999999` | Atributo opcional que expresa el porcentaje de participación de sus integrantes o accionistas |
    pub struct Remanente = "dividendos:Remanente";
    spec = REMANENTE_SPEC, attributes = &REMANENTE_ATTRIBUTES, children = &[];
}

static REMANENTE_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "ProporcionRem",
    required: false,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:decimal",
        fraction_digits: Some(6),
        max_inclusive: Some("9999999999"),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo opcional que expresa el porcentaje de participación de sus integrantes o accionistas",
}];

static REMANENTE_SPEC: ElementSpec = ElementSpec {
    name: "dividendos:Remanente",
    namespace: NAMESPACE,
    rust_type: "Remanente",
    documentation: "Nodo opcional que expresa el resultado obtenido de la diferencia entre ingresos y egresos de las personas morales que distribuyan anticipos o rendimientos o sociedades de producción, sociedades y asociaciones civiles.",
    attributes: &REMANENTE_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Remanente>,
};
