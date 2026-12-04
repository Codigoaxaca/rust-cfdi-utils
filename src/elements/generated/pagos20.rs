// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Recepción de pagos 2.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/Pagos/Pagos20.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/Pagos20` |
//! | Prefijo | `pago20` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/Pagos/Pagos20.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`Pagos`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Recepción de pagos 2.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/Pagos20";
/// Prefijo canónico del SAT para Recepción de pagos 2.0.
pub const PREFIX: &str = "pago20";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/sitio_internet/cfd/Pagos/Pagos20.xsd";

/// Metadatos del esquema de Recepción de pagos 2.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "pagos20",
    title: "Recepción de pagos 2.0",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&PAGOS_SPEC],
};

define_element! {
    /// Nodo `pago20:Pagos` (Recepción de pagos 2.0).
    ///
    /// Complemento para el Comprobante Fiscal Digital por Internet (CFDI) para registrar información sobre la recepción de pagos. El emisor de este complemento para recepción de pagos debe ser quien las leyes le obligue a expedir comprobantes por los actos o actividades que realicen, por los ingresos que se perciban o por las retenciones de contribuciones que efectúen.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:pago20="http://www.sat.gob.mx/Pagos20"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/Pagos20 http://www.sat.gob.mx/sitio_internet/cfd/Pagos/Pagos20.xsd"`
    /// - `Version="2.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `2.0` | `xs:string` | Atributo requerido que indica la versión del complemento para recepción de pagos. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `pago20:Totales` | requerido | [`Totales`] |
    /// | `pago20:Pago` | 1 o más | [`Pago`] |
    pub struct Pagos = "pago20:Pagos";
    order = [
        "pago20:Totales",
        "pago20:Pago",
    ];
    fixed = [
        ("xmlns:pago20", "http://www.sat.gob.mx/Pagos20"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/Pagos20 http://www.sat.gob.mx/sitio_internet/cfd/Pagos/Pagos20.xsd"),
        ("Version", "2.0"),
    ];
    spec = PAGOS_SPEC, attributes = &PAGOS_ATTRIBUTES, children = &PAGOS_CHILDREN;
}

impl Pagos {
    /// Nodo hijo `pago20:Totales` (requerido), si existe.
    ///
    /// Nodo requerido para especificar el monto total de los pagos y el total de los impuestos, deben ser expresados en MXN.
    pub fn totales(&self) -> Option<&Totales> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `pago20:Totales`, creándolo si no existe.
    pub fn totales_mut(&mut self) -> &mut Totales {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `pago20:Totales`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para especificar el monto total de los pagos y el total de los impuestos, deben ser expresados en MXN.
    pub fn add_totales(&mut self, attributes: impl IntoAttributes) -> &mut Totales {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Agrega un nuevo nodo hijo `pago20:Pago` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Elemento requerido para incorporar la información de la recepción de pagos.
    pub fn add_pago(&mut self, attributes: impl IntoAttributes) -> &mut Pago {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `pago20:Pago`, uno por cada conjunto de atributos.
    pub fn multi_pago<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_pago(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `pago20:Pago`.
    pub fn iter_pago(&self) -> impl Iterator<Item = &Pago> {
        self.node().elements::<Pago>()
    }
}

static PAGOS_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "Version",
    required: true,
    fixed: Some("2.0"),
    default: None,
    value: ValueSpec {
        base: "xs:string",
        white_space: Some("collapse"),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo requerido que indica la versión del complemento para recepción de pagos.",
}];

static PAGOS_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "pago20:Totales",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &TOTALES_SPEC,
    },
    ChildSpec {
        name: "pago20:Pago",
        min_occurs: 1,
        max_occurs: None,
        choice: None,
        element: &PAGO_SPEC,
    },
];

static PAGOS_SPEC: ElementSpec = ElementSpec {
    name: "pago20:Pagos",
    namespace: NAMESPACE,
    rust_type: "Pagos",
    documentation: "Complemento para el Comprobante Fiscal Digital por Internet (CFDI) para registrar información sobre la recepción de pagos. El emisor de este complemento para recepción de pagos debe ser quien las leyes le obligue a expedir comprobantes por los actos o actividades que realicen, por los ingresos que se perciban o por las retenciones de contribuciones que efectúen.",
    attributes: &PAGOS_ATTRIBUTES,
    children: &PAGOS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Pagos>,
};

define_element! {
    /// Nodo `pago20:Totales` (Recepción de pagos 2.0).
    ///
    /// Nodo requerido para especificar el monto total de los pagos y el total de los impuestos, deben ser expresados en MXN.
    ///
    /// Se usa dentro de: [`Pagos`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TotalRetencionesIVA` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para expresar el total de los impuestos retenidos de IVA que se desprenden de los pagos. No se permiten valores negativos. |
    /// | `TotalRetencionesISR` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para expresar el total de los impuestos retenidos de ISR que se desprenden de los pagos. No se permiten valores negativos. |
    /// | `TotalRetencionesIEPS` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para expresar el total de los impuestos retenidos de IEPS que se desprenden de los pagos. No se permiten valores negativos. |
    /// | `TotalTrasladosBaseIVA16` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para expresar el total de la base de IVA trasladado a la tasa del 16% que se desprende de los pagos. No se permiten valores negativos. |
    /// | `TotalTrasladosImpuestoIVA16` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para expresar el total de los impuestos de IVA trasladado a la tasa del 16% que se desprenden de los pagos. No se permiten valores negativos. |
    /// | `TotalTrasladosBaseIVA8` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para expresar el total de la base de IVA trasladado a la tasa del 8% que se desprende de los pagos. No se permiten valores negativos. |
    /// | `TotalTrasladosImpuestoIVA8` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para expresar el total de los impuestos de IVA trasladado a la tasa del 8% que se desprenden de los pagos. No se permiten valores negativos. |
    /// | `TotalTrasladosBaseIVA0` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para expresar el total de la base de IVA trasladado a la tasa del 0% que se desprende de los pagos. No se permiten valores negativos. |
    /// | `TotalTrasladosImpuestoIVA0` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para expresar el total de los impuestos de IVA trasladado a la tasa del 0% que se desprenden de los pagos. No se permiten valores negativos. |
    /// | `TotalTrasladosBaseIVAExento` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para expresar el total de la base de IVA trasladado exento que se desprende de los pagos. No se permiten valores negativos. |
    /// | `MontoTotalPagos` | requerido | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo requerido para expresar el total de los pagos que se desprenden de los nodos Pago. No se permiten valores negativos. |
    pub struct Totales = "pago20:Totales";
    spec = TOTALES_SPEC, attributes = &TOTALES_ATTRIBUTES, children = &[];
}

static TOTALES_ATTRIBUTES: [AttributeSpec; 11] = [
    AttributeSpec {
        name: "TotalRetencionesIVA",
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
        documentation: "Atributo condicional para expresar el total de los impuestos retenidos de IVA que se desprenden de los pagos. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "TotalRetencionesISR",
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
        documentation: "Atributo condicional para expresar el total de los impuestos retenidos de ISR que se desprenden de los pagos. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "TotalRetencionesIEPS",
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
        documentation: "Atributo condicional para expresar el total de los impuestos retenidos de IEPS que se desprenden de los pagos. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "TotalTrasladosBaseIVA16",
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
        documentation: "Atributo condicional para expresar el total de la base de IVA trasladado a la tasa del 16% que se desprende de los pagos. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "TotalTrasladosImpuestoIVA16",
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
        documentation: "Atributo condicional para expresar el total de los impuestos de IVA trasladado a la tasa del 16% que se desprenden de los pagos. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "TotalTrasladosBaseIVA8",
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
        documentation: "Atributo condicional para expresar el total de la base de IVA trasladado a la tasa del 8% que se desprende de los pagos. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "TotalTrasladosImpuestoIVA8",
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
        documentation: "Atributo condicional para expresar el total de los impuestos de IVA trasladado a la tasa del 8% que se desprenden de los pagos. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "TotalTrasladosBaseIVA0",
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
        documentation: "Atributo condicional para expresar el total de la base de IVA trasladado a la tasa del 0% que se desprende de los pagos. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "TotalTrasladosImpuestoIVA0",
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
        documentation: "Atributo condicional para expresar el total de los impuestos de IVA trasladado a la tasa del 0% que se desprenden de los pagos. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "TotalTrasladosBaseIVAExento",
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
        documentation: "Atributo condicional para expresar el total de la base de IVA trasladado exento que se desprende de los pagos. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "MontoTotalPagos",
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
        documentation: "Atributo requerido para expresar el total de los pagos que se desprenden de los nodos Pago. No se permiten valores negativos.",
    },
];

static TOTALES_SPEC: ElementSpec = ElementSpec {
    name: "pago20:Totales",
    namespace: NAMESPACE,
    rust_type: "Totales",
    documentation: "Nodo requerido para especificar el monto total de los pagos y el total de los impuestos, deben ser expresados en MXN.",
    attributes: &TOTALES_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Totales>,
};

define_element! {
    /// Nodo `pago20:Pago` (Recepción de pagos 2.0).
    ///
    /// Elemento requerido para incorporar la información de la recepción de pagos.
    ///
    /// Se usa dentro de: [`Pagos`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `FechaPago` | requerido | `tdCFDI:t_FechaH` (`xs:dateTime`); patrón `(20[1-9][0-9])-(0[1-9]\|1[0-2])-(0[1-9]\|[12][0-9]\|3[01])T(([01][0-9]\|2[0-3]):[0-5][0-9]:[0-5][0-9])` | Atributo requerido para expresar la fecha y hora en la que el beneficiario recibe el pago. Se expresa en la forma aaaa-mm-ddThh:mm:ss, de acuerdo con la especificación ISO 8601.En caso de no contar con la hora se debe registrar 12:00:00. |
    /// | `FormaDePagoP` | requerido | `catCFDI:c_FormaPago` (catálogo) | Atributo requerido para expresar la clave de la forma en que se realiza el pago. |
    /// | `MonedaP` | requerido | `catCFDI:c_Moneda` (catálogo) | Atributo requerido para identificar la clave de la moneda utilizada para realizar el pago conforme a la especificación ISO 4217. Cuando se usa moneda nacional se registra MXN. El atributo Pagos:Pago:Monto debe ser expresado en la moneda registrada en este atributo. |
    /// | `TipoCambioP` | opcional | `xs:decimal`; hasta 6 decimales; mínimo `0.000001` | Atributo condicional para expresar el tipo de cambio de la moneda a la fecha en que se realizó el pago. El valor debe reflejar el número de pesos mexicanos que equivalen a una unidad de la divisa señalada en el atributo MonedaP. Es requerido cuando el atributo MonedaP es diferente a MXN. |
    /// | `Monto` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para expresar el importe del pago. |
    /// | `NumOperacion` | opcional | `xs:string`; longitud de 1 a 100; patrón `[^\|]{1,100}` | Atributo condicional para expresar el número de cheque, número de autorización, número de referencia, clave de rastreo en caso de ser SPEI, línea de captura o algún número de referencia análogo que identifique la operación que ampara el pago efectuado. |
    /// | `RfcEmisorCtaOrd` | opcional | `xs:string`; longitud de 12 a 13; patrón `XEXX010101000\|[A-Z&Ñ]{3}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[A-Z0-9]{2}[0-9A]` | Atributo condicional para expresar la clave RFC de la entidad emisora de la cuenta origen, es decir, la operadora, el banco, la institución financiera, emisor de monedero electrónico, etc., en caso de ser extranjero colocar XEXX010101000, considerar las reglas de obligatoriedad publicadas en la página del SAT para éste atributo de acuerdo con el catálogo catCFDI:c\_FormaPago. |
    /// | `NomBancoOrdExt` | opcional | `xs:string`; longitud de 1 a 300; patrón `[^\|]{1,300}` | Atributo condicional para expresar el nombre del banco ordenante, es requerido en caso de ser extranjero. Considerar las reglas de obligatoriedad publicadas en la página del SAT para éste atributo de acuerdo con el catálogo catCFDI:c\_FormaPago. |
    /// | `CtaOrdenante` | opcional | `xs:string`; longitud de 10 a 50; patrón `[A-Z0-9_]{10,50}` | Atributo condicional para incorporar el número de la cuenta con la que se realizó el pago. Considerar las reglas de obligatoriedad publicadas en la página del SAT para éste atributo de acuerdo con el catálogo catCFDI:c\_FormaPago. |
    /// | `RfcEmisorCtaBen` | opcional | `tdCFDI:t_RFC_PM` (`xs:string`); longitud mínima 12; patrón `[A-Z&Ñ]{3}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[A-Z0-9]{2}[0-9A]` | Atributo condicional para expresar la clave RFC de la entidad operadora de la cuenta destino, es decir, la operadora, el banco, la institución financiera, emisor de monedero electrónico, etc. Considerar las reglas de obligatoriedad publicadas en la página del SAT para éste atributo de acuerdo con el catálogo catCFDI:c\_FormaPago. |
    /// | `CtaBeneficiario` | opcional | `xs:string`; longitud de 10 a 50; patrón `[A-Z0-9_]{10,50}` | Atributo condicional para incorporar el número de cuenta en donde se recibió el pago. Considerar las reglas de obligatoriedad publicadas en la página del SAT para éste atributo de acuerdo con el catálogo catCFDI:c\_FormaPago. |
    /// | `TipoCadPago` | opcional | `catPagos:c_TipoCadenaPago` (catálogo) | Atributo condicional para identificar la clave del tipo de cadena de pago que genera la entidad receptora del pago. Considerar las reglas de obligatoriedad publicadas en la página del SAT para éste atributo de acuerdo con el catálogo catCFDI:c\_FormaPago. |
    /// | `CertPago` | opcional | `xs:base64Binary` | Atributo condicional que sirve para incorporar el certificado que ampara al pago, como una cadena de texto en formato base 64. Es requerido en caso de que el atributo TipoCadPago contenga información. |
    /// | `CadPago` | opcional | `xs:string`; longitud de 1 a 8192 | Atributo condicional para expresar la cadena original del comprobante de pago generado por la entidad emisora de la cuenta beneficiaria. Es requerido en caso de que el atributo TipoCadPago contenga información. |
    /// | `SelloPago` | opcional | `xs:base64Binary` | Atributo condicional para integrar el sello digital que se asocie al pago. La entidad que emite el comprobante de pago, ingresa una cadena original y el sello digital en una sección de dicho comprobante, este sello digital es el que se debe registrar en este atributo. Debe ser expresado como una cadena de texto en formato base 64. Es requerido en caso de que el atributo TipoCadPago contenga información. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `pago20:DoctoRelacionado` | 1 o más | [`DoctoRelacionado`] |
    /// | `pago20:ImpuestosP` | opcional | [`ImpuestosP`] |
    pub struct Pago = "pago20:Pago";
    order = [
        "pago20:DoctoRelacionado",
        "pago20:ImpuestosP",
    ];
    spec = PAGO_SPEC, attributes = &PAGO_ATTRIBUTES, children = &PAGO_CHILDREN;
}

impl Pago {
    /// Agrega un nuevo nodo hijo `pago20:DoctoRelacionado` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar la lista de documentos relacionados con los pagos.
    pub fn add_docto_relacionado(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut DoctoRelacionado {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `pago20:DoctoRelacionado`, uno por cada conjunto de atributos.
    pub fn multi_docto_relacionado<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_docto_relacionado(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `pago20:DoctoRelacionado`.
    pub fn iter_docto_relacionado(&self) -> impl Iterator<Item = &DoctoRelacionado> {
        self.node().elements::<DoctoRelacionado>()
    }

    /// Nodo hijo `pago20:ImpuestosP` (opcional), si existe.
    ///
    /// Nodo condicional para registrar el resumen de los impuestos aplicables conforme al monto del pago recibido, expresados a la moneda de pago.
    pub fn impuestos_p(&self) -> Option<&ImpuestosP> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `pago20:ImpuestosP`, creándolo si no existe.
    pub fn impuestos_p_mut(&mut self) -> &mut ImpuestosP {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `pago20:ImpuestosP`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para registrar el resumen de los impuestos aplicables conforme al monto del pago recibido, expresados a la moneda de pago.
    pub fn add_impuestos_p(&mut self, attributes: impl IntoAttributes) -> &mut ImpuestosP {
        ElementChildren::single_child_with(self, attributes)
    }
}

static PAGO_ATTRIBUTES: [AttributeSpec; 15] = [
    AttributeSpec {
        name: "FechaPago",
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
        documentation: "Atributo requerido para expresar la fecha y hora en la que el beneficiario recibe el pago. Se expresa en la forma aaaa-mm-ddThh:mm:ss, de acuerdo con la especificación ISO 8601.En caso de no contar con la hora se debe registrar 12:00:00.",
    },
    AttributeSpec {
        name: "FormaDePagoP",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_FormaPago"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave de la forma en que se realiza el pago.",
    },
    AttributeSpec {
        name: "MonedaP",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Moneda"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para identificar la clave de la moneda utilizada para realizar el pago conforme a la especificación ISO 4217. Cuando se usa moneda nacional se registra MXN. El atributo Pagos:Pago:Monto debe ser expresado en la moneda registrada en este atributo.",
    },
    AttributeSpec {
        name: "TipoCambioP",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(6),
            min_inclusive: Some("0.000001"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el tipo de cambio de la moneda a la fecha en que se realizó el pago. El valor debe reflejar el número de pesos mexicanos que equivalen a una unidad de la divisa señalada en el atributo MonedaP. Es requerido cuando el atributo MonedaP es diferente a MXN.",
    },
    AttributeSpec {
        name: "Monto",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Importe"),
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,6})?"],
            fraction_digits: Some(6),
            min_inclusive: Some("0.000000"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el importe del pago.",
    },
    AttributeSpec {
        name: "NumOperacion",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,100}"],
            min_length: Some(1),
            max_length: Some(100),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el número de cheque, número de autorización, número de referencia, clave de rastreo en caso de ser SPEI, línea de captura o algún número de referencia análogo que identifique la operación que ampara el pago efectuado.",
    },
    AttributeSpec {
        name: "RfcEmisorCtaOrd",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &[
                "XEXX010101000|[A-Z&Ñ]{3}[0-9]{2}(0[1-9]|1[012])(0[1-9]|[12][0-9]|3[01])[A-Z0-9]{2}[0-9A]",
            ],
            min_length: Some(12),
            max_length: Some(13),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar la clave RFC de la entidad emisora de la cuenta origen, es decir, la operadora, el banco, la institución financiera, emisor de monedero electrónico, etc., en caso de ser extranjero colocar XEXX010101000, considerar las reglas de obligatoriedad publicadas en la página del SAT para éste atributo de acuerdo con el catálogo catCFDI:c_FormaPago.",
    },
    AttributeSpec {
        name: "NomBancoOrdExt",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,300}"],
            min_length: Some(1),
            max_length: Some(300),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el nombre del banco ordenante, es requerido en caso de ser extranjero. Considerar las reglas de obligatoriedad publicadas en la página del SAT para éste atributo de acuerdo con el catálogo catCFDI:c_FormaPago.",
    },
    AttributeSpec {
        name: "CtaOrdenante",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[A-Z0-9_]{10,50}"],
            min_length: Some(10),
            max_length: Some(50),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para incorporar el número de la cuenta con la que se realizó el pago. Considerar las reglas de obligatoriedad publicadas en la página del SAT para éste atributo de acuerdo con el catálogo catCFDI:c_FormaPago.",
    },
    AttributeSpec {
        name: "RfcEmisorCtaBen",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_RFC_PM"),
            base: "xs:string",
            patterns: &[
                "[A-Z&Ñ]{3}[0-9]{2}(0[1-9]|1[012])(0[1-9]|[12][0-9]|3[01])[A-Z0-9]{2}[0-9A]",
            ],
            min_length: Some(12),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar la clave RFC de la entidad operadora de la cuenta destino, es decir, la operadora, el banco, la institución financiera, emisor de monedero electrónico, etc. Considerar las reglas de obligatoriedad publicadas en la página del SAT para éste atributo de acuerdo con el catálogo catCFDI:c_FormaPago.",
    },
    AttributeSpec {
        name: "CtaBeneficiario",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[A-Z0-9_]{10,50}"],
            min_length: Some(10),
            max_length: Some(50),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para incorporar el número de cuenta en donde se recibió el pago. Considerar las reglas de obligatoriedad publicadas en la página del SAT para éste atributo de acuerdo con el catálogo catCFDI:c_FormaPago.",
    },
    AttributeSpec {
        name: "TipoCadPago",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catPagos:c_TipoCadenaPago"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para identificar la clave del tipo de cadena de pago que genera la entidad receptora del pago. Considerar las reglas de obligatoriedad publicadas en la página del SAT para éste atributo de acuerdo con el catálogo catCFDI:c_FormaPago.",
    },
    AttributeSpec {
        name: "CertPago",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:base64Binary",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional que sirve para incorporar el certificado que ampara al pago, como una cadena de texto en formato base 64. Es requerido en caso de que el atributo TipoCadPago contenga información.",
    },
    AttributeSpec {
        name: "CadPago",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(8192),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar la cadena original del comprobante de pago generado por la entidad emisora de la cuenta beneficiaria. Es requerido en caso de que el atributo TipoCadPago contenga información.",
    },
    AttributeSpec {
        name: "SelloPago",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:base64Binary",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para integrar el sello digital que se asocie al pago. La entidad que emite el comprobante de pago, ingresa una cadena original y el sello digital en una sección de dicho comprobante, este sello digital es el que se debe registrar en este atributo. Debe ser expresado como una cadena de texto en formato base 64. Es requerido en caso de que el atributo TipoCadPago contenga información.",
    },
];

static PAGO_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "pago20:DoctoRelacionado",
        min_occurs: 1,
        max_occurs: None,
        choice: None,
        element: &DOCTO_RELACIONADO_SPEC,
    },
    ChildSpec {
        name: "pago20:ImpuestosP",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &IMPUESTOS_P_SPEC,
    },
];

static PAGO_SPEC: ElementSpec = ElementSpec {
    name: "pago20:Pago",
    namespace: NAMESPACE,
    rust_type: "Pago",
    documentation: "Elemento requerido para incorporar la información de la recepción de pagos.",
    attributes: &PAGO_ATTRIBUTES,
    children: &PAGO_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Pago>,
};

define_element! {
    /// Nodo `pago20:DoctoRelacionado` (Recepción de pagos 2.0).
    ///
    /// Nodo requerido para expresar la lista de documentos relacionados con los pagos. Por cada documento que se relacione se debe generar un nodo DoctoRelacionado.
    ///
    /// Se usa dentro de: [`Pago`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `IdDocumento` | requerido | `xs:string`; longitud de 16 a 36; patrón `([a-f0-9A-F]{8}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{12})\|([0-9]{3}-[0-9]{2}-[0-9]{9})` | Atributo requerido para expresar el identificador del documento relacionado con el pago. Este dato puede ser un Folio Fiscal de la Factura Electrónica o bien el número de operación de un documento digital. |
    /// | `Serie` | opcional | `xs:string`; longitud de 1 a 25; patrón `[^\|]{1,25}` | Atributo opcional para precisar la serie del comprobante para control interno del contribuyente, acepta una cadena de caracteres. |
    /// | `Folio` | opcional | `xs:string`; longitud de 1 a 40; patrón `[^\|]{1,40}` | Atributo opcional para precisar el folio del comprobante para control interno del contribuyente, acepta una cadena de caracteres. |
    /// | `MonedaDR` | requerido | `catCFDI:c_Moneda` (catálogo) | Atributo requerido para identificar la clave de la moneda utilizada en los importes del documento relacionado, cuando se usa moneda nacional o el documento relacionado no especifica la moneda se registra MXN. Los importes registrados en los atributos “ImpSaldoAnt”, “ImpPagado” e “ImpSaldoInsoluto” de éste nodo, deben corresponder a esta moneda. Conforme con la especificación ISO 4217. |
    /// | `EquivalenciaDR` | opcional | `xs:decimal`; hasta 10 decimales; mínimo `0.0000000001` | Atributo condicional para expresar el tipo de cambio conforme con la moneda registrada en el documento relacionado. Es requerido cuando la moneda del documento relacionado es distinta de la moneda de pago. Se debe registrar el número de unidades de la moneda señalada en el documento relacionado que equivalen a una unidad de la moneda del pago. Por ejemplo: El documento relacionado se registra en USD. El pago se realiza por 100 EUR. Este atributo se registra como 1.0465711361 USD/EUR. El importe pagado equivale a 100 EUR \* 1.0465711361 USD/EUR = 104.66 USD. |
    /// | `NumParcialidad` | requerido | `xs:integer`; patrón `[1-9][0-9]{0,2}` | Atributo requerido para expresar el número de parcialidad que corresponde al pago. |
    /// | `ImpSaldoAnt` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para expresar el monto del saldo insoluto de la parcialidad anterior. En el caso de que sea la primer parcialidad este atributo debe contener el importe total del documento relacionado. |
    /// | `ImpPagado` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para expresar el importe pagado para el documento relacionado. |
    /// | `ImpSaldoInsoluto` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para expresar la diferencia entre el importe del saldo anterior y el monto del pago. |
    /// | `ObjetoImpDR` | requerido | `catCFDI:c_ObjetoImp` (catálogo) | Atributo requerido para expresar si el pago del documento relacionado es objeto o no de impuesto. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `pago20:ImpuestosDR` | opcional | [`ImpuestosDR`] |
    pub struct DoctoRelacionado = "pago20:DoctoRelacionado";
    order = [
        "pago20:ImpuestosDR",
    ];
    spec = DOCTO_RELACIONADO_SPEC, attributes = &DOCTO_RELACIONADO_ATTRIBUTES, children = &DOCTO_RELACIONADO_CHILDREN;
}

impl DoctoRelacionado {
    /// Nodo hijo `pago20:ImpuestosDR` (opcional), si existe.
    ///
    /// Nodo condicional para registrar los impuestos aplicables conforme al monto del pago recibido, expresados a la moneda del documento relacionado.
    pub fn impuestos_dr(&self) -> Option<&ImpuestosDR> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `pago20:ImpuestosDR`, creándolo si no existe.
    pub fn impuestos_dr_mut(&mut self) -> &mut ImpuestosDR {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `pago20:ImpuestosDR`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para registrar los impuestos aplicables conforme al monto del pago recibido, expresados a la moneda del documento relacionado.
    pub fn add_impuestos_dr(&mut self, attributes: impl IntoAttributes) -> &mut ImpuestosDR {
        ElementChildren::single_child_with(self, attributes)
    }
}

static DOCTO_RELACIONADO_ATTRIBUTES: [AttributeSpec; 10] = [
    AttributeSpec {
        name: "IdDocumento",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &[
                "([a-f0-9A-F]{8}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{12})|([0-9]{3}-[0-9]{2}-[0-9]{9})",
            ],
            min_length: Some(16),
            max_length: Some(36),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el identificador del documento relacionado con el pago. Este dato puede ser un Folio Fiscal de la Factura Electrónica o bien el número de operación de un documento digital.",
    },
    AttributeSpec {
        name: "Serie",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,25}"],
            min_length: Some(1),
            max_length: Some(25),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para precisar la serie del comprobante para control interno del contribuyente, acepta una cadena de caracteres.",
    },
    AttributeSpec {
        name: "Folio",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,40}"],
            min_length: Some(1),
            max_length: Some(40),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para precisar el folio del comprobante para control interno del contribuyente, acepta una cadena de caracteres.",
    },
    AttributeSpec {
        name: "MonedaDR",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Moneda"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para identificar la clave de la moneda utilizada en los importes del documento relacionado, cuando se usa moneda nacional o el documento relacionado no especifica la moneda se registra MXN. Los importes registrados en los atributos “ImpSaldoAnt”, “ImpPagado” e “ImpSaldoInsoluto” de éste nodo, deben corresponder a esta moneda. Conforme con la especificación ISO 4217.",
    },
    AttributeSpec {
        name: "EquivalenciaDR",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(10),
            min_inclusive: Some("0.0000000001"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el tipo de cambio conforme con la moneda registrada en el documento relacionado. Es requerido cuando la moneda del documento relacionado es distinta de la moneda de pago. Se debe registrar el número de unidades de la moneda señalada en el documento relacionado que equivalen a una unidad de la moneda del pago. Por ejemplo: El documento relacionado se registra en USD. El pago se realiza por 100 EUR. Este atributo se registra como 1.0465711361 USD/EUR. El importe pagado equivale a 100 EUR * 1.0465711361 USD/EUR = 104.66 USD.",
    },
    AttributeSpec {
        name: "NumParcialidad",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:integer",
            patterns: &["[1-9][0-9]{0,2}"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el número de parcialidad que corresponde al pago.",
    },
    AttributeSpec {
        name: "ImpSaldoAnt",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Importe"),
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,6})?"],
            fraction_digits: Some(6),
            min_inclusive: Some("0.000000"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el monto del saldo insoluto de la parcialidad anterior. En el caso de que sea la primer parcialidad este atributo debe contener el importe total del documento relacionado.",
    },
    AttributeSpec {
        name: "ImpPagado",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Importe"),
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,6})?"],
            fraction_digits: Some(6),
            min_inclusive: Some("0.000000"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el importe pagado para el documento relacionado.",
    },
    AttributeSpec {
        name: "ImpSaldoInsoluto",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Importe"),
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,6})?"],
            fraction_digits: Some(6),
            min_inclusive: Some("0.000000"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la diferencia entre el importe del saldo anterior y el monto del pago.",
    },
    AttributeSpec {
        name: "ObjetoImpDR",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_ObjetoImp"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar si el pago del documento relacionado es objeto o no de impuesto.",
    },
];

