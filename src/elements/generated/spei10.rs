// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Comprobante de operación SPEI de terceros 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/spei/spei.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/spei` |
//! | Prefijo | `spei` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/spei/spei.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`ComplementoSPEI`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Comprobante de operación SPEI de terceros 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/spei";
/// Prefijo canónico del SAT para Comprobante de operación SPEI de terceros 1.0.
pub const PREFIX: &str = "spei";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/sitio_internet/cfd/spei/spei.xsd";

/// Metadatos del esquema de Comprobante de operación SPEI de terceros 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "spei10",
    title: "Comprobante de operación SPEI de terceros 1.0",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&COMPLEMENTO_SPEI_SPEC],
};

define_element! {
    /// Nodo `spei:Complemento_SPEI` (Comprobante de operación SPEI de terceros 1.0).
    ///
    /// Complemento para el uso de SPEI Tercero a Tercero
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:spei="http://www.sat.gob.mx/spei"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/spei http://www.sat.gob.mx/sitio_internet/cfd/spei/spei.xsd"`
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `spei:SPEI_Tercero` | 1 o más | [`SPEITercero`] |
    pub struct ComplementoSPEI = "spei:Complemento_SPEI";
    order = [
        "spei:SPEI_Tercero",
    ];
    fixed = [
        ("xmlns:spei", "http://www.sat.gob.mx/spei"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/spei http://www.sat.gob.mx/sitio_internet/cfd/spei/spei.xsd"),
    ];
    spec = COMPLEMENTO_SPEI_SPEC, attributes = &[], children = &COMPLEMENTO_SPEI_CHILDREN;
}

impl ComplementoSPEI {
    /// Agrega un nuevo nodo hijo `spei:SPEI_Tercero` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Estándar aplicable a operaciones de SPEI a terceros
    pub fn add_spei_tercero(&mut self, attributes: impl IntoAttributes) -> &mut SPEITercero {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `spei:SPEI_Tercero`, uno por cada conjunto de atributos.
    pub fn multi_spei_tercero<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_spei_tercero(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `spei:SPEI_Tercero`.
    pub fn iter_spei_tercero(&self) -> impl Iterator<Item = &SPEITercero> {
        self.node().elements::<SPEITercero>()
    }
}

static COMPLEMENTO_SPEI_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "spei:SPEI_Tercero",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &SPEI_TERCERO_SPEC,
}];

static COMPLEMENTO_SPEI_SPEC: ElementSpec = ElementSpec {
    name: "spei:Complemento_SPEI",
    namespace: NAMESPACE,
    rust_type: "ComplementoSPEI",
    documentation: "Complemento para el uso de SPEI Tercero a Tercero",
    attributes: &[],
    children: &COMPLEMENTO_SPEI_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ComplementoSPEI>,
};

define_element! {
    /// Nodo `spei:SPEI_Tercero` (Comprobante de operación SPEI de terceros 1.0).
    ///
    /// Estándar aplicable a operaciones de SPEI a terceros
    ///
    /// Se usa dentro de: [`ComplementoSPEI`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `FechaOperacion` | requerido | `xs:date`; mínimo `0001-01-01`; máximo `9999-12-31`; patrón `((000[1-9])\|(00[1-9][0-9])\|(0[1-9][0-9]{2})\|([1-9][0-9]{3}))-((0[1-9])\|(1[012]))-((0[1-9])\|([12][0-9])\|(3[01]))` | Fecha de operación con formato. Debe ser la misma que la fecha de operación del sistema. |
    /// | `Hora` | requerido | `xs:time`; patrón `(([01][0-9])\|(2[0-3]))(:[0-5][0-9]){2}(\.[0-9]+)?` | hora del acreditamiento |
    /// | `ClaveSPEI` | requerido | `xs:integer`; hasta 5 dígitos | Clave SPEI del Participante Emisor. |
    /// | `sello` | requerido | `xs:string` | Atributo requerido para contener el sello digital del comprobante de pago. El sello deberá ser expresado cómo una cadena de texto en formato Base 64. |
    /// | `numeroCertificado` | requerido | `xs:string`; longitud máxima 20 | Atributo requerido para la identificación del certificado de seguridad utilizado para el sello digital. |
    /// | `cadenaCDA` | requerido | `xs:string`; longitud máxima 841 | Atributo que contiene la información del CDA fidedigna que la institución ha enviado a Banco de México. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `spei:Ordenante` | requerido | [`Ordenante`] |
    /// | `spei:Beneficiario` | requerido | [`Beneficiario`] |
    pub struct SPEITercero = "spei:SPEI_Tercero";
    order = [
        "spei:Ordenante",
        "spei:Beneficiario",
    ];
    spec = SPEI_TERCERO_SPEC, attributes = &SPEI_TERCERO_ATTRIBUTES, children = &SPEI_TERCERO_CHILDREN;
}

impl SPEITercero {
    /// Nodo hijo `spei:Ordenante` (requerido), si existe.
    ///
    /// Elemento para describir los datos del ordenante del SPEI
    pub fn ordenante(&self) -> Option<&Ordenante> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `spei:Ordenante`, creándolo si no existe.
    pub fn ordenante_mut(&mut self) -> &mut Ordenante {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `spei:Ordenante`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Elemento para describir los datos del ordenante del SPEI
    pub fn add_ordenante(&mut self, attributes: impl IntoAttributes) -> &mut Ordenante {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `spei:Beneficiario` (requerido), si existe.
    ///
    /// Elemento para describir los datos del beneficiario del SPEI
    pub fn beneficiario(&self) -> Option<&Beneficiario> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `spei:Beneficiario`, creándolo si no existe.
    pub fn beneficiario_mut(&mut self) -> &mut Beneficiario {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `spei:Beneficiario`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Elemento para describir los datos del beneficiario del SPEI
    pub fn add_beneficiario(&mut self, attributes: impl IntoAttributes) -> &mut Beneficiario {
        ElementChildren::single_child_with(self, attributes)
    }
}

static SPEI_TERCERO_ATTRIBUTES: [AttributeSpec; 6] = [
    AttributeSpec {
        name: "FechaOperacion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:date",
            patterns: &[
                "((000[1-9])|(00[1-9][0-9])|(0[1-9][0-9]{2})|([1-9][0-9]{3}))-((0[1-9])|(1[012]))-((0[1-9])|([12][0-9])|(3[01]))",
            ],
            min_inclusive: Some("0001-01-01"),
            max_inclusive: Some("9999-12-31"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Fecha de operación con formato. Debe ser la misma que la fecha de operación del sistema.",
    },
    AttributeSpec {
        name: "Hora",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:time",
            patterns: &["(([01][0-9])|(2[0-3]))(:[0-5][0-9]){2}(\\.[0-9]+)?"],
            ..ValueSpec::DEFAULT
        },
        documentation: "hora del acreditamiento",
    },
    AttributeSpec {
        name: "ClaveSPEI",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:integer",
            total_digits: Some(5),
            ..ValueSpec::DEFAULT
        },
        documentation: "Clave SPEI del Participante Emisor.",
    },
    AttributeSpec {
        name: "sello",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para contener el sello digital del comprobante de pago. El sello deberá ser expresado cómo una cadena de texto en formato Base 64.",
    },
    AttributeSpec {
        name: "numeroCertificado",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            max_length: Some(20),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la identificación del certificado de seguridad utilizado para el sello digital.",
    },
    AttributeSpec {
        name: "cadenaCDA",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            max_length: Some(841),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo que contiene la información del CDA fidedigna que la institución ha enviado a Banco de México.",
    },
];

static SPEI_TERCERO_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "spei:Ordenante",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &ORDENANTE_SPEC,
    },
    ChildSpec {
        name: "spei:Beneficiario",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &BENEFICIARIO_SPEC,
    },
];

static SPEI_TERCERO_SPEC: ElementSpec = ElementSpec {
    name: "spei:SPEI_Tercero",
    namespace: NAMESPACE,
    rust_type: "SPEITercero",
    documentation: "Estándar aplicable a operaciones de SPEI a terceros",
    attributes: &SPEI_TERCERO_ATTRIBUTES,
    children: &SPEI_TERCERO_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<SPEITercero>,
};

define_element! {
    /// Nodo `spei:Ordenante` (Comprobante de operación SPEI de terceros 1.0).
    ///
    /// Elemento para describir los datos del ordenante del SPEI
    ///
    /// Se usa dentro de: [`SPEITercero`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `BancoEmisor` | requerido | `xs:string`; longitud de 1 a 40 | Atributo requerido para expresar el nombre del Banco o Institución Financiera emisora del SPEI |
    /// | `Nombre` | requerido | `xs:string`; longitud máxima 40 | Nombre de la persona física o moral que ordena el envío del pago. |
    /// | `TipoCuenta` | requerido | `xs:decimal`; hasta 2 dígitos | Categoría de la Cuenta a la que se efectuará el cargo por la transferencia electrónica de fondos. |
    /// | `Cuenta` | requerido | `xs:decimal`; hasta 20 dígitos | Cuenta que deberá estar ligada al Tipo de Cuenta del Ordenante, donde serán cargados los fondos. |
    /// | `RFC` | requerido | `spei:tRFC` (`xs:string`); longitud de 2 a 18 | Corresponde al registro federal de contribuyentes o clave única de registro de población del ordenante. Se pondrá ND en caso de no tenerlo disponible |
    pub struct Ordenante = "spei:Ordenante";
    spec = ORDENANTE_SPEC, attributes = &ORDENANTE_ATTRIBUTES, children = &[];
}

static ORDENANTE_ATTRIBUTES: [AttributeSpec; 5] = [
    AttributeSpec {
        name: "BancoEmisor",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(40),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el nombre del Banco o Institución Financiera emisora del SPEI",
    },
    AttributeSpec {
        name: "Nombre",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            max_length: Some(40),
            ..ValueSpec::DEFAULT
        },
        documentation: "Nombre de la persona física o moral que ordena el envío del pago.",
    },
    AttributeSpec {
        name: "TipoCuenta",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            total_digits: Some(2),
            ..ValueSpec::DEFAULT
        },
        documentation: "Categoría de la Cuenta a la que se efectuará el cargo por la transferencia electrónica de fondos.",
    },
    AttributeSpec {
        name: "Cuenta",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            total_digits: Some(20),
            ..ValueSpec::DEFAULT
        },
        documentation: "Cuenta que deberá estar ligada al Tipo de Cuenta del Ordenante, donde serán cargados los fondos.",
    },
    AttributeSpec {
        name: "RFC",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("spei:tRFC"),
            base: "xs:string",
            min_length: Some(2),
            max_length: Some(18),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Corresponde al registro federal de contribuyentes o clave única de registro de población del ordenante. Se pondrá ND en caso de no tenerlo disponible",
    },
];

