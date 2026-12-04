// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Comercio Exterior 2.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/ComercioExterior20/ComercioExterior20.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/ComercioExterior20` |
//! | Prefijo | `cce20` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/ComercioExterior20/ComercioExterior20.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`ComercioExterior`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Comercio Exterior 2.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/ComercioExterior20";
/// Prefijo canónico del SAT para Comercio Exterior 2.0.
pub const PREFIX: &str = "cce20";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/sitio_internet/cfd/ComercioExterior20/ComercioExterior20.xsd";

/// Metadatos del esquema de Comercio Exterior 2.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "cce20",
    title: "Comercio Exterior 2.0",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&COMERCIO_EXTERIOR_SPEC],
};

define_element! {
    /// Nodo `cce20:ComercioExterior` (Comercio Exterior 2.0).
    ///
    /// Complemento para incorporar la información en caso de exportación definitiva de mercancías.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:cce20="http://www.sat.gob.mx/ComercioExterior20"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/ComercioExterior20 http://www.sat.gob.mx/sitio_internet/cfd/ComercioExterior20/ComercioExterior20.xsd"`
    /// - `Version="2.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `2.0` | `xs:string` | Atributo requerido que indica la versión del complemento. |
    /// | `MotivoTraslado` | opcional | `catComExt:c_MotivoTraslado` (catálogo) | Atributo condicional que indica la clave del motivo por el cual en la exportación definitiva de mercancías con clave de pedimento A1, éstas no son objeto de enajenación o siéndolo sean a título gratuito, desde el domicilio del emisor hacia el domicilio del receptor o del destinatario. La clave del motivo es conforme con el catálogo c\_MotivoTraslado publicado en el Portal del SAT en internet. |
    /// | `ClaveDePedimento` | requerido | `catComExt:c_ClavePedimento` (catálogo) | Atributo requerido que indica la clave de pedimento que se haya declarado conforme al catálogo c\_ClavePedimento publicado en el Portal del SAT en internet. |
    /// | `CertificadoOrigen` | requerido | `xs:int`; valores: `0`, `1` | Atributo requerido para indicar la excepción de certificados de Origen de los Tratados de Libre Comercio que ha celebrado México con diversos países. 0 = No Funge como certificado de origen 1 = Funge como certificado de origen. |
    /// | `NumCertificadoOrigen` | opcional | `xs:string`; longitud de 6 a 40; patrón `[^\|]{6,40}` | Atributo condicional para expresar el folio del certificado de origen o el folio fiscal del CFDI con el que se pagó la expedición del certificado de origen. |
    /// | `NumeroExportadorConfiable` | opcional | `xs:string`; longitud de 1 a 50; patrón `[^\|]{1,50}` | Atributo condicional que indica el número de exportador confiable, conforme al artículo 22 del Anexo 1 del Tratado de Libre Comercio con la Asociación Europea y a la Decisión de la Comunidad Europea. |
    /// | `Incoterm` | opcional | `catComExt:c_INCOTERM` (catálogo) | Atributo condicional que indica la clave del INCOTERM aplicable a la factura, conforme al catálogo c\_INCOTERM publicado en el Portal del SAT en internet. |
    /// | `Observaciones` | opcional | `xs:string`; longitud de 1 a 300; patrón `[^\|]{1,300}` | Atributo opcional para ingresar información adicional, como alguna leyenda que se considere incluir en el CFDI. |
    /// | `TipoCambioUSD` | requerido | `tdCFDI:t_TipoCambio` (`xs:decimal`); hasta 6 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido que indica el número de pesos mexicanos que equivalen a un dólar de Estados Unidos de América, de acuerdo con el artículo 20 del Código Fiscal de la Federación. |
    /// | `TotalUSD` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido que indica el importe total del comprobante en dólares de Estados Unidos de América. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cce20:Emisor` | opcional | [`Emisor`] |
    /// | `cce20:Propietario` | 0 o más | [`Propietario`] |
    /// | `cce20:Receptor` | opcional | [`Receptor`] |
    /// | `cce20:Destinatario` | 0 o más | [`Destinatario`] |
    /// | `cce20:Mercancias` | requerido | [`Mercancias`] |
    pub struct ComercioExterior = "cce20:ComercioExterior";
    order = [
        "cce20:Emisor",
        "cce20:Propietario",
        "cce20:Receptor",
        "cce20:Destinatario",
        "cce20:Mercancias",
    ];
    fixed = [
        ("xmlns:cce20", "http://www.sat.gob.mx/ComercioExterior20"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/ComercioExterior20 http://www.sat.gob.mx/sitio_internet/cfd/ComercioExterior20/ComercioExterior20.xsd"),
        ("Version", "2.0"),
    ];
    spec = COMERCIO_EXTERIOR_SPEC, attributes = &COMERCIO_EXTERIOR_ATTRIBUTES, children = &COMERCIO_EXTERIOR_CHILDREN;
}

impl ComercioExterior {
    /// Nodo hijo `cce20:Emisor` (opcional), si existe.
    ///
    /// Nodo opcional para capturar los datos complementarios del emisor del comprobante.
    pub fn emisor(&self) -> Option<&Emisor> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cce20:Emisor`, creándolo si no existe.
    pub fn emisor_mut(&mut self) -> &mut Emisor {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cce20:Emisor`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para capturar los datos complementarios del emisor del comprobante.
    pub fn add_emisor(&mut self, attributes: impl IntoAttributes) -> &mut Emisor {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Agrega un nuevo nodo hijo `cce20:Propietario` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para capturar los datos del o los propietarios de la mercancía que se traslada y ésta no sea objeto de enajenación o siéndolo sea a título gratuito, cuando el emisor del CFDI es un tercero.
    pub fn add_propietario(&mut self, attributes: impl IntoAttributes) -> &mut Propietario {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cce20:Propietario`, uno por cada conjunto de atributos.
    pub fn multi_propietario<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_propietario(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cce20:Propietario`.
    pub fn iter_propietario(&self) -> impl Iterator<Item = &Propietario> {
        self.node().elements::<Propietario>()
    }

    /// Nodo hijo `cce20:Receptor` (opcional), si existe.
    ///
    /// Nodo condicional para capturar los datos complementarios del receptor del CFDI.
    pub fn receptor(&self) -> Option<&Receptor> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cce20:Receptor`, creándolo si no existe.
    pub fn receptor_mut(&mut self) -> &mut Receptor {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cce20:Receptor`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para capturar los datos complementarios del receptor del CFDI.
    pub fn add_receptor(&mut self, attributes: impl IntoAttributes) -> &mut Receptor {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Agrega un nuevo nodo hijo `cce20:Destinatario` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para capturar los datos del destinatario de la mercancía cuando éste sea distinto del receptor del CFDI.
    pub fn add_destinatario(&mut self, attributes: impl IntoAttributes) -> &mut Destinatario {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cce20:Destinatario`, uno por cada conjunto de atributos.
    pub fn multi_destinatario<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_destinatario(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cce20:Destinatario`.
    pub fn iter_destinatario(&self) -> impl Iterator<Item = &Destinatario> {
        self.node().elements::<Destinatario>()
    }

    /// Nodo hijo `cce20:Mercancias` (requerido), si existe.
    ///
    /// Nodo requerido para capturar la información de la declaración de las mercancías exportadas.
    pub fn mercancias(&self) -> Option<&Mercancias> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cce20:Mercancias`, creándolo si no existe.
    pub fn mercancias_mut(&mut self) -> &mut Mercancias {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cce20:Mercancias`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para capturar la información de la declaración de las mercancías exportadas.
    pub fn add_mercancias(&mut self, attributes: impl IntoAttributes) -> &mut Mercancias {
        ElementChildren::single_child_with(self, attributes)
    }
}

static COMERCIO_EXTERIOR_ATTRIBUTES: [AttributeSpec; 10] = [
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
        documentation: "Atributo requerido que indica la versión del complemento.",
    },
    AttributeSpec {
        name: "MotivoTraslado",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catComExt:c_MotivoTraslado"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional que indica la clave del motivo por el cual en la exportación definitiva de mercancías con clave de pedimento A1, éstas no son objeto de enajenación o siéndolo sean a título gratuito, desde el domicilio del emisor hacia el domicilio del receptor o del destinatario. La clave del motivo es conforme con el catálogo c_MotivoTraslado publicado en el Portal del SAT en internet.",
    },
    AttributeSpec {
        name: "ClaveDePedimento",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catComExt:c_ClavePedimento"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que indica la clave de pedimento que se haya declarado conforme al catálogo c_ClavePedimento publicado en el Portal del SAT en internet.",
    },
    AttributeSpec {
        name: "CertificadoOrigen",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:int",
            enumeration: &["0", "1"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para indicar la excepción de certificados de Origen de los Tratados de Libre Comercio que ha celebrado México con diversos países. 0 = No Funge como certificado de origen 1 = Funge como certificado de origen.",
    },
    AttributeSpec {
        name: "NumCertificadoOrigen",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{6,40}"],
            min_length: Some(6),
            max_length: Some(40),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el folio del certificado de origen o el folio fiscal del CFDI con el que se pagó la expedición del certificado de origen.",
    },
    AttributeSpec {
        name: "NumeroExportadorConfiable",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,50}"],
            min_length: Some(1),
            max_length: Some(50),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional que indica el número de exportador confiable, conforme al artículo 22 del Anexo 1 del Tratado de Libre Comercio con la Asociación Europea y a la Decisión de la Comunidad Europea.",
    },
    AttributeSpec {
        name: "Incoterm",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catComExt:c_INCOTERM"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional que indica la clave del INCOTERM aplicable a la factura, conforme al catálogo c_INCOTERM publicado en el Portal del SAT en internet.",
    },
    AttributeSpec {
        name: "Observaciones",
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
        documentation: "Atributo opcional para ingresar información adicional, como alguna leyenda que se considere incluir en el CFDI.",
    },
    AttributeSpec {
        name: "TipoCambioUSD",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_TipoCambio"),
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,6})?"],
            fraction_digits: Some(6),
            min_inclusive: Some("0.00"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que indica el número de pesos mexicanos que equivalen a un dólar de Estados Unidos de América, de acuerdo con el artículo 20 del Código Fiscal de la Federación.",
    },
    AttributeSpec {
        name: "TotalUSD",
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
        documentation: "Atributo requerido que indica el importe total del comprobante en dólares de Estados Unidos de América.",
    },
];

static COMERCIO_EXTERIOR_CHILDREN: [ChildSpec; 5] = [
    ChildSpec {
        name: "cce20:Emisor",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &EMISOR_SPEC,
    },
    ChildSpec {
        name: "cce20:Propietario",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &PROPIETARIO_SPEC,
    },
    ChildSpec {
        name: "cce20:Receptor",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &RECEPTOR_SPEC,
    },
    ChildSpec {
        name: "cce20:Destinatario",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &DESTINATARIO_SPEC,
    },
    ChildSpec {
        name: "cce20:Mercancias",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &MERCANCIAS_SPEC,
    },
];

static COMERCIO_EXTERIOR_SPEC: ElementSpec = ElementSpec {
    name: "cce20:ComercioExterior",
    namespace: NAMESPACE,
    rust_type: "ComercioExterior",
    documentation: "Complemento para incorporar la información en caso de exportación definitiva de mercancías.",
    attributes: &COMERCIO_EXTERIOR_ATTRIBUTES,
    children: &COMERCIO_EXTERIOR_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ComercioExterior>,
};

define_element! {
    /// Nodo `cce20:Emisor` (Comercio Exterior 2.0).
    ///
    /// Nodo opcional para capturar los datos complementarios del emisor del comprobante.
    ///
    /// Se usa dentro de: [`ComercioExterior`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Curp` | opcional | `tdCFDI:t_CURP` (`xs:string`); longitud 18; patrón `[A-Z][AEIOUX][A-Z]{2}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[MHX]([ABCMTZ]S\|[BCJMOT]C\|[CNPST]L\|[GNQ]T\|[GQS]R\|C[MH]\|[MY]N\|[DH]G\|NE\|VZ\|DF\|SP)[BCDFGHJ-NP-TV-Z]{3}[0-9A-Z][0-9]` | Atributo condicional para expresar la CURP del emisor del CFDI cuando es una persona física. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cce20:Domicilio` | requerido | [`Domicilio`] |
    pub struct Emisor = "cce20:Emisor";
    order = [
        "cce20:Domicilio",
    ];
    spec = EMISOR_SPEC, attributes = &EMISOR_ATTRIBUTES, children = &EMISOR_CHILDREN;
}

impl Emisor {
    /// Nodo hijo `cce20:Domicilio` (requerido), si existe.
    ///
    /// Nodo requerido para expresar el domicilio del emisor del comprobante.
    pub fn domicilio(&self) -> Option<&Domicilio> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cce20:Domicilio`, creándolo si no existe.
    pub fn domicilio_mut(&mut self) -> &mut Domicilio {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cce20:Domicilio`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar el domicilio del emisor del comprobante.
    pub fn add_domicilio(&mut self, attributes: impl IntoAttributes) -> &mut Domicilio {
        ElementChildren::single_child_with(self, attributes)
    }
}

static EMISOR_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "Curp",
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
    documentation: "Atributo condicional para expresar la CURP del emisor del CFDI cuando es una persona física.",
}];

static EMISOR_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "cce20:Domicilio",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &DOMICILIO_SPEC,
}];