static DOCTO_RELACIONADO_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "pago20:ImpuestosDR",
    min_occurs: 0,
    max_occurs: Some(1),
    choice: None,
    element: &IMPUESTOS_DR_SPEC,
}];

static DOCTO_RELACIONADO_SPEC: ElementSpec = ElementSpec {
    name: "pago20:DoctoRelacionado",
    namespace: NAMESPACE,
    rust_type: "DoctoRelacionado",
    documentation: "Nodo requerido para expresar la lista de documentos relacionados con los pagos. Por cada documento que se relacione se debe generar un nodo DoctoRelacionado.",
    attributes: &DOCTO_RELACIONADO_ATTRIBUTES,
    children: &DOCTO_RELACIONADO_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DoctoRelacionado>,
};

define_element! {
    /// Nodo `pago20:ImpuestosP` (Recepción de pagos 2.0).
    ///
    /// Nodo condicional para registrar el resumen de los impuestos aplicables conforme al monto del pago recibido, expresados a la moneda de pago.
    ///
    /// Se usa dentro de: [`Pago`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `pago20:RetencionesP` | opcional | [`RetencionesP`] |
    /// | `pago20:TrasladosP` | opcional | [`TrasladosP`] |
    pub struct ImpuestosP = "pago20:ImpuestosP";
    order = [
        "pago20:RetencionesP",
        "pago20:TrasladosP",
    ];
    spec = IMPUESTOS_P_SPEC, attributes = &[], children = &IMPUESTOS_P_CHILDREN;
}