static ORDENANTE_SPEC: ElementSpec = ElementSpec {
    name: "spei:Ordenante",
    namespace: NAMESPACE,
    rust_type: "Ordenante",
    documentation: "Elemento para describir los datos del ordenante del SPEI",
    attributes: &ORDENANTE_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Ordenante>,
};

define_element! {
    /// Nodo `spei:Beneficiario` (Comprobante de operación SPEI de terceros 1.0).
    ///
    /// Elemento para describir los datos del beneficiario del SPEI
    ///
    /// Se usa dentro de: [`SPEITercero`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `BancoReceptor` | requerido | `xs:string`; longitud de 1 a 40 | Atributo requerido para expresar el nombre del Banco o Institución Financiera Receptora del SPEI |
    /// | `Nombre` | requerido | `xs:string`; longitud máxima 40 | Nombre de la persona física o moral receptora del pago. |
    /// | `TipoCuenta` | requerido | `xs:decimal`; hasta 2 dígitos | Categoría de la cuenta a la que se efectuará el abono por la transferencia electrónica de fondos. Consultar Catálogo de Tipos de Cuenta. |
    /// | `Cuenta` | requerido | `xs:decimal`; hasta 20 dígitos | Esta cuenta deberá estar ligada al campo Tipo de Cuenta del Beneficiario, donde son abonados los fondos. |
    /// | `RFC` | requerido | `spei:tRFC` (`xs:string`); longitud de 2 a 18 | Atributo requerido para la expresión del registro federal de contribuyentes del beneficiario. Se pondrá ND en caso de no estar disponible |
    /// | `Concepto` | requerido | `xs:string`; longitud máxima 40 | Descripción del motivo por el que el ordenante hace el pago al beneficiario. |
    /// | `IVA` | opcional | `xs:decimal`; hasta 19 dígitos; hasta 2 decimales | Importes de IVA correspondientes al pago. El monto debe ser mayor a cero y menor o igual a 9,999,999,999,999,999.99 |
    /// | `MontoPago` | requerido | `xs:decimal`; hasta 19 dígitos; hasta 2 decimales; mínimo `1` | Atributo obligatorio para la expresión del monto de la operación. Se trata de un entero positivo |
    pub struct Beneficiario = "spei:Beneficiario";
    spec = BENEFICIARIO_SPEC, attributes = &BENEFICIARIO_ATTRIBUTES, children = &[];
}