static EMISOR_SPEC: ElementSpec = ElementSpec {
    name: "cce20:Emisor",
    namespace: NAMESPACE,
    rust_type: "Emisor",
    documentation: "Nodo opcional para capturar los datos complementarios del emisor del comprobante.",
    attributes: &EMISOR_ATTRIBUTES,
    children: &EMISOR_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Emisor>,
};

define_element! {
    /// Nodo `cce20:Propietario` (Comercio Exterior 2.0).
    ///
    /// Nodo condicional para capturar los datos del o los propietarios de la mercancía que se traslada y ésta no sea objeto de enajenación o siéndolo sea a título gratuito, cuando el emisor del CFDI es un tercero.
    ///
    /// Se usa dentro de: [`ComercioExterior`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `NumRegIdTrib` | requerido | `xs:string`; longitud de 6 a 40 | Atributo requerido para incorporar el número de identificación o registro fiscal del país de residencia para efectos fiscales del propietario de la mercancía trasladada. |
    /// | `ResidenciaFiscal` | requerido | `catCFDI:c_Pais` (catálogo) | Atributo requerido para registrar la clave del país de residencia para efectos fiscales del propietario de la mercancía, conforme con el catálogo c\_Pais publicado en el Portal del SAT en internet que está basado en la especificación ISO 3166-1. |
    pub struct Propietario = "cce20:Propietario";
    spec = PROPIETARIO_SPEC, attributes = &PROPIETARIO_ATTRIBUTES, children = &[];
}