impl ImpuestosP {
    /// Nodo hijo `pago20:RetencionesP` (opcional), si existe.
    ///
    /// Nodo condicional para señalar los impuestos retenidos aplicables conforme al monto del pago recibido.
    pub fn retenciones_p(&self) -> Option<&RetencionesP> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `pago20:RetencionesP`, creándolo si no existe.
    pub fn retenciones_p_mut(&mut self) -> &mut RetencionesP {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `pago20:RetencionesP`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para señalar los impuestos retenidos aplicables conforme al monto del pago recibido.
    pub fn add_retenciones_p(&mut self, attributes: impl IntoAttributes) -> &mut RetencionesP {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `pago20:TrasladosP` (opcional), si existe.
    ///
    /// Nodo condicional para capturar los impuestos trasladados aplicables conforme al monto del pago recibido.
    pub fn traslados_p(&self) -> Option<&TrasladosP> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `pago20:TrasladosP`, creándolo si no existe.
    pub fn traslados_p_mut(&mut self) -> &mut TrasladosP {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `pago20:TrasladosP`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para capturar los impuestos trasladados aplicables conforme al monto del pago recibido.
    pub fn add_traslados_p(&mut self, attributes: impl IntoAttributes) -> &mut TrasladosP {
        ElementChildren::single_child_with(self, attributes)
    }
}

static IMPUESTOS_P_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "pago20:RetencionesP",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &RETENCIONES_P_SPEC,
    },
    ChildSpec {
        name: "pago20:TrasladosP",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &TRASLADOS_P_SPEC,
    },
];

static IMPUESTOS_P_SPEC: ElementSpec = ElementSpec {
    name: "pago20:ImpuestosP",
    namespace: NAMESPACE,
    rust_type: "ImpuestosP",
    documentation: "Nodo condicional para registrar el resumen de los impuestos aplicables conforme al monto del pago recibido, expresados a la moneda de pago.",
    attributes: &[],
    children: &IMPUESTOS_P_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ImpuestosP>,
};

define_element! {
    /// Nodo `pago20:ImpuestosDR` (Recepción de pagos 2.0).
    ///
    /// Nodo condicional para registrar los impuestos aplicables conforme al monto del pago recibido, expresados a la moneda del documento relacionado.
    ///
    /// Se usa dentro de: [`DoctoRelacionado`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `pago20:RetencionesDR` | opcional | [`RetencionesDR`] |
    /// | `pago20:TrasladosDR` | opcional | [`TrasladosDR`] |
    pub struct ImpuestosDR = "pago20:ImpuestosDR";
    order = [
        "pago20:RetencionesDR",
        "pago20:TrasladosDR",
    ];
    spec = IMPUESTOS_DR_SPEC, attributes = &[], children = &IMPUESTOS_DR_CHILDREN;
}

impl ImpuestosDR {
    /// Nodo hijo `pago20:RetencionesDR` (opcional), si existe.
    ///
    /// Nodo opcional para capturar los impuestos retenidos aplicables conforme al monto del pago recibido.
    pub fn retenciones_dr(&self) -> Option<&RetencionesDR> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `pago20:RetencionesDR`, creándolo si no existe.
    pub fn retenciones_dr_mut(&mut self) -> &mut RetencionesDR {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `pago20:RetencionesDR`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para capturar los impuestos retenidos aplicables conforme al monto del pago recibido.
    pub fn add_retenciones_dr(&mut self, attributes: impl IntoAttributes) -> &mut RetencionesDR {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `pago20:TrasladosDR` (opcional), si existe.
    ///
    /// Nodo opcional para capturar los impuestos trasladados aplicables conforme al monto del pago recibido.
    pub fn traslados_dr(&self) -> Option<&TrasladosDR> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `pago20:TrasladosDR`, creándolo si no existe.
    pub fn traslados_dr_mut(&mut self) -> &mut TrasladosDR {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `pago20:TrasladosDR`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para capturar los impuestos trasladados aplicables conforme al monto del pago recibido.
    pub fn add_traslados_dr(&mut self, attributes: impl IntoAttributes) -> &mut TrasladosDR {
        ElementChildren::single_child_with(self, attributes)
    }
}

static IMPUESTOS_DR_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "pago20:RetencionesDR",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &RETENCIONES_DR_SPEC,
    },
    ChildSpec {
        name: "pago20:TrasladosDR",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &TRASLADOS_DR_SPEC,
    },
];

static IMPUESTOS_DR_SPEC: ElementSpec = ElementSpec {
    name: "pago20:ImpuestosDR",
    namespace: NAMESPACE,
    rust_type: "ImpuestosDR",
    documentation: "Nodo condicional para registrar los impuestos aplicables conforme al monto del pago recibido, expresados a la moneda del documento relacionado.",
    attributes: &[],
    children: &IMPUESTOS_DR_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ImpuestosDR>,
};

define_element! {
    /// Nodo `pago20:RetencionesP` (Recepción de pagos 2.0).
    ///
    /// Nodo condicional para señalar los impuestos retenidos aplicables conforme al monto del pago recibido. Es requerido cuando en los documentos relacionados se registre algún impuesto retenido.
    ///
    /// Se usa dentro de: [`ImpuestosP`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `pago20:RetencionP` | 1 o más | [`RetencionP`] |
    pub struct RetencionesP = "pago20:RetencionesP";
    order = [
        "pago20:RetencionP",
    ];
    spec = RETENCIONES_P_SPEC, attributes = &[], children = &RETENCIONES_P_CHILDREN;
}

impl RetencionesP {
    /// Agrega un nuevo nodo hijo `pago20:RetencionP` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para señalar la información detallada de una retención de impuesto específico conforme al monto del pago recibido.
    pub fn add_retencion_p(&mut self, attributes: impl IntoAttributes) -> &mut RetencionP {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `pago20:RetencionP`, uno por cada conjunto de atributos.
    pub fn multi_retencion_p<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_retencion_p(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `pago20:RetencionP`.
    pub fn iter_retencion_p(&self) -> impl Iterator<Item = &RetencionP> {
        self.node().elements::<RetencionP>()
    }
}

static RETENCIONES_P_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "pago20:RetencionP",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &RETENCION_P_SPEC,
}];

static RETENCIONES_P_SPEC: ElementSpec = ElementSpec {
    name: "pago20:RetencionesP",
    namespace: NAMESPACE,
    rust_type: "RetencionesP",
    documentation: "Nodo condicional para señalar los impuestos retenidos aplicables conforme al monto del pago recibido. Es requerido cuando en los documentos relacionados se registre algún impuesto retenido.",
    attributes: &[],
    children: &RETENCIONES_P_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<RetencionesP>,
};

define_element! {
    /// Nodo `pago20:TrasladosP` (Recepción de pagos 2.0).
    ///
    /// Nodo condicional para capturar los impuestos trasladados aplicables conforme al monto del pago recibido. Es requerido cuando en los documentos relacionados se registre un impuesto trasladado.
    ///
    /// Se usa dentro de: [`ImpuestosP`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `pago20:TrasladoP` | 1 o más | [`TrasladoP`] |
    pub struct TrasladosP = "pago20:TrasladosP";
    order = [
        "pago20:TrasladoP",
    ];
    spec = TRASLADOS_P_SPEC, attributes = &[], children = &TRASLADOS_P_CHILDREN;
}

impl TrasladosP {
    /// Agrega un nuevo nodo hijo `pago20:TrasladoP` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para señalar la información detallada de un traslado de impuesto específico conforme al monto del pago recibido.
    pub fn add_traslado_p(&mut self, attributes: impl IntoAttributes) -> &mut TrasladoP {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `pago20:TrasladoP`, uno por cada conjunto de atributos.
    pub fn multi_traslado_p<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_traslado_p(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `pago20:TrasladoP`.
    pub fn iter_traslado_p(&self) -> impl Iterator<Item = &TrasladoP> {
        self.node().elements::<TrasladoP>()
    }
}

static TRASLADOS_P_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "pago20:TrasladoP",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &TRASLADO_P_SPEC,
}];

static TRASLADOS_P_SPEC: ElementSpec = ElementSpec {
    name: "pago20:TrasladosP",
    namespace: NAMESPACE,
    rust_type: "TrasladosP",
    documentation: "Nodo condicional para capturar los impuestos trasladados aplicables conforme al monto del pago recibido. Es requerido cuando en los documentos relacionados se registre un impuesto trasladado.",
    attributes: &[],
    children: &TRASLADOS_P_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<TrasladosP>,
};

define_element! {
    /// Nodo `pago20:RetencionesDR` (Recepción de pagos 2.0).
    ///
    /// Nodo opcional para capturar los impuestos retenidos aplicables conforme al monto del pago recibido.
    ///
    /// Se usa dentro de: [`ImpuestosDR`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `pago20:RetencionDR` | 1 o más | [`RetencionDR`] |
    pub struct RetencionesDR = "pago20:RetencionesDR";
    order = [
        "pago20:RetencionDR",
    ];
    spec = RETENCIONES_DR_SPEC, attributes = &[], children = &RETENCIONES_DR_CHILDREN;
}

impl RetencionesDR {
    /// Agrega un nuevo nodo hijo `pago20:RetencionDR` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para registrar la información detallada de una retención de impuesto específico conforme al monto del pago recibido.
    pub fn add_retencion_dr(&mut self, attributes: impl IntoAttributes) -> &mut RetencionDR {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `pago20:RetencionDR`, uno por cada conjunto de atributos.
    pub fn multi_retencion_dr<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_retencion_dr(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `pago20:RetencionDR`.
    pub fn iter_retencion_dr(&self) -> impl Iterator<Item = &RetencionDR> {
        self.node().elements::<RetencionDR>()
    }
}

static RETENCIONES_DR_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "pago20:RetencionDR",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &RETENCION_DR_SPEC,
}];

static RETENCIONES_DR_SPEC: ElementSpec = ElementSpec {
    name: "pago20:RetencionesDR",
    namespace: NAMESPACE,
    rust_type: "RetencionesDR",
    documentation: "Nodo opcional para capturar los impuestos retenidos aplicables conforme al monto del pago recibido.",
    attributes: &[],
    children: &RETENCIONES_DR_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<RetencionesDR>,
};

define_element! {
    /// Nodo `pago20:TrasladosDR` (Recepción de pagos 2.0).
    ///
    /// Nodo opcional para capturar los impuestos trasladados aplicables conforme al monto del pago recibido.
    ///
    /// Se usa dentro de: [`ImpuestosDR`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `pago20:TrasladoDR` | 1 o más | [`TrasladoDR`] |
    pub struct TrasladosDR = "pago20:TrasladosDR";
    order = [
        "pago20:TrasladoDR",
    ];
    spec = TRASLADOS_DR_SPEC, attributes = &[], children = &TRASLADOS_DR_CHILDREN;
}

impl TrasladosDR {
    /// Agrega un nuevo nodo hijo `pago20:TrasladoDR` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para asentar la información detallada de un traslado de impuesto específico conforme al monto del pago recibido.
    pub fn add_traslado_dr(&mut self, attributes: impl IntoAttributes) -> &mut TrasladoDR {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `pago20:TrasladoDR`, uno por cada conjunto de atributos.
    pub fn multi_traslado_dr<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_traslado_dr(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `pago20:TrasladoDR`.
    pub fn iter_traslado_dr(&self) -> impl Iterator<Item = &TrasladoDR> {
        self.node().elements::<TrasladoDR>()
    }
}

static TRASLADOS_DR_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "pago20:TrasladoDR",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &TRASLADO_DR_SPEC,
}];

static TRASLADOS_DR_SPEC: ElementSpec = ElementSpec {
    name: "pago20:TrasladosDR",
    namespace: NAMESPACE,
    rust_type: "TrasladosDR",
    documentation: "Nodo opcional para capturar los impuestos trasladados aplicables conforme al monto del pago recibido.",
    attributes: &[],
    children: &TRASLADOS_DR_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<TrasladosDR>,
};

define_element! {
    /// Nodo `pago20:RetencionP` (Recepción de pagos 2.0).
    ///
    /// Nodo requerido para señalar la información detallada de una retención de impuesto específico conforme al monto del pago recibido.
    ///
    /// Se usa dentro de: [`RetencionesP`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `ImpuestoP` | requerido | `catCFDI:c_Impuesto` (catálogo) | Atributo requerido para señalar la clave del tipo de impuesto retenido conforme al monto del pago. |
    /// | `ImporteP` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para señalar el importe del impuesto retenido conforme al monto del pago. No se permiten valores negativos. |
    pub struct RetencionP = "pago20:RetencionP";
    spec = RETENCION_P_SPEC, attributes = &RETENCION_P_ATTRIBUTES, children = &[];
}

static RETENCION_P_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "ImpuestoP",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Impuesto"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar la clave del tipo de impuesto retenido conforme al monto del pago.",
    },
    AttributeSpec {
        name: "ImporteP",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Importe"),
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,6})?"],
            fraction_digits: Some(6),
            min_inclusive: Some("0.000000"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar el importe del impuesto retenido conforme al monto del pago. No se permiten valores negativos.",
    },
];

