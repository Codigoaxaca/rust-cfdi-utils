// Código generado por `cargo run -p xtask -- elements`. No editar.
//! CFDI de Retenciones e Información de Pagos 2.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/esquemas/retencionpago/2/retencionpagov2.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/esquemas/retencionpago/2` |
//! | Prefijo | `retenciones` |
//! | Esquema XSD | <http://www.sat.gob.mx/esquemas/retencionpago/2/retencionpagov2.xsd> |
//! | Uso | Comprobante de retenciones e información de pagos |
//! | Elemento raíz | [`Retenciones`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ChoiceSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de CFDI de Retenciones e Información de Pagos 2.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/esquemas/retencionpago/2";
/// Prefijo canónico del SAT para CFDI de Retenciones e Información de Pagos 2.0.
pub const PREFIX: &str = "retenciones";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/esquemas/retencionpago/2/retencionpagov2.xsd";

/// Metadatos del esquema de CFDI de Retenciones e Información de Pagos 2.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "retenciones20",
    title: "CFDI de Retenciones e Información de Pagos 2.0",
    kind: SchemaKind::Retenciones,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&RETENCIONES_SPEC],
};

define_element! {
    /// Nodo `retenciones:Retenciones` (CFDI de Retenciones e Información de Pagos 2.0).
    ///
    /// Estándar del Comprobante Fiscal Digital por Internet que ampara retenciones e información de pagos. Los importes se expresan en la moneda de pesos mexicanos (MXN).
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:retenciones="http://www.sat.gob.mx/esquemas/retencionpago/2"`
    /// - `xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/esquemas/retencionpago/2 http://www.sat.gob.mx/esquemas/retencionpago/2/retencionpagov2.xsd"`
    /// - `Version="2.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `2.0` | `xs:string` | Atributo requerido con valor prefijado 2.0 que indica la versión del estándar bajo el que se encuentra expresado el comprobante que ampara retenciones e información de pagos. |
    /// | `FolioInt` | opcional | `xs:string`; longitud de 1 a 20; patrón `[0-9a-zA-Z]{1,20}` | Atributo opcional para control interno del contribuyente que expresa el folio del comprobante que ampara retenciones e información de pagos. Permite números y/o letras. |
    /// | `Sello` | requerido | `xs:string` | Atributo requerido para contener el sello digital del comprobante que ampara retenciones e información de pagos, al que hacen referencia las reglas de resolución miscelánea vigente. El sello debe ser expresado como una cadena de texto en formato Base 64. |
    /// | `NoCertificado` | requerido | `xs:string`; longitud 20; patrón `[0-9]{20}` | Atributo requerido para expresar el número de serie del certificado de sello digital que ampara al comprobante de retención e información de pagos, de acuerdo con el acuse correspondiente a 20 posiciones otorgado por el sistema del SAT. |
    /// | `Certificado` | requerido | `xs:string` | Atributo requerido que sirve para incorporar el certificado de sello digital que ampara el comprobante de retención e información de pagos. El certificado debe ser expresado como una cadena de texto en formato Base 64. |
    /// | `FechaExp` | requerido | `tdCFDI:t_FechaH` (`xs:dateTime`); patrón `(20[1-9][0-9])-(0[1-9]\|1[0-2])-(0[1-9]\|[12][0-9]\|3[01])T(([01][0-9]\|2[0-3]):[0-5][0-9]:[0-5][0-9])` | Atributo requerido para la expresión de la fecha y hora de expedición del comprobante que ampara retenciones e información de pagos. Se expresa en la forma AAAA-MM-DDThh:mm:ss y debe corresponder con la hora local donde se expide el comprobante. |
    /// | `LugarExpRetenc` | requerido | `catCFDI:c_CodigoPostal` (catálogo) | Atributo requerido para incorporar el código postal del lugar de expedición del comprobante que ampara retenciones e información de pagos. |
    /// | `CveRetenc` | requerido | `c_retenciones:c_CveRetenc` (catálogo) | Atributo requerido para expresar la clave de la retención e información de pagos de acuerdo al catálogo publicado en internet por el SAT. |
    /// | `DescRetenc` | opcional | `xs:string`; longitud de 1 a 100 | Atributo condicional que expresa la descripción de la retención e información de pagos. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `retenciones:CfdiRetenRelacionados` | opcional | [`CfdiRetenRelacionados`] |
    /// | `retenciones:Emisor` | requerido | [`Emisor`] |
    /// | `retenciones:Receptor` | requerido | [`Receptor`] |
    /// | `retenciones:Periodo` | requerido | [`Periodo`] |
    /// | `retenciones:Totales` | requerido | [`Totales`] |
    /// | `retenciones:Complemento` | opcional | [`Complemento`] |
    /// | `retenciones:Addenda` | opcional | [`Addenda`] |
    pub struct Retenciones = "retenciones:Retenciones";
    order = [
        "retenciones:CfdiRetenRelacionados",
        "retenciones:Emisor",
        "retenciones:Receptor",
        "retenciones:Periodo",
        "retenciones:Totales",
        "retenciones:Complemento",
        "retenciones:Addenda",
    ];
    fixed = [
        ("xmlns:retenciones", "http://www.sat.gob.mx/esquemas/retencionpago/2"),
        ("xmlns:xsi", "http://www.w3.org/2001/XMLSchema-instance"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/esquemas/retencionpago/2 http://www.sat.gob.mx/esquemas/retencionpago/2/retencionpagov2.xsd"),
        ("Version", "2.0"),
    ];
    spec = RETENCIONES_SPEC, attributes = &RETENCIONES_ATTRIBUTES, children = &RETENCIONES_CHILDREN;
}

impl Retenciones {
    /// Nodo hijo `retenciones:CfdiRetenRelacionados` (opcional), si existe.
    ///
    /// Nodo opcional para precisar la información de los comprobantes relacionados.
    pub fn cfdi_reten_relacionados(&self) -> Option<&CfdiRetenRelacionados> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `retenciones:CfdiRetenRelacionados`, creándolo si no existe.
    pub fn cfdi_reten_relacionados_mut(&mut self) -> &mut CfdiRetenRelacionados {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `retenciones:CfdiRetenRelacionados`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para precisar la información de los comprobantes relacionados.
    pub fn add_cfdi_reten_relacionados(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut CfdiRetenRelacionados {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `retenciones:Emisor` (requerido), si existe.
    ///
    /// Nodo requerido para expresar la información del contribuyente emisor del comprobante que ampara retenciones e información de pagos.
    pub fn emisor(&self) -> Option<&Emisor> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `retenciones:Emisor`, creándolo si no existe.
    pub fn emisor_mut(&mut self) -> &mut Emisor {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `retenciones:Emisor`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar la información del contribuyente emisor del comprobante que ampara retenciones e información de pagos.
    pub fn add_emisor(&mut self, attributes: impl IntoAttributes) -> &mut Emisor {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `retenciones:Receptor` (requerido), si existe.
    ///
    /// Nodo requerido para expresar la información del contribuyente receptor del comprobante que ampara retenciones e información de pagos.
    pub fn receptor(&self) -> Option<&Receptor> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `retenciones:Receptor`, creándolo si no existe.
    pub fn receptor_mut(&mut self) -> &mut Receptor {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `retenciones:Receptor`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar la información del contribuyente receptor del comprobante que ampara retenciones e información de pagos.
    pub fn add_receptor(&mut self, attributes: impl IntoAttributes) -> &mut Receptor {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `retenciones:Periodo` (requerido), si existe.
    ///
    /// Nodo requerido para expresar el período que corresponde al comprobante que ampara retenciones e información de pagos.
    pub fn periodo(&self) -> Option<&Periodo> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `retenciones:Periodo`, creándolo si no existe.
    pub fn periodo_mut(&mut self) -> &mut Periodo {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `retenciones:Periodo`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar el período que corresponde al comprobante que ampara retenciones e información de pagos.
    pub fn add_periodo(&mut self, attributes: impl IntoAttributes) -> &mut Periodo {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `retenciones:Totales` (requerido), si existe.
    ///
    /// Nodo requerido para expresar el total de las retenciones e información de los pagos efectuados en el período que ampara el comprobante.
    pub fn totales(&self) -> Option<&Totales> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `retenciones:Totales`, creándolo si no existe.
    pub fn totales_mut(&mut self) -> &mut Totales {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `retenciones:Totales`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar el total de las retenciones e información de los pagos efectuados en el período que ampara el comprobante.
    pub fn add_totales(&mut self, attributes: impl IntoAttributes) -> &mut Totales {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `retenciones:Complemento` (opcional), si existe.
    ///
    /// Nodo opcional donde se incluirá el complemento Timbre Fiscal Digital de manera obligatoria y los nodos complementarios determinados por el SAT, de acuerdo a las disposiciones particulares a un sector o actividad específica.
    pub fn complemento(&self) -> Option<&Complemento> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `retenciones:Complemento`, creándolo si no existe.
    pub fn complemento_mut(&mut self) -> &mut Complemento {
        ElementChildren::child_mut(self)
    }

    /// Agrega un elemento (por ejemplo un complemento) dentro de `retenciones:Complemento`, creándolo si no existe,
    /// y devuelve una referencia mutable al elemento agregado.
    ///
    /// Nodo opcional donde se incluirá el complemento Timbre Fiscal Digital de manera obligatoria y los nodos complementarios determinados por el SAT, de acuerdo a las disposiciones particulares a un sector o actividad específica.
    pub fn add_complemento<E: NodeWrapper>(&mut self, element: E) -> &mut E {
        self.complemento_mut().node_mut().add_element(element)
    }

    /// Nodo hijo `retenciones:Addenda` (opcional), si existe.
    ///
    /// Nodo opcional para recibir las extensiones al formato que sean de utilidad al contribuyente.
    pub fn addenda(&self) -> Option<&Addenda> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `retenciones:Addenda`, creándolo si no existe.
    pub fn addenda_mut(&mut self) -> &mut Addenda {
        ElementChildren::child_mut(self)
    }

    /// Agrega un elemento (por ejemplo un complemento) dentro de `retenciones:Addenda`, creándolo si no existe,
    /// y devuelve una referencia mutable al elemento agregado.
    ///
    /// Nodo opcional para recibir las extensiones al formato que sean de utilidad al contribuyente.
    pub fn add_addenda<E: NodeWrapper>(&mut self, element: E) -> &mut E {
        self.addenda_mut().node_mut().add_element(element)
    }
}

static RETENCIONES_ATTRIBUTES: [AttributeSpec; 9] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("2.0"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido con valor prefijado 2.0 que indica la versión del estándar bajo el que se encuentra expresado el comprobante que ampara retenciones e información de pagos.",
    },
    AttributeSpec {
        name: "FolioInt",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[0-9a-zA-Z]{1,20}"],
            min_length: Some(1),
            max_length: Some(20),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para control interno del contribuyente que expresa el folio del comprobante que ampara retenciones e información de pagos. Permite números y/o letras.",
    },
    AttributeSpec {
        name: "Sello",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para contener el sello digital del comprobante que ampara retenciones e información de pagos, al que hacen referencia las reglas de resolución miscelánea vigente. El sello debe ser expresado como una cadena de texto en formato Base 64.",
    },
    AttributeSpec {
        name: "NoCertificado",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[0-9]{20}"],
            length: Some(20),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el número de serie del certificado de sello digital que ampara al comprobante de retención e información de pagos, de acuerdo con el acuse correspondiente a 20 posiciones otorgado por el sistema del SAT.",
    },
    AttributeSpec {
        name: "Certificado",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que sirve para incorporar el certificado de sello digital que ampara el comprobante de retención e información de pagos. El certificado debe ser expresado como una cadena de texto en formato Base 64.",
    },
    AttributeSpec {
        name: "FechaExp",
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
        documentation: "Atributo requerido para la expresión de la fecha y hora de expedición del comprobante que ampara retenciones e información de pagos. Se expresa en la forma AAAA-MM-DDThh:mm:ss y debe corresponder con la hora local donde se expide el comprobante.",
    },
    AttributeSpec {
        name: "LugarExpRetenc",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_CodigoPostal"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para incorporar el código postal del lugar de expedición del comprobante que ampara retenciones e información de pagos.",
    },
    AttributeSpec {
        name: "CveRetenc",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("c_retenciones:c_CveRetenc"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave de la retención e información de pagos de acuerdo al catálogo publicado en internet por el SAT.",
    },
    AttributeSpec {
        name: "DescRetenc",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(100),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional que expresa la descripción de la retención e información de pagos.",
    },
];

static RETENCIONES_CHILDREN: [ChildSpec; 7] = [
    ChildSpec {
        name: "retenciones:CfdiRetenRelacionados",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &CFDI_RETEN_RELACIONADOS_SPEC,
    },
    ChildSpec {
        name: "retenciones:Emisor",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &EMISOR_SPEC,
    },
    ChildSpec {
        name: "retenciones:Receptor",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &RECEPTOR_SPEC,
    },
    ChildSpec {
        name: "retenciones:Periodo",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &PERIODO_SPEC,
    },
    ChildSpec {
        name: "retenciones:Totales",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &TOTALES_SPEC,
    },
    ChildSpec {
        name: "retenciones:Complemento",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &COMPLEMENTO_SPEC,
    },
    ChildSpec {
        name: "retenciones:Addenda",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &ADDENDA_SPEC,
    },
];

static RETENCIONES_SPEC: ElementSpec = ElementSpec {
    name: "retenciones:Retenciones",
    namespace: NAMESPACE,
    rust_type: "Retenciones",
    documentation: "Estándar del Comprobante Fiscal Digital por Internet que ampara retenciones e información de pagos. Los importes se expresan en la moneda de pesos mexicanos (MXN).",
    attributes: &RETENCIONES_ATTRIBUTES,
    children: &RETENCIONES_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Retenciones>,
};

define_element! {
    /// Nodo `retenciones:CfdiRetenRelacionados` (CFDI de Retenciones e Información de Pagos 2.0).
    ///
    /// Nodo opcional para precisar la información de los comprobantes relacionados.
    ///
    /// Se usa dentro de: [`Retenciones`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TipoRelacion` | requerido | `catCFDI:c_TipoRelacion` (catálogo) | Atributo requerido para indicar la clave de la relación que existe entre éste que se está generando y el comprobante que ampara retenciones e información de pagos previos. |
    /// | `UUID` | requerido | `xs:string`; longitud 36; patrón `[a-f0-9A-F]{8}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{12}` | Atributo requerido para registrar el folio fiscal (UUID) de un comprobante que ampara retención e información de pagos, relacionado con el presente comprobante, ejemplo: Si éste sustituye a un comprobante cancelado. |
    pub struct CfdiRetenRelacionados = "retenciones:CfdiRetenRelacionados";
    spec = CFDI_RETEN_RELACIONADOS_SPEC, attributes = &CFDI_RETEN_RELACIONADOS_ATTRIBUTES, children = &[];
}

static CFDI_RETEN_RELACIONADOS_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "TipoRelacion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_TipoRelacion"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para indicar la clave de la relación que existe entre éste que se está generando y el comprobante que ampara retenciones e información de pagos previos.",
    },
    AttributeSpec {
        name: "UUID",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &[
                "[a-f0-9A-F]{8}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{12}",
            ],
            length: Some(36),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el folio fiscal (UUID) de un comprobante que ampara retención e información de pagos, relacionado con el presente comprobante, ejemplo: Si éste sustituye a un comprobante cancelado.",
    },
];

static CFDI_RETEN_RELACIONADOS_SPEC: ElementSpec = ElementSpec {
    name: "retenciones:CfdiRetenRelacionados",
    namespace: NAMESPACE,
    rust_type: "CfdiRetenRelacionados",
    documentation: "Nodo opcional para precisar la información de los comprobantes relacionados.",
    attributes: &CFDI_RETEN_RELACIONADOS_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<CfdiRetenRelacionados>,
};

define_element! {
    /// Nodo `retenciones:Emisor` (CFDI de Retenciones e Información de Pagos 2.0).
    ///
    /// Nodo requerido para expresar la información del contribuyente emisor del comprobante que ampara retenciones e información de pagos.
    ///
    /// Se usa dentro de: [`Retenciones`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `RfcE` | requerido | `tdCFDI:t_RFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z&Ñ]{3,4}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[A-Z0-9]{2}[0-9A]` | Atributo requerido para registrar la clave del Registro Federal de Contribuyentes correspondiente al contribuyente emisor del comprobante que ampara retenciones e información de pagos, sin guiones o espacios. |
    /// | `NomDenRazSocE` | requerido | `xs:string`; longitud de 1 a 254 | Atributo requerido para registrar el nombre, denominación o razón social del contribuyente inscrito en el RFC, emisor del comprobante que ampara retenciones e información de pagos. |
    /// | `RegimenFiscalE` | requerido | `catCFDI:c_RegimenFiscal` (catálogo) | Atributo requerido para incorporar la clave del régimen del contribuyente emisor del comprobante que ampara retenciones e información de pagos. |
    pub struct Emisor = "retenciones:Emisor";
    spec = EMISOR_SPEC, attributes = &EMISOR_ATTRIBUTES, children = &[];
}

static EMISOR_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "RfcE",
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
        documentation: "Atributo requerido para registrar la clave del Registro Federal de Contribuyentes correspondiente al contribuyente emisor del comprobante que ampara retenciones e información de pagos, sin guiones o espacios.",
    },
    AttributeSpec {
        name: "NomDenRazSocE",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(254),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el nombre, denominación o razón social del contribuyente inscrito en el RFC, emisor del comprobante que ampara retenciones e información de pagos.",
    },
    AttributeSpec {
        name: "RegimenFiscalE",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_RegimenFiscal"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para incorporar la clave del régimen del contribuyente emisor del comprobante que ampara retenciones e información de pagos.",
    },
];

static EMISOR_SPEC: ElementSpec = ElementSpec {
    name: "retenciones:Emisor",
    namespace: NAMESPACE,
    rust_type: "Emisor",
    documentation: "Nodo requerido para expresar la información del contribuyente emisor del comprobante que ampara retenciones e información de pagos.",
    attributes: &EMISOR_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Emisor>,
};

define_element! {
    /// Nodo `retenciones:Receptor` (CFDI de Retenciones e Información de Pagos 2.0).
    ///
    /// Nodo requerido para expresar la información del contribuyente receptor del comprobante que ampara retenciones e información de pagos.
    ///
    /// Se usa dentro de: [`Retenciones`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `NacionalidadR` | requerido | `xs:string`; valores: `Nacional`, `Extranjero` | Atributo requerido para expresar la nacionalidad del receptor del comprobante que ampara retenciones e información de pagos. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `retenciones:Nacional` | opcional, opción A | [`Nacional`] |
    /// | `retenciones:Extranjero` | opcional, opción A | [`Extranjero`] |
    ///
    /// Los nodos de la opción A son excluyentes entre sí (se usan requerido de ellos).
    pub struct Receptor = "retenciones:Receptor";
    order = [
        "retenciones:Nacional",
        "retenciones:Extranjero",
    ];
    spec = RECEPTOR_SPEC, attributes = &RECEPTOR_ATTRIBUTES, children = &RECEPTOR_CHILDREN;
}

impl Receptor {
    /// Nodo hijo `retenciones:Nacional` (opcional), si existe.
    ///
    /// Nodo requerido para expresar la información del contribuyente receptor en caso de que sea de nacionalidad mexicana.
    pub fn nacional(&self) -> Option<&Nacional> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `retenciones:Nacional`, creándolo si no existe.
    pub fn nacional_mut(&mut self) -> &mut Nacional {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `retenciones:Nacional`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar la información del contribuyente receptor en caso de que sea de nacionalidad mexicana.
    pub fn add_nacional(&mut self, attributes: impl IntoAttributes) -> &mut Nacional {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `retenciones:Extranjero` (opcional), si existe.
    ///
    /// Nodo requerido para expresar la información del contribuyente receptor del comprobante que ampara retenciones e información de pagos, cuando sea residente en el extranjero.
    pub fn extranjero(&self) -> Option<&Extranjero> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `retenciones:Extranjero`, creándolo si no existe.
    pub fn extranjero_mut(&mut self) -> &mut Extranjero {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `retenciones:Extranjero`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar la información del contribuyente receptor del comprobante que ampara retenciones e información de pagos, cuando sea residente en el extranjero.
    pub fn add_extranjero(&mut self, attributes: impl IntoAttributes) -> &mut Extranjero {
        ElementChildren::single_child_with(self, attributes)
    }
}

static RECEPTOR_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "NacionalidadR",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:string",
        enumeration: &["Nacional", "Extranjero"],
        white_space: Some("collapse"),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo requerido para expresar la nacionalidad del receptor del comprobante que ampara retenciones e información de pagos.",
}];

static RECEPTOR_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "retenciones:Nacional",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: Some(0),
        element: &NACIONAL_SPEC,
    },
    ChildSpec {
        name: "retenciones:Extranjero",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: Some(0),
        element: &EXTRANJERO_SPEC,
    },
];

static RECEPTOR_SPEC: ElementSpec = ElementSpec {
    name: "retenciones:Receptor",
    namespace: NAMESPACE,
    rust_type: "Receptor",
    documentation: "Nodo requerido para expresar la información del contribuyente receptor del comprobante que ampara retenciones e información de pagos.",
    attributes: &RECEPTOR_ATTRIBUTES,
    children: &RECEPTOR_CHILDREN,
    choices: &[ChoiceSpec {
        min_occurs: 1,
        max_occurs: Some(1),
    }],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Receptor>,
};

define_element! {
    /// Nodo `retenciones:Periodo` (CFDI de Retenciones e Información de Pagos 2.0).
    ///
    /// Nodo requerido para expresar el período que corresponde al comprobante que ampara retenciones e información de pagos.
    ///
    /// Se usa dentro de: [`Retenciones`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `MesIni` | requerido | `c_retenciones:c_Periodo` (catálogo) | Atributo requerido para expresar la clave del mes inicial del período de la retención e información de pagos. |
    /// | `MesFin` | requerido | `c_retenciones:c_Periodo` (catálogo) | Atributo requerido para expresar la clave del mes final del período de la retención e información de pagos. |
    /// | `Ejercicio` | requerido | `c_retenciones:c_Ejercicio` (catálogo) | Atributo requerido para la expresión del ejercicio fiscal (año) de la retención e información de pagos. |
    pub struct Periodo = "retenciones:Periodo";
    spec = PERIODO_SPEC, attributes = &PERIODO_ATTRIBUTES, children = &[];
}

static PERIODO_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "MesIni",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("c_retenciones:c_Periodo"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave del mes inicial del período de la retención e información de pagos.",
    },
    AttributeSpec {
        name: "MesFin",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("c_retenciones:c_Periodo"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave del mes final del período de la retención e información de pagos.",
    },
    AttributeSpec {
        name: "Ejercicio",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("c_retenciones:c_Ejercicio"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la expresión del ejercicio fiscal (año) de la retención e información de pagos.",
    },
];

static PERIODO_SPEC: ElementSpec = ElementSpec {
    name: "retenciones:Periodo",
    namespace: NAMESPACE,
    rust_type: "Periodo",
    documentation: "Nodo requerido para expresar el período que corresponde al comprobante que ampara retenciones e información de pagos.",
    attributes: &PERIODO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Periodo>,
};

define_element! {
    /// Nodo `retenciones:Totales` (CFDI de Retenciones e Información de Pagos 2.0).
    ///
    /// Nodo requerido para expresar el total de las retenciones e información de los pagos efectuados en el período que ampara el comprobante.
    ///
    /// Se usa dentro de: [`Retenciones`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `MontoTotOperacion` | requerido | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo requerido para expresar el total del monto de la operación que se relaciona en el comprobante que ampara retenciones e información de pagos. No se permiten valores negativos. |
    /// | `MontoTotGrav` | requerido | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo requerido para expresar el total del monto gravado de la operación que se relaciona en el comprobante que ampara retenciones e información de pagos. No se permiten valores negativos. |
    /// | `MontoTotExent` | requerido | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo requerido para expresar el total del monto exento de la operación que se relaciona en el comprobante que ampara retenciones e información de pagos. No se permiten valores negativos. |
    /// | `MontoTotRet` | requerido | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo requerido para expresar el monto total de las retenciones. Sumatoria de los montos de retención del nodo ImpRetenidos. No se permiten valores negativos. |
    /// | `UtilidadBimestral` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para expresar el monto de la utilidad bimestral. |
    /// | `ISRCorrespondiente` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para expresar el monto del ISR correspondiente al bimestre. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `retenciones:ImpRetenidos` | 0 o más | [`ImpRetenidos`] |
    pub struct Totales = "retenciones:Totales";
    order = [
        "retenciones:ImpRetenidos",
    ];
    spec = TOTALES_SPEC, attributes = &TOTALES_ATTRIBUTES, children = &TOTALES_CHILDREN;
}

impl Totales {
    /// Agrega un nuevo nodo hijo `retenciones:ImpRetenidos` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para expresar el total de los impuestos retenidos que se desprenden de los conceptos expresados en el comprobante que ampara retenciones e información de pagos.
    pub fn add_imp_retenidos(&mut self, attributes: impl IntoAttributes) -> &mut ImpRetenidos {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `retenciones:ImpRetenidos`, uno por cada conjunto de atributos.
    pub fn multi_imp_retenidos<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_imp_retenidos(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `retenciones:ImpRetenidos`.
    pub fn iter_imp_retenidos(&self) -> impl Iterator<Item = &ImpRetenidos> {
        self.node().elements::<ImpRetenidos>()
    }
}

static TOTALES_ATTRIBUTES: [AttributeSpec; 6] = [
    AttributeSpec {
        name: "MontoTotOperacion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_ImporteMXN"),
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,2})?"],
            fraction_digits: Some(2),
            min_inclusive: Some("0.00"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el total del monto de la operación que se relaciona en el comprobante que ampara retenciones e información de pagos. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "MontoTotGrav",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_ImporteMXN"),
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,2})?"],
            fraction_digits: Some(2),
            min_inclusive: Some("0.00"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el total del monto gravado de la operación que se relaciona en el comprobante que ampara retenciones e información de pagos. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "MontoTotExent",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_ImporteMXN"),
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,2})?"],
            fraction_digits: Some(2),
            min_inclusive: Some("0.00"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el total del monto exento de la operación que se relaciona en el comprobante que ampara retenciones e información de pagos. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "MontoTotRet",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_ImporteMXN"),
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,2})?"],
            fraction_digits: Some(2),
            min_inclusive: Some("0.00"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el monto total de las retenciones. Sumatoria de los montos de retención del nodo ImpRetenidos. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "UtilidadBimestral",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_ImporteMXN"),
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,2})?"],
            fraction_digits: Some(2),
            min_inclusive: Some("0.00"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el monto de la utilidad bimestral.",
    },
    AttributeSpec {
        name: "ISRCorrespondiente",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_ImporteMXN"),
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,2})?"],
            fraction_digits: Some(2),
            min_inclusive: Some("0.00"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el monto del ISR correspondiente al bimestre.",
    },
];

static TOTALES_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "retenciones:ImpRetenidos",
    min_occurs: 0,
    max_occurs: None,
    choice: None,
    element: &IMP_RETENIDOS_SPEC,
}];

static TOTALES_SPEC: ElementSpec = ElementSpec {
    name: "retenciones:Totales",
    namespace: NAMESPACE,
    rust_type: "Totales",
    documentation: "Nodo requerido para expresar el total de las retenciones e información de los pagos efectuados en el período que ampara el comprobante.",
    attributes: &TOTALES_ATTRIBUTES,
    children: &TOTALES_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Totales>,
};

define_element! {
    /// Nodo `retenciones:Complemento` (CFDI de Retenciones e Información de Pagos 2.0).
    ///
    /// Nodo opcional donde se incluirá el complemento Timbre Fiscal Digital de manera obligatoria y los nodos complementarios determinados por el SAT, de acuerdo a las disposiciones particulares a un sector o actividad específica.
    ///
    /// Se usa dentro de: [`Retenciones`].
    ///
    /// # Nodos hijos
    ///
    ///
    /// Puede contener cualquier elemento (`xs:any`), por ejemplo un complemento; agrégalo con `add_element`.
    pub struct Complemento = "retenciones:Complemento";
    spec = COMPLEMENTO_SPEC, attributes = &[], children = &[];
}

static COMPLEMENTO_SPEC: ElementSpec = ElementSpec {
    name: "retenciones:Complemento",
    namespace: NAMESPACE,
    rust_type: "Complemento",
    documentation: "Nodo opcional donde se incluirá el complemento Timbre Fiscal Digital de manera obligatoria y los nodos complementarios determinados por el SAT, de acuerdo a las disposiciones particulares a un sector o actividad específica.",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: true,
    text: None,
    create: crate::elements::new_node::<Complemento>,
};

define_element! {
    /// Nodo `retenciones:Addenda` (CFDI de Retenciones e Información de Pagos 2.0).
    ///
    /// Nodo opcional para recibir las extensiones al formato que sean de utilidad al contribuyente. Para las reglas de uso del mismo, referirse al formato de origen.
    ///
    /// Se usa dentro de: [`Retenciones`].
    ///
    /// # Nodos hijos
    ///
    ///
    /// Puede contener cualquier elemento (`xs:any`), por ejemplo un complemento; agrégalo con `add_element`.
    pub struct Addenda = "retenciones:Addenda";
    spec = ADDENDA_SPEC, attributes = &[], children = &[];
}

static ADDENDA_SPEC: ElementSpec = ElementSpec {
    name: "retenciones:Addenda",
    namespace: NAMESPACE,
    rust_type: "Addenda",
    documentation: "Nodo opcional para recibir las extensiones al formato que sean de utilidad al contribuyente. Para las reglas de uso del mismo, referirse al formato de origen.",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: true,
    text: None,
    create: crate::elements::new_node::<Addenda>,
};

define_element! {
    /// Nodo `retenciones:Nacional` (CFDI de Retenciones e Información de Pagos 2.0).
    ///
    /// Nodo requerido para expresar la información del contribuyente receptor en caso de que sea de nacionalidad mexicana.
    ///
    /// Se usa dentro de: [`Receptor`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `RfcR` | requerido | `tdCFDI:t_RFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z&Ñ]{3,4}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[A-Z0-9]{2}[0-9A]` | Atributo requerido para registrar la clave del Registro Federal de Contribuyentes correspondiente al contribuyente receptor del comprobante que ampara retenciones e información de pagos. |
    /// | `NomDenRazSocR` | requerido | `xs:string`; longitud de 1 a 254 | Atributo requerido para registrar el(los) nombre(s), primer apellido, segundo apellido, según corresponda, denominación o razón social del contribuyente, inscrito en el RFC, del receptor del comprobante que ampara retenciones e información de pagos. |
    /// | `CurpR` | opcional | `tdCFDI:t_CURP` (`xs:string`); longitud 18; patrón `[A-Z][AEIOUX][A-Z]{2}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[MHX]([ABCMTZ]S\|[BCJMOT]C\|[CNPST]L\|[GNQ]T\|[GQS]R\|C[MH]\|[MY]N\|[DH]G\|NE\|VZ\|DF\|SP)[BCDFGHJ-NP-TV-Z]{3}[0-9A-Z][0-9]` | Atributo opcional para la Clave Única del Registro Poblacional del contribuyente receptor del comprobante que ampara retenciones e información de pagos. |
    /// | `DomicilioFiscalR` | requerido | `xs:string`; longitud 5; patrón `[0-9]{5}` | Atributo requerido para registrar el código postal del domicilio fiscal del receptor del comprobante que ampara retenciones e información de pagos. |
    pub struct Nacional = "retenciones:Nacional";
    spec = NACIONAL_SPEC, attributes = &NACIONAL_ATTRIBUTES, children = &[];
}

static NACIONAL_ATTRIBUTES: [AttributeSpec; 4] = [
    AttributeSpec {
        name: "RfcR",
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
        documentation: "Atributo requerido para registrar la clave del Registro Federal de Contribuyentes correspondiente al contribuyente receptor del comprobante que ampara retenciones e información de pagos.",
    },
    AttributeSpec {
        name: "NomDenRazSocR",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(254),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el(los) nombre(s), primer apellido, segundo apellido, según corresponda, denominación o razón social del contribuyente, inscrito en el RFC, del receptor del comprobante que ampara retenciones e información de pagos.",
    },
    AttributeSpec {
        name: "CurpR",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_CURP"),
            base: "xs:string",
            patterns: &[
                "[A-Z][AEIOUX][A-Z]{2}[0-9]{2}(0[1-9]|1[012])(0[1-9]|[12][0-9]|3[01])[MHX]([ABCMTZ]S|[BCJMOT]C|[CNPST]L|[GNQ]T|[GQS]R|C[MH]|[MY]N|[DH]G|NE|VZ|DF|SP)[BCDFGHJ-NP-TV-Z]{3}[0-9A-Z][0-9]",
            ],
            length: Some(18),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para la Clave Única del Registro Poblacional del contribuyente receptor del comprobante que ampara retenciones e información de pagos.",
    },
    AttributeSpec {
        name: "DomicilioFiscalR",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[0-9]{5}"],
            length: Some(5),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el código postal del domicilio fiscal del receptor del comprobante que ampara retenciones e información de pagos.",
    },
];

static NACIONAL_SPEC: ElementSpec = ElementSpec {
    name: "retenciones:Nacional",
    namespace: NAMESPACE,
    rust_type: "Nacional",
    documentation: "Nodo requerido para expresar la información del contribuyente receptor en caso de que sea de nacionalidad mexicana.",
    attributes: &NACIONAL_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Nacional>,
};

define_element! {
    /// Nodo `retenciones:Extranjero` (CFDI de Retenciones e Información de Pagos 2.0).
    ///
    /// Nodo requerido para expresar la información del contribuyente receptor del comprobante que ampara retenciones e información de pagos, cuando sea residente en el extranjero.
    ///
    /// Se usa dentro de: [`Receptor`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `NumRegIdTribR` | opcional | `xs:string`; longitud de 1 a 20 | Atributo opcional para expresar el número de registro de identificación fiscal del receptor del comprobante que ampara retenciones e información de pagos, cuando sea residente en el extranjero. |
    /// | `NomDenRazSocR` | requerido | `xs:string`; longitud de 1 a 300 | Atributo requerido para expresar el nombre, denominación o razón social del receptor del comprobante que ampara retenciones e información de pagos, cuando sea residente en el extranjero. |
    pub struct Extranjero = "retenciones:Extranjero";
    spec = EXTRANJERO_SPEC, attributes = &EXTRANJERO_ATTRIBUTES, children = &[];
}

static EXTRANJERO_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "NumRegIdTribR",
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
        documentation: "Atributo opcional para expresar el número de registro de identificación fiscal del receptor del comprobante que ampara retenciones e información de pagos, cuando sea residente en el extranjero.",
    },
    AttributeSpec {
        name: "NomDenRazSocR",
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
        documentation: "Atributo requerido para expresar el nombre, denominación o razón social del receptor del comprobante que ampara retenciones e información de pagos, cuando sea residente en el extranjero.",
    },
];