static PROPIETARIO_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "NumRegIdTrib",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(6),
            max_length: Some(40),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para incorporar el número de identificación o registro fiscal del país de residencia para efectos fiscales del propietario de la mercancía trasladada.",
    },
    AttributeSpec {
        name: "ResidenciaFiscal",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Pais"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la clave del país de residencia para efectos fiscales del propietario de la mercancía, conforme con el catálogo c_Pais publicado en el Portal del SAT en internet que está basado en la especificación ISO 3166-1.",
    },
];

static PROPIETARIO_SPEC: ElementSpec = ElementSpec {
    name: "cce20:Propietario",
    namespace: NAMESPACE,
    rust_type: "Propietario",
    documentation: "Nodo condicional para capturar los datos del o los propietarios de la mercancía que se traslada y ésta no sea objeto de enajenación o siéndolo sea a título gratuito, cuando el emisor del CFDI es un tercero.",
    attributes: &PROPIETARIO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Propietario>,
};

define_element! {
    /// Nodo `cce20:Receptor` (Comercio Exterior 2.0).
    ///
    /// Nodo condicional para capturar los datos complementarios del receptor del CFDI.
    ///
    /// Se usa dentro de: [`ComercioExterior`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `NumRegIdTrib` | opcional | `xs:string`; longitud de 6 a 40 | Atributo condicional para incorporar el número de identificación o registro fiscal del país de residencia para efectos fiscales del receptor del CFDI. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cce20:Domicilio` | opcional | [`ReceptorDomicilio`] |
    pub struct Receptor = "cce20:Receptor";
    order = [
        "cce20:Domicilio",
    ];
    spec = RECEPTOR_SPEC, attributes = &RECEPTOR_ATTRIBUTES, children = &RECEPTOR_CHILDREN;
}