static RETENCION_P_SPEC: ElementSpec = ElementSpec {
    name: "pago20:RetencionP",
    namespace: NAMESPACE,
    rust_type: "RetencionP",
    documentation: "Nodo requerido para señalar la información detallada de una retención de impuesto específico conforme al monto del pago recibido.",
    attributes: &RETENCION_P_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<RetencionP>,
};

define_element! {
    /// Nodo `pago20:TrasladoP` (Recepción de pagos 2.0).
    ///
    /// Nodo requerido para señalar la información detallada de un traslado de impuesto específico conforme al monto del pago recibido.
    ///
    /// Se usa dentro de: [`TrasladosP`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `BaseP` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para señalar la suma de los atributos BaseDR de los documentos relacionados del impuesto trasladado. No se permiten valores negativos. |
    /// | `ImpuestoP` | requerido | `catCFDI:c_Impuesto` (catálogo) | Atributo requerido para señalar la clave del tipo de impuesto trasladado conforme al monto del pago. |
    /// | `TipoFactorP` | requerido | `catCFDI:c_TipoFactor` (catálogo) | Atributo requerido para señalar la clave del tipo de factor que se aplica a la base del impuesto. |
    /// | `TasaOCuotaP` | opcional | `xs:decimal`; hasta 6 decimales; mínimo `0.000000` | Atributo condicional para señalar el valor de la tasa o cuota del impuesto que se traslada en los documentos relacionados. |
    /// | `ImporteP` | opcional | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo condicional para señalar la suma del impuesto trasladado, agrupado por ImpuestoP, TipoFactorP y TasaOCuotaP. No se permiten valores negativos. |
    pub struct TrasladoP = "pago20:TrasladoP";
    spec = TRASLADO_P_SPEC, attributes = &TRASLADO_P_ATTRIBUTES, children = &[];
}