static EXTRANJERO_SPEC: ElementSpec = ElementSpec {
    name: "retenciones:Extranjero",
    namespace: NAMESPACE,
    rust_type: "Extranjero",
    documentation: "Nodo requerido para expresar la información del contribuyente receptor del comprobante que ampara retenciones e información de pagos, cuando sea residente en el extranjero.",
    attributes: &EXTRANJERO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Extranjero>,
};

define_element! {
    /// Nodo `retenciones:ImpRetenidos` (CFDI de Retenciones e Información de Pagos 2.0).
    ///
    /// Nodo opcional para expresar el total de los impuestos retenidos que se desprenden de los conceptos expresados en el comprobante que ampara retenciones e información de pagos.
    ///
    /// Se usa dentro de: [`Totales`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `BaseRet` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo opcional para expresar la base del impuesto, que puede ser la diferencia entre los ingresos percibidos y las deducciones autorizadas. No se permiten valores negativos. |
    /// | `ImpuestoRet` | opcional | `catCFDI:c_Impuesto` (catálogo) | Atributo opcional para señalar el tipo de impuesto retenido del período o ejercicio conforme al catálogo. |
    /// | `MontoRet` | requerido | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo requerido para expresar el importe del impuesto retenido en el período o ejercicio que se relaciona en el comprobante que ampara retenciones e información de pagos. No se permiten valores negativos. |
    /// | `TipoPagoRet` | requerido | `c_retenciones:c_TipoPagoRet` (catálogo) | Atributo requerido para precisar la clave del tipo del efecto que se le da al monto de la retención. |
    pub struct ImpRetenidos = "retenciones:ImpRetenidos";
    spec = IMP_RETENIDOS_SPEC, attributes = &IMP_RETENIDOS_ATTRIBUTES, children = &[];
}