impl Receptor {
    /// Nodo hijo `cce20:Domicilio` (opcional), si existe.
    ///
    /// Nodo requerido para expresar el domicilio del receptor del comprobante.
    pub fn domicilio(&self) -> Option<&ReceptorDomicilio> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cce20:Domicilio`, creándolo si no existe.
    pub fn domicilio_mut(&mut self) -> &mut ReceptorDomicilio {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cce20:Domicilio`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar el domicilio del receptor del comprobante.
    pub fn add_domicilio(&mut self, attributes: impl IntoAttributes) -> &mut ReceptorDomicilio {
        ElementChildren::single_child_with(self, attributes)
    }
}

static RECEPTOR_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "NumRegIdTrib",
    required: false,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:string",
        min_length: Some(6),
        max_length: Some(40),
        white_space: Some("collapse"),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo condicional para incorporar el número de identificación o registro fiscal del país de residencia para efectos fiscales del receptor del CFDI.",
}];

static RECEPTOR_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "cce20:Domicilio",
    min_occurs: 0,
    max_occurs: Some(1),
    choice: None,
    element: &RECEPTOR_DOMICILIO_SPEC,
}];

static RECEPTOR_SPEC: ElementSpec = ElementSpec {
    name: "cce20:Receptor",
    namespace: NAMESPACE,
    rust_type: "Receptor",
    documentation: "Nodo condicional para capturar los datos complementarios del receptor del CFDI.",
    attributes: &RECEPTOR_ATTRIBUTES,
    children: &RECEPTOR_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Receptor>,
};

define_element! {
    /// Nodo `cce20:Destinatario` (Comercio Exterior 2.0).
    ///
    /// Nodo opcional para capturar los datos del destinatario de la mercancía cuando éste sea distinto del receptor del CFDI.
    ///
    /// Se usa dentro de: [`ComercioExterior`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `NumRegIdTrib` | opcional | `xs:string`; longitud de 6 a 40 | Atributo opcional para incorporar el número de identificación o registro fiscal del país de residencia para efectos fiscales del destinatario de la mercancía exportada. |
    /// | `Nombre` | opcional | `xs:string`; longitud de 1 a 300; patrón `[^\|]{1,300}` | Atributo opcional para expresar el nombre completo, denominación o razón social del destinatario de la mercancía exportada. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cce20:Domicilio` | 1 o más | [`ReceptorDomicilio`] |
    pub struct Destinatario = "cce20:Destinatario";
    order = [
        "cce20:Domicilio",
    ];
    spec = DESTINATARIO_SPEC, attributes = &DESTINATARIO_ATTRIBUTES, children = &DESTINATARIO_CHILDREN;
}

impl Destinatario {
    /// Agrega un nuevo nodo hijo `cce20:Domicilio` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar el domicilio del destinatario de la mercancía.
    pub fn add_domicilio(&mut self, attributes: impl IntoAttributes) -> &mut ReceptorDomicilio {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cce20:Domicilio`, uno por cada conjunto de atributos.
    pub fn multi_domicilio<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_domicilio(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cce20:Domicilio`.
    pub fn iter_domicilio(&self) -> impl Iterator<Item = &ReceptorDomicilio> {
        self.node().elements::<ReceptorDomicilio>()
    }
}

static DESTINATARIO_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "NumRegIdTrib",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(6),
            max_length: Some(40),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para incorporar el número de identificación o registro fiscal del país de residencia para efectos fiscales del destinatario de la mercancía exportada.",
    },
    AttributeSpec {
        name: "Nombre",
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
        documentation: "Atributo opcional para expresar el nombre completo, denominación o razón social del destinatario de la mercancía exportada.",
    },
];

static DESTINATARIO_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "cce20:Domicilio",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &RECEPTOR_DOMICILIO_SPEC,
}];

static DESTINATARIO_SPEC: ElementSpec = ElementSpec {
    name: "cce20:Destinatario",
    namespace: NAMESPACE,
    rust_type: "Destinatario",
    documentation: "Nodo opcional para capturar los datos del destinatario de la mercancía cuando éste sea distinto del receptor del CFDI.",
    attributes: &DESTINATARIO_ATTRIBUTES,
    children: &DESTINATARIO_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Destinatario>,
};

define_element! {
    /// Nodo `cce20:Mercancias` (Comercio Exterior 2.0).
    ///
    /// Nodo requerido para capturar la información de la declaración de las mercancías exportadas.
    ///
    /// Se usa dentro de: [`ComercioExterior`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cce20:Mercancia` | 1 o más | [`Mercancia`] |
    pub struct Mercancias = "cce20:Mercancias";
    order = [
        "cce20:Mercancia",
    ];
    spec = MERCANCIAS_SPEC, attributes = &[], children = &MERCANCIAS_CHILDREN;
}

impl Mercancias {
    /// Agrega un nuevo nodo hijo `cce20:Mercancia` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para capturar la información de la declaración de cada mercancía exportada.
    pub fn add_mercancia(&mut self, attributes: impl IntoAttributes) -> &mut Mercancia {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cce20:Mercancia`, uno por cada conjunto de atributos.
    pub fn multi_mercancia<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_mercancia(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cce20:Mercancia`.
    pub fn iter_mercancia(&self) -> impl Iterator<Item = &Mercancia> {
        self.node().elements::<Mercancia>()
    }
}

static MERCANCIAS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "cce20:Mercancia",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &MERCANCIA_SPEC,
}];

static MERCANCIAS_SPEC: ElementSpec = ElementSpec {
    name: "cce20:Mercancias",
    namespace: NAMESPACE,
    rust_type: "Mercancias",
    documentation: "Nodo requerido para capturar la información de la declaración de las mercancías exportadas.",
    attributes: &[],
    children: &MERCANCIAS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Mercancias>,
};

