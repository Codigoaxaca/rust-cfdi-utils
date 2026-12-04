// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Pagos a Extranjeros 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/esquemas/retencionpago/1/pagosaextranjeros/pagosaextranjeros.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/esquemas/retencionpago/1/pagosaextranjeros` |
//! | Prefijo | `pagosaextranjeros` |
//! | Esquema XSD | <http://www.sat.gob.mx/esquemas/retencionpago/1/pagosaextranjeros/pagosaextranjeros.xsd> |
//! | Uso | Complemento del comprobante de retenciones (`retenciones:Complemento`) |
//! | Elemento raíz | [`Pagosaextranjeros`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Pagos a Extranjeros 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/esquemas/retencionpago/1/pagosaextranjeros";
/// Prefijo canónico del SAT para Pagos a Extranjeros 1.0.
pub const PREFIX: &str = "pagosaextranjeros";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/esquemas/retencionpago/1/pagosaextranjeros/pagosaextranjeros.xsd";

/// Metadatos del esquema de Pagos a Extranjeros 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "pagosaextranjeros10",
    title: "Pagos a Extranjeros 1.0",
    kind: SchemaKind::ComplementoRetenciones,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&PAGOSAEXTRANJEROS_SPEC],
};

define_element! {
    /// Nodo `pagosaextranjeros:Pagosaextranjeros` (Pagos a Extranjeros 1.0).
    ///
    /// Complemento para expresar los pagos que se realizan a residentes en el extranjero
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:pagosaextranjeros="http://www.sat.gob.mx/esquemas/retencionpago/1/pagosaextranjeros"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/esquemas/retencionpago/1/pagosaextranjeros http://www.sat.gob.mx/esquemas/retencionpago/1/pagosaextranjeros/pagosaextranjeros.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:anySimpleType` | Atributo requerido con valor prefijado que indica la versión del complemento de pagos realizados a residentes a residentes en el extranjero |
    /// | `EsBenefEfectDelCobro` | requerido | `xs:string`; valores: `SI`, `NO` | Atributo requerido para expresar si el beneficiario del pago es la misma persona que retiene |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `pagosaextranjeros:NoBeneficiario` | opcional | [`NoBeneficiario`] |
    /// | `pagosaextranjeros:Beneficiario` | opcional | [`Beneficiario`] |
    pub struct Pagosaextranjeros = "pagosaextranjeros:Pagosaextranjeros";
    order = [
        "pagosaextranjeros:NoBeneficiario",
        "pagosaextranjeros:Beneficiario",
    ];
    fixed = [
        ("xmlns:pagosaextranjeros", "http://www.sat.gob.mx/esquemas/retencionpago/1/pagosaextranjeros"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/esquemas/retencionpago/1/pagosaextranjeros http://www.sat.gob.mx/esquemas/retencionpago/1/pagosaextranjeros/pagosaextranjeros.xsd"),
        ("Version", "1.0"),
    ];
    spec = PAGOSAEXTRANJEROS_SPEC, attributes = &PAGOSAEXTRANJEROS_ATTRIBUTES, children = &PAGOSAEXTRANJEROS_CHILDREN;
}

impl Pagosaextranjeros {
    /// Nodo hijo `pagosaextranjeros:NoBeneficiario` (opcional), si existe.
    ///
    /// Nodo opcional para expresar la información del residente extranjero efectivo del cobro
    pub fn no_beneficiario(&self) -> Option<&NoBeneficiario> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `pagosaextranjeros:NoBeneficiario`, creándolo si no existe.
    pub fn no_beneficiario_mut(&mut self) -> &mut NoBeneficiario {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `pagosaextranjeros:NoBeneficiario`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para expresar la información del residente extranjero efectivo del cobro
    pub fn add_no_beneficiario(&mut self, attributes: impl IntoAttributes) -> &mut NoBeneficiario {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `pagosaextranjeros:Beneficiario` (opcional), si existe.
    ///
    /// Nodo opcional para precisar la información del representante para efectos fiscales en México
    pub fn beneficiario(&self) -> Option<&Beneficiario> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `pagosaextranjeros:Beneficiario`, creándolo si no existe.
    pub fn beneficiario_mut(&mut self) -> &mut Beneficiario {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `pagosaextranjeros:Beneficiario`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para precisar la información del representante para efectos fiscales en México
    pub fn add_beneficiario(&mut self, attributes: impl IntoAttributes) -> &mut Beneficiario {
        ElementChildren::single_child_with(self, attributes)
    }
}

static PAGOSAEXTRANJEROS_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:anySimpleType",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido con valor prefijado que indica la versión del complemento de pagos realizados a residentes a residentes en el extranjero",
    },
    AttributeSpec {
        name: "EsBenefEfectDelCobro",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["SI", "NO"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar si el beneficiario del pago es la misma persona que retiene",
    },
];

static PAGOSAEXTRANJEROS_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "pagosaextranjeros:NoBeneficiario",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &NO_BENEFICIARIO_SPEC,
    },
    ChildSpec {
        name: "pagosaextranjeros:Beneficiario",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &BENEFICIARIO_SPEC,
    },
];

static PAGOSAEXTRANJEROS_SPEC: ElementSpec = ElementSpec {
    name: "pagosaextranjeros:Pagosaextranjeros",
    namespace: NAMESPACE,
    rust_type: "Pagosaextranjeros",
    documentation: "Complemento para expresar los pagos que se realizan a residentes en el extranjero",
    attributes: &PAGOSAEXTRANJEROS_ATTRIBUTES,
    children: &PAGOSAEXTRANJEROS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Pagosaextranjeros>,
};

define_element! {
    /// Nodo `pagosaextranjeros:NoBeneficiario` (Pagos a Extranjeros 1.0).
    ///
    /// Nodo opcional para expresar la información del residente extranjero efectivo del cobro
    ///
    /// Se usa dentro de: [`Pagosaextranjeros`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `PaisDeResidParaEfecFisc` | requerido | `c_retenciones:c_Pais` (catálogo) | Atributo requerido para expresar la clave del país de residencia del extranjero, conforme al catálogo. |
    /// | `ConceptoPago` | requerido | `c_retenciones:c_TipoContribuyenteSujetoRetencion` (catálogo) | Atributo requerido para expresar el tipo contribuyente sujeto a la retención, conforme al catálogo. |
    /// | `DescripcionConcepto` | requerido | `xs:string`; longitud de 1 a 255 | Atributo requerido para expresar la descripción de la definición del pago del residente en el extranjero |
    pub struct NoBeneficiario = "pagosaextranjeros:NoBeneficiario";
    spec = NO_BENEFICIARIO_SPEC, attributes = &NO_BENEFICIARIO_ATTRIBUTES, children = &[];
}

static NO_BENEFICIARIO_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "PaisDeResidParaEfecFisc",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("c_retenciones:c_Pais"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave del país de residencia del extranjero, conforme al catálogo.",
    },
    AttributeSpec {
        name: "ConceptoPago",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("c_retenciones:c_TipoContribuyenteSujetoRetencion"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el tipo contribuyente sujeto a la retención, conforme al catálogo.",
    },
    AttributeSpec {
        name: "DescripcionConcepto",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(255),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la descripción de la definición del pago del residente en el extranjero",
    },
];

static NO_BENEFICIARIO_SPEC: ElementSpec = ElementSpec {
    name: "pagosaextranjeros:NoBeneficiario",
    namespace: NAMESPACE,
    rust_type: "NoBeneficiario",
    documentation: "Nodo opcional para expresar la información del residente extranjero efectivo del cobro",
    attributes: &NO_BENEFICIARIO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<NoBeneficiario>,
};

define_element! {
    /// Nodo `pagosaextranjeros:Beneficiario` (Pagos a Extranjeros 1.0).
    ///
    /// Nodo opcional para precisar la información del representante para efectos fiscales en México
    ///
    /// Se usa dentro de: [`Pagosaextranjeros`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `RFC` | requerido | `pagosaextranjeros:t_RFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z,Ñ,&]{3,4}[0-9]{2}[0-1][0-9][0-3][0-9][A-Z,0-9][A-Z,0-9][0-9,A-Z]` | Atributo requerido para expresar la clave del registro federal de contribuyentes del representante legal en México |
    /// | `CURP` | requerido | `pagosaextranjeros:t_CURP` (`xs:string`); longitud 18; patrón `[A-Z][A,E,I,O,U,X][A-Z]{2}[0-9]{2}[0-1][0-9][0-3][0-9][M,H,X][A-Z]{2}[B,C,D,F,G,H,J,K,L,M,N,Ñ,P,Q,R,S,T,V,W,X,Y,Z]{3}[0-9,A-Z][0-9]` | Atributo requerido para la expresión de la CURP del representante legal |
    /// | `NomDenRazSocB` | requerido | `xs:string`; longitud de 1 a 300 | Atributo requerido para expresar el nombre, denominación o razón social del contribuyente en México |
    /// | `ConceptoPago` | requerido | `c_retenciones:c_TipoContribuyenteSujetoRetencion` (catálogo) | Atributo requerido para expresar el tipo de contribuyente sujeto a la retención, conforme al catálogo. |
    /// | `DescripcionConcepto` | requerido | `xs:string`; longitud de 1 a 255 | Atributo requerido para expresar la descripción de la definición del pago del residente en el extranjero |
    pub struct Beneficiario = "pagosaextranjeros:Beneficiario";
    spec = BENEFICIARIO_SPEC, attributes = &BENEFICIARIO_ATTRIBUTES, children = &[];
}

static BENEFICIARIO_ATTRIBUTES: [AttributeSpec; 5] = [
    AttributeSpec {
        name: "RFC",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("pagosaextranjeros:t_RFC"),
            base: "xs:string",
            patterns: &["[A-Z,Ñ,&]{3,4}[0-9]{2}[0-1][0-9][0-3][0-9][A-Z,0-9][A-Z,0-9][0-9,A-Z]"],
            min_length: Some(12),
            max_length: Some(13),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave del registro federal de contribuyentes del representante legal en México",
    },
    AttributeSpec {
        name: "CURP",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("pagosaextranjeros:t_CURP"),
            base: "xs:string",
            patterns: &[
                "[A-Z][A,E,I,O,U,X][A-Z]{2}[0-9]{2}[0-1][0-9][0-3][0-9][M,H,X][A-Z]{2}[B,C,D,F,G,H,J,K,L,M,N,Ñ,P,Q,R,S,T,V,W,X,Y,Z]{3}[0-9,A-Z][0-9]",
            ],
            length: Some(18),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la expresión de la CURP del representante legal",
    },
    AttributeSpec {
        name: "NomDenRazSocB",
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
        documentation: "Atributo requerido para expresar el nombre, denominación o razón social del contribuyente en México",
    },
    AttributeSpec {
        name: "ConceptoPago",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("c_retenciones:c_TipoContribuyenteSujetoRetencion"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el tipo de contribuyente sujeto a la retención, conforme al catálogo.",
    },
    AttributeSpec {
        name: "DescripcionConcepto",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(255),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la descripción de la definición del pago del residente en el extranjero",
    },
];

static BENEFICIARIO_SPEC: ElementSpec = ElementSpec {
    name: "pagosaextranjeros:Beneficiario",
    namespace: NAMESPACE,
    rust_type: "Beneficiario",
    documentation: "Nodo opcional para precisar la información del representante para efectos fiscales en México",
    attributes: &BENEFICIARIO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Beneficiario>,
};