static BENEFICIARIO_ATTRIBUTES: [AttributeSpec; 8] = [
    AttributeSpec {
        name: "BancoReceptor",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(40),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el nombre del Banco o Institución Financiera Receptora del SPEI",
    },
    AttributeSpec {
        name: "Nombre",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            max_length: Some(40),
            ..ValueSpec::DEFAULT
        },
        documentation: "Nombre de la persona física o moral receptora del pago.",
    },
    AttributeSpec {
        name: "TipoCuenta",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            total_digits: Some(2),
            ..ValueSpec::DEFAULT
        },
        documentation: "Categoría de la cuenta a la que se efectuará el abono por la transferencia electrónica de fondos. Consultar Catálogo de Tipos de Cuenta.",
    },
    AttributeSpec {
        name: "Cuenta",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            total_digits: Some(20),
            ..ValueSpec::DEFAULT
        },
        documentation: "Esta cuenta deberá estar ligada al campo Tipo de Cuenta del Beneficiario, donde son abonados los fondos.",
    },
    AttributeSpec {
        name: "RFC",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("spei:tRFC"),
            base: "xs:string",
            min_length: Some(2),
            max_length: Some(18),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la expresión del registro federal de contribuyentes del beneficiario. Se pondrá ND en caso de no estar disponible",
    },
    AttributeSpec {
        name: "Concepto",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            max_length: Some(40),
            ..ValueSpec::DEFAULT
        },
        documentation: "Descripción del motivo por el que el ordenante hace el pago al beneficiario.",
    },
    AttributeSpec {
        name: "IVA",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            total_digits: Some(19),
            fraction_digits: Some(2),
            ..ValueSpec::DEFAULT
        },
        documentation: "Importes de IVA correspondientes al pago. El monto debe ser mayor a cero y menor o igual a 9,999,999,999,999,999.99",
    },
    AttributeSpec {
        name: "MontoPago",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            total_digits: Some(19),
            fraction_digits: Some(2),
            min_inclusive: Some("1"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo obligatorio para la expresión del monto de la operación. Se trata de un entero positivo",
    },
];

static BENEFICIARIO_SPEC: ElementSpec = ElementSpec {
    name: "spei:Beneficiario",
    namespace: NAMESPACE,
    rust_type: "Beneficiario",
    documentation: "Elemento para describir los datos del beneficiario del SPEI",
    attributes: &BENEFICIARIO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Beneficiario>,
};