define_element! {
    /// Nodo `cce20:Domicilio` (Comercio Exterior 2.0).
    ///
    /// Nodo requerido para expresar el domicilio del emisor del comprobante.
    ///
    /// Se usa dentro de: [`Emisor`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Calle` | requerido | `tdCFDI:t_Descrip100` (`xs:string`); longitud de 1 a 100; patrón `[^\|]{1,100}` | Atributo requerido que sirve para precisar la calle en que está ubicado el domicilio del emisor del comprobante. |
    /// | `NumeroExterior` | opcional | `tdCFDI:t_NumeroDomicilio` (`xs:string`); longitud de 1 a 55; patrón `[^\|]{1,55}` | Atributo opcional que sirve para expresar el número exterior en donde se ubica el domicilio del emisor del comprobante. |
    /// | `NumeroInterior` | opcional | `tdCFDI:t_NumeroDomicilio` (`xs:string`); longitud de 1 a 55; patrón `[^\|]{1,55}` | Atributo opcional que sirve para expresar el número interior, en caso de existir, en donde se ubica el domicilio del emisor del comprobante. |
    /// | `Colonia` | opcional | `catCFDI:c_Colonia` (catálogo) | Atributo opcional que sirve para expresar la clave de la colonia en donde se ubica el domicilio del emisor del comprobante, conforme con el catálogo c\_Colonia publicado en el Portal del SAT en internet. |
    /// | `Localidad` | opcional | `catCFDI:c_Localidad` (catálogo) | Atributo opcional que sirve para precisar la clave de la ciudad, población, distrito u otro análogo en donde se ubica el domicilio del emisor del comprobante, conforme al catálogo c\_Localidad publicado en el Portal del SAT en internet. |
    /// | `Referencia` | opcional | `tdCFDI:t_Referencia` (`xs:string`); longitud de 1 a 250; patrón `[^\|]{1,250}` | Atributo opcional para expresar una referencia geográfica adicional que permita una más fácil o precisa ubicación del domicilio del emisor del comprobante, por ejemplo las coordenadas GPS. |
    /// | `Municipio` | opcional | `catCFDI:c_Municipio` (catálogo) | Atributo opcional que sirve para registrar el municipio, delegación o alcaldía, condado o dato análogo del domicilio del emisor del comprobante, conforme al catálogo c\_Municipio publicado en el Portal del SAT en internet. |
    /// | `Estado` | requerido | `catCFDI:c_Estado` (catálogo) | Atributo requerido para señalar la clave del estado en donde se encuentra ubicado el domicilio del emisor del comprobante, conforme al catálogo c\_Estado publicado en el Portal del SAT en internet que está basado en la especificación ISO 3166-2. |
    /// | `Pais` | requerido | `catCFDI:c_Pais` (catálogo) | Atributo requerido que sirve para precisar la clave del país donde se encuentra ubicado el domicilio del emisor del comprobante, conforme al catálogo c\_Pais publicado en el Portal del SAT en internet que está basado en la especificación ISO 3166-1. Debe tener el valor MEX. |
    /// | `CodigoPostal` | requerido | `catCFDI:c_CodigoPostal` (catálogo) | Atributo requerido que sirve para registrar la clave del código postal en donde se encuentra ubicado el domicilio del emisor del comprobante, conforme al catálogo c\_CodigoPostal publicado en el Portal del SAT en internet. |
    pub struct Domicilio = "cce20:Domicilio";
    spec = DOMICILIO_SPEC, attributes = &DOMICILIO_ATTRIBUTES, children = &[];
}

static DOMICILIO_ATTRIBUTES: [AttributeSpec; 10] = [
    AttributeSpec {
        name: "Calle",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Descrip100"),
            base: "xs:string",
            patterns: &["[^|]{1,100}"],
            min_length: Some(1),
            max_length: Some(100),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que sirve para precisar la calle en que está ubicado el domicilio del emisor del comprobante.",
    },
    AttributeSpec {
        name: "NumeroExterior",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_NumeroDomicilio"),
            base: "xs:string",
            patterns: &["[^|]{1,55}"],
            min_length: Some(1),
            max_length: Some(55),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que sirve para expresar el número exterior en donde se ubica el domicilio del emisor del comprobante.",
    },
    AttributeSpec {
        name: "NumeroInterior",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_NumeroDomicilio"),
            base: "xs:string",
            patterns: &["[^|]{1,55}"],
            min_length: Some(1),
            max_length: Some(55),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que sirve para expresar el número interior, en caso de existir, en donde se ubica el domicilio del emisor del comprobante.",
    },
    AttributeSpec {
        name: "Colonia",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Colonia"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que sirve para expresar la clave de la colonia en donde se ubica el domicilio del emisor del comprobante, conforme con el catálogo c_Colonia publicado en el Portal del SAT en internet.",
    },
    AttributeSpec {
        name: "Localidad",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Localidad"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que sirve para precisar la clave de la ciudad, población, distrito u otro análogo en donde se ubica el domicilio del emisor del comprobante, conforme al catálogo c_Localidad publicado en el Portal del SAT en internet.",
    },
    AttributeSpec {
        name: "Referencia",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Referencia"),
            base: "xs:string",
            patterns: &["[^|]{1,250}"],
            min_length: Some(1),
            max_length: Some(250),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar una referencia geográfica adicional que permita una más fácil o precisa ubicación del domicilio del emisor del comprobante, por ejemplo las coordenadas GPS.",
    },
    AttributeSpec {
        name: "Municipio",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Municipio"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que sirve para registrar el municipio, delegación o alcaldía, condado o dato análogo del domicilio del emisor del comprobante, conforme al catálogo c_Municipio publicado en el Portal del SAT en internet.",
    },
    AttributeSpec {
        name: "Estado",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Estado"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar la clave del estado en donde se encuentra ubicado el domicilio del emisor del comprobante, conforme al catálogo c_Estado publicado en el Portal del SAT en internet que está basado en la especificación ISO 3166-2.",
    },
    AttributeSpec {
        name: "Pais",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Pais"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que sirve para precisar la clave del país donde se encuentra ubicado el domicilio del emisor del comprobante, conforme al catálogo c_Pais publicado en el Portal del SAT en internet que está basado en la especificación ISO 3166-1. Debe tener el valor MEX.",
    },
    AttributeSpec {
        name: "CodigoPostal",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_CodigoPostal"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que sirve para registrar la clave del código postal en donde se encuentra ubicado el domicilio del emisor del comprobante, conforme al catálogo c_CodigoPostal publicado en el Portal del SAT en internet.",
    },
];