static TRASLADO_P_ATTRIBUTES: [AttributeSpec; 5] = [
    AttributeSpec {
        name: "BaseP",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Importe"),
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,6})?"],
            fraction_digits: Some(6),
            min_inclusive: Some("0.000000"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar la suma de los atributos BaseDR de los documentos relacionados del impuesto trasladado. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "ImpuestoP",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Impuesto"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar la clave del tipo de impuesto trasladado conforme al monto del pago.",
    },
    AttributeSpec {
        name: "TipoFactorP",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_TipoFactor"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar la clave del tipo de factor que se aplica a la base del impuesto.",
    },
    AttributeSpec {
        name: "TasaOCuotaP",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(6),
            min_inclusive: Some("0.000000"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para señalar el valor de la tasa o cuota del impuesto que se traslada en los documentos relacionados.",
    },
    AttributeSpec {
        name: "ImporteP",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Importe"),
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,6})?"],
            fraction_digits: Some(6),
            min_inclusive: Some("0.000000"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para señalar la suma del impuesto trasladado, agrupado por ImpuestoP, TipoFactorP y TasaOCuotaP. No se permiten valores negativos.",
    },
];

static TRASLADO_P_SPEC: ElementSpec = ElementSpec {
    name: "pago20:TrasladoP",
    namespace: NAMESPACE,
    rust_type: "TrasladoP",
    documentation: "Nodo requerido para señalar la información detallada de un traslado de impuesto específico conforme al monto del pago recibido.",
    attributes: &TRASLADO_P_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<TrasladoP>,
};