static IMP_RETENIDOS_ATTRIBUTES: [AttributeSpec; 4] = [
    AttributeSpec {
        name: "BaseRet",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_ImporteMXN"),
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,2})?"],
            fraction_digits: Some(2),
            min_inclusive: Some("0.00"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar la base del impuesto, que puede ser la diferencia entre los ingresos percibidos y las deducciones autorizadas. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "ImpuestoRet",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Impuesto"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para señalar el tipo de impuesto retenido del período o ejercicio conforme al catálogo.",
    },
    AttributeSpec {
        name: "MontoRet",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_ImporteMXN"),
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,2})?"],
            fraction_digits: Some(2),
            min_inclusive: Some("0.00"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el importe del impuesto retenido en el período o ejercicio que se relaciona en el comprobante que ampara retenciones e información de pagos. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "TipoPagoRet",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("c_retenciones:c_TipoPagoRet"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para precisar la clave del tipo del efecto que se le da al monto de la retención.",
    },
];

static IMP_RETENIDOS_SPEC: ElementSpec = ElementSpec {
    name: "retenciones:ImpRetenidos",
    namespace: NAMESPACE,
    rust_type: "ImpRetenidos",
    documentation: "Nodo opcional para expresar el total de los impuestos retenidos que se desprenden de los conceptos expresados en el comprobante que ampara retenciones e información de pagos.",
    attributes: &IMP_RETENIDOS_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ImpRetenidos>,
};