static DOMICILIO_SPEC: ElementSpec = ElementSpec {
    name: "cce20:Domicilio",
    namespace: NAMESPACE,
    rust_type: "Domicilio",
    documentation: "Nodo requerido para expresar el domicilio del emisor del comprobante.",
    attributes: &DOMICILIO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Domicilio>,
};

define_element! {
    /// Nodo `cce20:Domicilio` (Comercio Exterior 2.0).
    ///
    /// Nodo requerido para expresar el domicilio del receptor del comprobante.
    ///
    /// Se usa dentro de: [`Receptor`], [`Destinatario`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Calle` | requerido | `tdCFDI:t_Descrip100` (`xs:string`); longitud de 1 a 100; patrón `[^\|]{1,100}` | Atributo requerido que sirve para precisar la calle en la que está ubicado el domicilio del receptor del comprobante. |
    /// | `NumeroExterior` | opcional | `tdCFDI:t_NumeroDomicilio` (`xs:string`); longitud de 1 a 55; patrón `[^\|]{1,55}` | Atributo opcional que sirve para expresar el número exterior en donde se ubica el domicilio del receptor del comprobante. |
    /// | `NumeroInterior` | opcional | `tdCFDI:t_NumeroDomicilio` (`xs:string`); longitud de 1 a 55; patrón `[^\|]{1,55}` | Atributo opcional que sirve para expresar el número interior, en caso de existir, en donde se ubica el domicilio del receptor del comprobante. |
    /// | `Colonia` | opcional | `tdCFDI:t_Descrip120` (`xs:string`); longitud de 1 a 120; patrón `[^\|]{1,120}` | Atributo opcional que sirve para expresar la colonia o dato análogo en donde se ubica el domicilio del receptor del comprobante. |
    /// | `Localidad` | opcional | `tdCFDI:t_Descrip120` (`xs:string`); longitud de 1 a 120; patrón `[^\|]{1,120}` | Atributo opcional que sirve para precisar la ciudad, población, otro dato análogo en donde se ubica el domicilio del receptor del comprobante. |
    /// | `Referencia` | opcional | `tdCFDI:t_Referencia` (`xs:string`); longitud de 1 a 250; patrón `[^\|]{1,250}` | Atributo opcional para registrar una referencia geográfica adicional que permita una más fácil o precisa ubicación del domicilio del receptor del comprobante, por ejemplo las coordenadas GPS. |
    /// | `Municipio` | opcional | `tdCFDI:t_Descrip120` (`xs:string`); longitud de 1 a 120; patrón `[^\|]{1,120}` | Atributo opcional que sirve para registrar el municipio, delegación o alcaldía, condado o dato análogo en donde se encuentra ubicado el domicilio del receptor del comprobante. |
    /// | `Estado` | requerido | `xs:string`; longitud de 1 a 30; patrón `[^\|]{1,30}` | Atributo requerido para señalar el estado, entidad, región, comunidad u otra figura análoga en donde se encuentra ubicado el domicilio del receptor del comprobante. El catálogo se publica en el Portal del SAT en internet y será conforme con la especificación ISO 3166-2. |
    /// | `Pais` | requerido | `catCFDI:c_Pais` (catálogo) | Atributo requerido que sirve para precisar la clave del país donde se encuentra ubicado el domicilio del receptor del comprobante, conforme al catálogo c\_ Pais publicado en el Portal del SAT en internet que está basado en la especificación ISO 3166-1. |
    /// | `CodigoPostal` | requerido | `xs:string`; longitud de 1 a 12 | Atributo requerido que sirve para registrar el código postal en donde se encuentra ubicado el domicilio del receptor del comprobante. |
    pub struct ReceptorDomicilio = "cce20:Domicilio";
    spec = RECEPTOR_DOMICILIO_SPEC, attributes = &RECEPTOR_DOMICILIO_ATTRIBUTES, children = &[];
}