define_element! {
    /// Nodo `pago20:RetencionDR` (Recepción de pagos 2.0).
    ///
    /// Nodo requerido para registrar la información detallada de una retención de impuesto específico conforme al monto del pago recibido.
    ///
    /// Se usa dentro de: [`RetencionesDR`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `BaseDR` | requerido | `xs:decimal`; hasta 6 decimales; mínimo `0.000001` | Atributo requerido para señalar la base para el cálculo de la retención conforme al monto del pago, aplicable al documento relacionado, la determinación de la base se realiza de acuerdo con las disposiciones fiscales vigentes. No se permiten valores negativos. |
    /// | `ImpuestoDR` | requerido | `catCFDI:c_Impuesto` (catálogo) | Atributo requerido para señalar la clave del tipo de impuesto retenido conforme al monto del pago, aplicable al documento relacionado. |
    /// | `TipoFactorDR` | requerido | `catCFDI:c_TipoFactor` (catálogo) | Atributo requerido para señalar la clave del tipo de factor que se aplica a la base del impuesto. |
    /// | `TasaOCuotaDR` | requerido | `xs:decimal`; hasta 6 decimales; mínimo `0.000000` | Atributo requerido para señalar el valor de la tasa o cuota del impuesto que se retiene. |
    /// | `ImporteDR` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para señalar el importe del impuesto retenido conforme al monto del pago, aplicable al documento relacionado. No se permiten valores negativos. |
    pub struct RetencionDR = "pago20:RetencionDR";
    spec = RETENCION_DR_SPEC, attributes = &RETENCION_DR_ATTRIBUTES, children = &[];
}