static RECEPTOR_DOMICILIO_ATTRIBUTES: [AttributeSpec; 10] = [
    AttributeSpec {
        name: "Calle",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Descrip100"),
            base: "xs:string",
            patterns: &["[^|]{1,100}"],
            min_length: Some(1),
            max_length: Some(100),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que sirve para precisar la calle en la que está ubicado el domicilio del receptor del comprobante.",
    },
    AttributeSpec {
        name: "NumeroExterior",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_NumeroDomicilio"),
            base: "xs:string",
            patterns: &["[^|]{1,55}"],
            min_length: Some(1),
            max_length: Some(55),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que sirve para expresar el número exterior en donde se ubica el domicilio del receptor del comprobante.",
    },
    AttributeSpec {
        name: "NumeroInterior",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_NumeroDomicilio"),
            base: "xs:string",
            patterns: &["[^|]{1,55}"],
            min_length: Some(1),
            max_length: Some(55),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que sirve para expresar el número interior, en caso de existir, en donde se ubica el domicilio del receptor del comprobante.",
    },
    AttributeSpec {
        name: "Colonia",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Descrip120"),
            base: "xs:string",
            patterns: &["[^|]{1,120}"],
            min_length: Some(1),
            max_length: Some(120),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que sirve para expresar la colonia o dato análogo en donde se ubica el domicilio del receptor del comprobante.",
    },
    AttributeSpec {
        name: "Localidad",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Descrip120"),
            base: "xs:string",
            patterns: &["[^|]{1,120}"],
            min_length: Some(1),
            max_length: Some(120),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que sirve para precisar la ciudad, población, otro dato análogo en donde se ubica el domicilio del receptor del comprobante.",
    },
    AttributeSpec {
        name: "Referencia",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Referencia"),
            base: "xs:string",
            patterns: &["[^|]{1,250}"],
            min_length: Some(1),
            max_length: Some(250),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar una referencia geográfica adicional que permita una más fácil o precisa ubicación del domicilio del receptor del comprobante, por ejemplo las coordenadas GPS.",
    },
    AttributeSpec {
        name: "Municipio",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Descrip120"),
            base: "xs:string",
            patterns: &["[^|]{1,120}"],
            min_length: Some(1),
            max_length: Some(120),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que sirve para registrar el municipio, delegación o alcaldía, condado o dato análogo en donde se encuentra ubicado el domicilio del receptor del comprobante.",
    },
    AttributeSpec {
        name: "Estado",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,30}"],
            min_length: Some(1),
            max_length: Some(30),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar el estado, entidad, región, comunidad u otra figura análoga en donde se encuentra ubicado el domicilio del receptor del comprobante. El catálogo se publica en el Portal del SAT en internet y será conforme con la especificación ISO 3166-2.",
    },
    AttributeSpec {
        name: "Pais",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Pais"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que sirve para precisar la clave del país donde se encuentra ubicado el domicilio del receptor del comprobante, conforme al catálogo c_ Pais publicado en el Portal del SAT en internet que está basado en la especificación ISO 3166-1.",
    },
    AttributeSpec {
        name: "CodigoPostal",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(12),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que sirve para registrar el código postal en donde se encuentra ubicado el domicilio del receptor del comprobante.",
    },
];

static RECEPTOR_DOMICILIO_SPEC: ElementSpec = ElementSpec {
    name: "cce20:Domicilio",
    namespace: NAMESPACE,
    rust_type: "ReceptorDomicilio",
    documentation: "Nodo requerido para expresar el domicilio del receptor del comprobante.",
    attributes: &RECEPTOR_DOMICILIO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ReceptorDomicilio>,
};

define_element! {
    /// Nodo `cce20:Mercancia` (Comercio Exterior 2.0).
    ///
    /// Nodo requerido para capturar la información de la declaración de cada mercancía exportada.
    ///
    /// Se usa dentro de: [`Mercancias`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `NoIdentificacion` | requerido | `xs:string`; longitud de 1 a 100; patrón `[^\|]{1,100}` | Atributo requerido que sirve para expresar el número de parte, la clave de identificación que asigna la empresa o el número de serie de la mercancía exportada. |
    /// | `FraccionArancelaria` | opcional | `catComExt:c_FraccionArancelaria` (catálogo) | Atributo condicional que sirve para expresar la clave de la fracción arancelaria correspondiente a la descripción de la mercancía exportada. Debe ser conforme al catálogo c\_FraccionArancelaria publicado en el Portal del SAT en internet. |
    /// | `CantidadAduana` | opcional | `xs:decimal`; mínimo `0.001`; patrón `[0-9]{1,14}(.([0-9]{1,3}))?` | Atributo opcional para precisar la cantidad de bienes en la aduana conforme a la UnidadAduana cuando en el nodo Comprobante:Conceptos:Concepto se hubiera registrado información comercial. |
    /// | `UnidadAduana` | opcional | `catComExt:c_UnidadAduana` (catálogo) | Atributo condicional para precisar la clave de la unidad de medida aplicable para la cantidad expresada en la mercancía en la aduana, conforme al catálogo c\_UnidadAduana publicado en el Portal del SAT en internet. |
    /// | `ValorUnitarioAduana` | opcional | `xs:decimal`; mínimo `0.000000`; patrón `[0-9]{1,16}(.([0-9]{1,6}))?` | Atributo condicional para precisar el valor o precio unitario del bien en la aduana. Se expresa en dólares de Estados Unidos de América (USD), el cual puede estar registrado hasta con 6 decimales. |
    /// | `ValorDolares` | requerido | `xs:decimal`; mínimo `0.0000`; patrón `[0-9]{1,16}(.([0-9]{1,4}))?` | Atributo requerido que indica el valor total en dólares de Estados Unidos de América (USD). |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cce20:DescripcionesEspecificas` | 0 o más | [`DescripcionesEspecificas`] |
    pub struct Mercancia = "cce20:Mercancia";
    order = [
        "cce20:DescripcionesEspecificas",
    ];
    spec = MERCANCIA_SPEC, attributes = &MERCANCIA_ATTRIBUTES, children = &MERCANCIA_CHILDREN;
}

impl Mercancia {
    /// Agrega un nuevo nodo hijo `cce20:DescripcionesEspecificas` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que indica la lista de descripciones específicas de la mercancía.
    pub fn add_descripciones_especificas(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut DescripcionesEspecificas {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cce20:DescripcionesEspecificas`, uno por cada conjunto de atributos.
    pub fn multi_descripciones_especificas<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_descripciones_especificas(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cce20:DescripcionesEspecificas`.
    pub fn iter_descripciones_especificas(
        &self,
    ) -> impl Iterator<Item = &DescripcionesEspecificas> {
        self.node().elements::<DescripcionesEspecificas>()
    }
}

static MERCANCIA_ATTRIBUTES: [AttributeSpec; 6] = [
    AttributeSpec {
        name: "NoIdentificacion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,100}"],
            min_length: Some(1),
            max_length: Some(100),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que sirve para expresar el número de parte, la clave de identificación que asigna la empresa o el número de serie de la mercancía exportada.",
    },
    AttributeSpec {
        name: "FraccionArancelaria",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catComExt:c_FraccionArancelaria"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional que sirve para expresar la clave de la fracción arancelaria correspondiente a la descripción de la mercancía exportada. Debe ser conforme al catálogo c_FraccionArancelaria publicado en el Portal del SAT en internet.",
    },
    AttributeSpec {
        name: "CantidadAduana",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            patterns: &["[0-9]{1,14}(.([0-9]{1,3}))?"],
            min_inclusive: Some("0.001"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para precisar la cantidad de bienes en la aduana conforme a la UnidadAduana cuando en el nodo Comprobante:Conceptos:Concepto se hubiera registrado información comercial.",
    },
    AttributeSpec {
        name: "UnidadAduana",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catComExt:c_UnidadAduana"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para precisar la clave de la unidad de medida aplicable para la cantidad expresada en la mercancía en la aduana, conforme al catálogo c_UnidadAduana publicado en el Portal del SAT en internet.",
    },
    AttributeSpec {
        name: "ValorUnitarioAduana",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            patterns: &["[0-9]{1,16}(.([0-9]{1,6}))?"],
            min_inclusive: Some("0.000000"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para precisar el valor o precio unitario del bien en la aduana. Se expresa en dólares de Estados Unidos de América (USD), el cual puede estar registrado hasta con 6 decimales.",
    },
    AttributeSpec {
        name: "ValorDolares",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            patterns: &["[0-9]{1,16}(.([0-9]{1,4}))?"],
            min_inclusive: Some("0.0000"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que indica el valor total en dólares de Estados Unidos de América (USD).",
    },
];

static MERCANCIA_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "cce20:DescripcionesEspecificas",
    min_occurs: 0,
    max_occurs: None,
    choice: None,
    element: &DESCRIPCIONES_ESPECIFICAS_SPEC,
}];

static MERCANCIA_SPEC: ElementSpec = ElementSpec {
    name: "cce20:Mercancia",
    namespace: NAMESPACE,
    rust_type: "Mercancia",
    documentation: "Nodo requerido para capturar la información de la declaración de cada mercancía exportada.",
    attributes: &MERCANCIA_ATTRIBUTES,
    children: &MERCANCIA_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Mercancia>,
};

define_element! {
    /// Nodo `cce20:DescripcionesEspecificas` (Comercio Exterior 2.0).
    ///
    /// Nodo opcional que indica la lista de descripciones específicas de la mercancía. Una mercancía puede tener más de una descripción específica.
    ///
    /// Se usa dentro de: [`Mercancia`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Marca` | requerido | `xs:string`; longitud de 1 a 35; patrón `[^\|]{1,35}` | Atributo requerido que indica la marca de la mercancía. |
    /// | `Modelo` | opcional | `xs:string`; longitud de 1 a 80; patrón `[^\|]{1,80}` | Atributo opcional que indica el modelo de la mercancía. |
    /// | `SubModelo` | opcional | `xs:string`; longitud de 1 a 50; patrón `[^\|]{1,50}` | Atributo opcional que indica el submodelo de la mercancía. |
    /// | `NumeroSerie` | opcional | `xs:string`; longitud de 1 a 40; patrón `[^\|]{1,40}` | Atributo opcional que indica el número de serie de la mercancía. |
    pub struct DescripcionesEspecificas = "cce20:DescripcionesEspecificas";
    spec = DESCRIPCIONES_ESPECIFICAS_SPEC, attributes = &DESCRIPCIONES_ESPECIFICAS_ATTRIBUTES, children = &[];
}

static DESCRIPCIONES_ESPECIFICAS_ATTRIBUTES: [AttributeSpec; 4] = [
    AttributeSpec {
        name: "Marca",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,35}"],
            min_length: Some(1),
            max_length: Some(35),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que indica la marca de la mercancía.",
    },
    AttributeSpec {
        name: "Modelo",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,80}"],
            min_length: Some(1),
            max_length: Some(80),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que indica el modelo de la mercancía.",
    },
    AttributeSpec {
        name: "SubModelo",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,50}"],
            min_length: Some(1),
            max_length: Some(50),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que indica el submodelo de la mercancía.",
    },
    AttributeSpec {
        name: "NumeroSerie",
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
        documentation: "Atributo opcional que indica el número de serie de la mercancía.",
    },
];

static DESCRIPCIONES_ESPECIFICAS_SPEC: ElementSpec = ElementSpec {
    name: "cce20:DescripcionesEspecificas",
    namespace: NAMESPACE,
    rust_type: "DescripcionesEspecificas",
    documentation: "Nodo opcional que indica la lista de descripciones específicas de la mercancía. Una mercancía puede tener más de una descripción específica.",
    attributes: &DESCRIPCIONES_ESPECIFICAS_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DescripcionesEspecificas>,
};