static RETENCION_DR_ATTRIBUTES: [AttributeSpec; 5] = [
    AttributeSpec {
        name: "BaseDR",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(6),
            min_inclusive: Some("0.000001"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar la base para el cálculo de la retención conforme al monto del pago, aplicable al documento relacionado, la determinación de la base se realiza de acuerdo con las disposiciones fiscales vigentes. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "ImpuestoDR",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Impuesto"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar la clave del tipo de impuesto retenido conforme al monto del pago, aplicable al documento relacionado.",
    },
    AttributeSpec {
        name: "TipoFactorDR",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_TipoFactor"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar la clave del tipo de factor que se aplica a la base del impuesto.",
    },
    AttributeSpec {
        name: "TasaOCuotaDR",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(6),
            min_inclusive: Some("0.000000"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar el valor de la tasa o cuota del impuesto que se retiene.",
    },
    AttributeSpec {
        name: "ImporteDR",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Importe"),
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,6})?"],
            fraction_digits: Some(6),
            min_inclusive: Some("0.000000"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar el importe del impuesto retenido conforme al monto del pago, aplicable al documento relacionado. No se permiten valores negativos.",
    },
];

static RETENCION_DR_SPEC: ElementSpec = ElementSpec {
    name: "pago20:RetencionDR",
    namespace: NAMESPACE,
    rust_type: "RetencionDR",
    documentation: "Nodo requerido para registrar la información detallada de una retención de impuesto específico conforme al monto del pago recibido.",
    attributes: &RETENCION_DR_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<RetencionDR>,
};

define_element! {
    /// Nodo `pago20:TrasladoDR` (Recepción de pagos 2.0).
    ///
    /// Nodo requerido para asentar la información detallada de un traslado de impuesto específico conforme al monto del pago recibido.
    ///
    /// Se usa dentro de: [`TrasladosDR`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `BaseDR` | requerido | `xs:decimal`; hasta 6 decimales; mínimo `0.000001` | Atributo requerido para señalar la base para el cálculo del impuesto trasladado conforme al monto del pago, aplicable al documento relacionado, la determinación de la base se realiza de acuerdo con las disposiciones fiscales vigentes. No se permiten valores negativos. |
    /// | `ImpuestoDR` | requerido | `catCFDI:c_Impuesto` (catálogo) | Atributo requerido para señalar la clave del tipo de impuesto trasladado conforme al monto del pago, aplicable al documento relacionado. |
    /// | `TipoFactorDR` | requerido | `catCFDI:c_TipoFactor` (catálogo) | Atributo requerido para señalar la clave del tipo de factor que se aplica a la base del impuesto. |
    /// | `TasaOCuotaDR` | opcional | `xs:decimal`; hasta 6 decimales; mínimo `0.000000` | Atributo condicional para señalar el valor de la tasa o cuota del impuesto que se traslada. Es requerido cuando el atributo TipoFactorDR contenga una clave que corresponda a Tasa o Cuota. |
    /// | `ImporteDR` | opcional | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo condicional para señalar el importe del impuesto trasladado conforme al monto del pago, aplicable al documento relacionado. No se permiten valores negativos. Es requerido cuando el tipo factor sea Tasa o Cuota. |
    pub struct TrasladoDR = "pago20:TrasladoDR";
    spec = TRASLADO_DR_SPEC, attributes = &TRASLADO_DR_ATTRIBUTES, children = &[];
}

static TRASLADO_DR_ATTRIBUTES: [AttributeSpec; 5] = [
    AttributeSpec {
        name: "BaseDR",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(6),
            min_inclusive: Some("0.000001"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar la base para el cálculo del impuesto trasladado conforme al monto del pago, aplicable al documento relacionado, la determinación de la base se realiza de acuerdo con las disposiciones fiscales vigentes. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "ImpuestoDR",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Impuesto"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar la clave del tipo de impuesto trasladado conforme al monto del pago, aplicable al documento relacionado.",
    },
    AttributeSpec {
        name: "TipoFactorDR",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_TipoFactor"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar la clave del tipo de factor que se aplica a la base del impuesto.",
    },
    AttributeSpec {
        name: "TasaOCuotaDR",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(6),
            min_inclusive: Some("0.000000"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para señalar el valor de la tasa o cuota del impuesto que se traslada. Es requerido cuando el atributo TipoFactorDR contenga una clave que corresponda a Tasa o Cuota.",
    },
    AttributeSpec {
        name: "ImporteDR",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Importe"),
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,6})?"],
            fraction_digits: Some(6),
            min_inclusive: Some("0.000000"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para señalar el importe del impuesto trasladado conforme al monto del pago, aplicable al documento relacionado. No se permiten valores negativos. Es requerido cuando el tipo factor sea Tasa o Cuota.",
    },
];

static TRASLADO_DR_SPEC: ElementSpec = ElementSpec {
    name: "pago20:TrasladoDR",
    namespace: NAMESPACE,
    rust_type: "TrasladoDR",
    documentation: "Nodo requerido para asentar la información detallada de un traslado de impuesto específico conforme al monto del pago recibido.",
    attributes: &TRASLADO_DR_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<TrasladoDR>,
};
