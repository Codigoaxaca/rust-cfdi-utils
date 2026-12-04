// Código generado por `cargo run -p xtask -- elements`. No editar.
//! CFDI 4.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/4/cfdv40.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/cfd/4` |
//! | Prefijo | `cfdi` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/4/cfdv40.xsd> |
//! | Uso | Comprobante fiscal digital por Internet |
//! | Elemento raíz | [`Comprobante`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de CFDI 4.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/cfd/4";
/// Prefijo canónico del SAT para CFDI 4.0.
pub const PREFIX: &str = "cfdi";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/sitio_internet/cfd/4/cfdv40.xsd";

/// Metadatos del esquema de CFDI 4.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "cfdi40",
    title: "CFDI 4.0",
    kind: SchemaKind::Comprobante,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&COMPROBANTE_SPEC],
};

define_element! {
    /// Nodo `cfdi:Comprobante` (CFDI 4.0).
    ///
    /// Estándar de Comprobante Fiscal Digital por Internet.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:cfdi="http://www.sat.gob.mx/cfd/4"`
    /// - `xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/cfd/4 http://www.sat.gob.mx/sitio_internet/cfd/4/cfdv40.xsd"`
    /// - `Version="4.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `4.0` | `xs:string` | Atributo requerido con valor prefijado a 4.0 que indica la versión del estándar bajo el que se encuentra expresado el comprobante. |
    /// | `Serie` | opcional | `xs:string`; longitud de 1 a 25; patrón `[^\|]{1,25}` | Atributo opcional para precisar la serie para control interno del contribuyente. Este atributo acepta una cadena de caracteres. |
    /// | `Folio` | opcional | `xs:string`; longitud de 1 a 40; patrón `[^\|]{1,40}` | Atributo opcional para control interno del contribuyente que expresa el folio del comprobante, acepta una cadena de caracteres. |
    /// | `Fecha` | requerido | `tdCFDI:t_FechaH` (`xs:dateTime`); patrón `(20[1-9][0-9])-(0[1-9]\|1[0-2])-(0[1-9]\|[12][0-9]\|3[01])T(([01][0-9]\|2[0-3]):[0-5][0-9]:[0-5][0-9])` | Atributo requerido para la expresión de la fecha y hora de expedición del Comprobante Fiscal Digital por Internet. Se expresa en la forma AAAA-MM-DDThh:mm:ss y debe corresponder con la hora local donde se expide el comprobante. |
    /// | `Sello` | requerido | `xs:string` | Atributo requerido para contener el sello digital del comprobante fiscal, al que hacen referencia las reglas de resolución miscelánea vigente. El sello debe ser expresado como una cadena de texto en formato Base 64. |
    /// | `FormaPago` | opcional | `catCFDI:c_FormaPago` (catálogo) | Atributo condicional para expresar la clave de la forma de pago de los bienes o servicios amparados por el comprobante. |
    /// | `NoCertificado` | requerido | `xs:string`; longitud 20; patrón `[0-9]{20}` | Atributo requerido para expresar el número de serie del certificado de sello digital que ampara al comprobante, de acuerdo con el acuse correspondiente a 20 posiciones otorgado por el sistema del SAT. |
    /// | `Certificado` | requerido | `xs:string` | Atributo requerido que sirve para incorporar el certificado de sello digital que ampara al comprobante, como texto en formato base 64. |
    /// | `CondicionesDePago` | opcional | `xs:string`; longitud de 1 a 1000; patrón `[^\|]{1,1000}` | Atributo condicional para expresar las condiciones comerciales aplicables para el pago del comprobante fiscal digital por Internet. Este atributo puede ser condicionado mediante atributos o complementos. |
    /// | `SubTotal` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para representar la suma de los importes de los conceptos antes de descuentos e impuesto. No se permiten valores negativos. |
    /// | `Descuento` | opcional | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo condicional para representar el importe total de los descuentos aplicables antes de impuestos. No se permiten valores negativos. Se debe registrar cuando existan conceptos con descuento. |
    /// | `Moneda` | requerido | `catCFDI:c_Moneda` (catálogo) | Atributo requerido para identificar la clave de la moneda utilizada para expresar los montos, cuando se usa moneda nacional se registra MXN. Conforme con la especificación ISO 4217. |
    /// | `TipoCambio` | opcional | `xs:decimal`; hasta 6 decimales; mínimo `0.000001` | Atributo condicional para representar el tipo de cambio FIX conforme con la moneda usada. Es requerido cuando la clave de moneda es distinta de MXN y de XXX. El valor debe reflejar el número de pesos mexicanos que equivalen a una unidad de la divisa señalada en el atributo moneda. Si el valor está fuera del porcentaje aplicable a la moneda tomado del catálogo c\_Moneda, el emisor debe obtener del PAC que vaya a timbrar el CFDI, de manera no automática, una clave de confirmación para ratificar que el valor es correcto e integrar dicha clave en el atributo Confirmacion. |
    /// | `Total` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para representar la suma del subtotal, menos los descuentos aplicables, más las contribuciones recibidas (impuestos trasladados - federales y/o locales, derechos, productos, aprovechamientos, aportaciones de seguridad social, contribuciones de mejoras) menos los impuestos retenidos federales y/o locales. Si el valor es superior al límite que establezca el SAT en la Resolución Miscelánea Fiscal vigente, el emisor debe obtener del PAC que vaya a timbrar el CFDI, de manera no automática, una clave de confirmación para ratificar que el valor es correcto e integrar dicha clave en el atributo Confirmacion. No se permiten valores negativos. |
    /// | `TipoDeComprobante` | requerido | `catCFDI:c_TipoDeComprobante` (catálogo) | Atributo requerido para expresar la clave del efecto del comprobante fiscal para el contribuyente emisor. |
    /// | `Exportacion` | requerido | `catCFDI:c_Exportacion` (catálogo) | Atributo requerido para expresar si el comprobante ampara una operación de exportación. |
    /// | `MetodoPago` | opcional | `catCFDI:c_MetodoPago` (catálogo) | Atributo condicional para precisar la clave del método de pago que aplica para este comprobante fiscal digital por Internet, conforme al Artículo 29-A fracción VII incisos a y b del CFF. |
    /// | `LugarExpedicion` | requerido | `catCFDI:c_CodigoPostal` (catálogo) | Atributo requerido para incorporar el código postal del lugar de expedición del comprobante (domicilio de la matriz o de la sucursal). |
    /// | `Confirmacion` | opcional | `xs:string`; longitud 5; patrón `[0-9a-zA-Z]{5}` | Atributo condicional para registrar la clave de confirmación que entregue el PAC para expedir el comprobante con importes grandes, con un tipo de cambio fuera del rango establecido o con ambos casos. Es requerido cuando se registra un tipo de cambio o un total fuera del rango establecido. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cfdi:InformacionGlobal` | opcional | [`InformacionGlobal`] |
    /// | `cfdi:CfdiRelacionados` | 0 o más | [`CfdiRelacionados`] |
    /// | `cfdi:Emisor` | requerido | [`Emisor`] |
    /// | `cfdi:Receptor` | requerido | [`Receptor`] |
    /// | `cfdi:Conceptos` | requerido | [`Conceptos`] |
    /// | `cfdi:Impuestos` | opcional | [`Impuestos`] |
    /// | `cfdi:Complemento` | opcional | [`Complemento`] |
    /// | `cfdi:Addenda` | opcional | [`Addenda`] |
    pub struct Comprobante = "cfdi:Comprobante";
    order = [
        "cfdi:InformacionGlobal",
        "cfdi:CfdiRelacionados",
        "cfdi:Emisor",
        "cfdi:Receptor",
        "cfdi:Conceptos",
        "cfdi:Impuestos",
        "cfdi:Complemento",
        "cfdi:Addenda",
    ];
    fixed = [
        ("xmlns:cfdi", "http://www.sat.gob.mx/cfd/4"),
        ("xmlns:xsi", "http://www.w3.org/2001/XMLSchema-instance"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/cfd/4 http://www.sat.gob.mx/sitio_internet/cfd/4/cfdv40.xsd"),
        ("Version", "4.0"),
    ];
    spec = COMPROBANTE_SPEC, attributes = &COMPROBANTE_ATTRIBUTES, children = &COMPROBANTE_CHILDREN;
}

impl Comprobante {
    /// Nodo hijo `cfdi:InformacionGlobal` (opcional), si existe.
    ///
    /// Nodo condicional para precisar la información relacionada con el comprobante global.
    pub fn informacion_global(&self) -> Option<&InformacionGlobal> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cfdi:InformacionGlobal`, creándolo si no existe.
    pub fn informacion_global_mut(&mut self) -> &mut InformacionGlobal {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cfdi:InformacionGlobal`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para precisar la información relacionada con el comprobante global.
    pub fn add_informacion_global(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut InformacionGlobal {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Agrega un nuevo nodo hijo `cfdi:CfdiRelacionados` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para precisar la información de los comprobantes relacionados.
    pub fn add_cfdi_relacionados(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut CfdiRelacionados {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cfdi:CfdiRelacionados`, uno por cada conjunto de atributos.
    pub fn multi_cfdi_relacionados<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_cfdi_relacionados(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cfdi:CfdiRelacionados`.
    pub fn iter_cfdi_relacionados(&self) -> impl Iterator<Item = &CfdiRelacionados> {
        self.node().elements::<CfdiRelacionados>()
    }

    /// Nodo hijo `cfdi:Emisor` (requerido), si existe.
    ///
    /// Nodo requerido para expresar la información del contribuyente emisor del comprobante.
    pub fn emisor(&self) -> Option<&Emisor> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cfdi:Emisor`, creándolo si no existe.
    pub fn emisor_mut(&mut self) -> &mut Emisor {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cfdi:Emisor`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar la información del contribuyente emisor del comprobante.
    pub fn add_emisor(&mut self, attributes: impl IntoAttributes) -> &mut Emisor {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `cfdi:Receptor` (requerido), si existe.
    ///
    /// Nodo requerido para precisar la información del contribuyente receptor del comprobante.
    pub fn receptor(&self) -> Option<&Receptor> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cfdi:Receptor`, creándolo si no existe.
    pub fn receptor_mut(&mut self) -> &mut Receptor {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cfdi:Receptor`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para precisar la información del contribuyente receptor del comprobante.
    pub fn add_receptor(&mut self, attributes: impl IntoAttributes) -> &mut Receptor {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `cfdi:Conceptos` (requerido), si existe.
    ///
    /// Nodo requerido para listar los conceptos cubiertos por el comprobante.
    pub fn conceptos(&self) -> Option<&Conceptos> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cfdi:Conceptos`, creándolo si no existe.
    pub fn conceptos_mut(&mut self) -> &mut Conceptos {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cfdi:Conceptos`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para listar los conceptos cubiertos por el comprobante.
    pub fn add_conceptos(&mut self, attributes: impl IntoAttributes) -> &mut Conceptos {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `cfdi:Impuestos` (opcional), si existe.
    ///
    /// Nodo condicional para expresar el resumen de los impuestos aplicables.
    pub fn impuestos(&self) -> Option<&Impuestos> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cfdi:Impuestos`, creándolo si no existe.
    pub fn impuestos_mut(&mut self) -> &mut Impuestos {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cfdi:Impuestos`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para expresar el resumen de los impuestos aplicables.
    pub fn add_impuestos(&mut self, attributes: impl IntoAttributes) -> &mut Impuestos {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `cfdi:Complemento` (opcional), si existe.
    ///
    /// Nodo opcional donde se incluye el complemento Timbre Fiscal Digital de manera obligatoria y los nodos complementarios determinados por el SAT, de acuerdo con las disposiciones particulares para un sector o actividad específica.
    pub fn complemento(&self) -> Option<&Complemento> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cfdi:Complemento`, creándolo si no existe.
    pub fn complemento_mut(&mut self) -> &mut Complemento {
        ElementChildren::child_mut(self)
    }

    /// Agrega un elemento (por ejemplo un complemento) dentro de `cfdi:Complemento`, creándolo si no existe,
    /// y devuelve una referencia mutable al elemento agregado.
    ///
    /// Nodo opcional donde se incluye el complemento Timbre Fiscal Digital de manera obligatoria y los nodos complementarios determinados por el SAT, de acuerdo con las disposiciones particulares para un sector o actividad específica.
    pub fn add_complemento<E: NodeWrapper>(&mut self, element: E) -> &mut E {
        self.complemento_mut().node_mut().add_element(element)
    }

    /// Nodo hijo `cfdi:Addenda` (opcional), si existe.
    ///
    /// Nodo opcional para recibir las extensiones al presente formato que sean de utilidad al contribuyente.
    pub fn addenda(&self) -> Option<&Addenda> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cfdi:Addenda`, creándolo si no existe.
    pub fn addenda_mut(&mut self) -> &mut Addenda {
        ElementChildren::child_mut(self)
    }

    /// Agrega un elemento (por ejemplo un complemento) dentro de `cfdi:Addenda`, creándolo si no existe,
    /// y devuelve una referencia mutable al elemento agregado.
    ///
    /// Nodo opcional para recibir las extensiones al presente formato que sean de utilidad al contribuyente.
    pub fn add_addenda<E: NodeWrapper>(&mut self, element: E) -> &mut E {
        self.addenda_mut().node_mut().add_element(element)
    }
}

static COMPROBANTE_ATTRIBUTES: [AttributeSpec; 19] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("4.0"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido con valor prefijado a 4.0 que indica la versión del estándar bajo el que se encuentra expresado el comprobante.",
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
        documentation: "Atributo opcional para precisar la serie para control interno del contribuyente. Este atributo acepta una cadena de caracteres.",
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
        documentation: "Atributo opcional para control interno del contribuyente que expresa el folio del comprobante, acepta una cadena de caracteres.",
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
        documentation: "Atributo requerido para la expresión de la fecha y hora de expedición del Comprobante Fiscal Digital por Internet. Se expresa en la forma AAAA-MM-DDThh:mm:ss y debe corresponder con la hora local donde se expide el comprobante.",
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
        documentation: "Atributo requerido para contener el sello digital del comprobante fiscal, al que hacen referencia las reglas de resolución miscelánea vigente. El sello debe ser expresado como una cadena de texto en formato Base 64.",
    },
    AttributeSpec {
        name: "FormaPago",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_FormaPago"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar la clave de la forma de pago de los bienes o servicios amparados por el comprobante.",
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
        documentation: "Atributo requerido para expresar el número de serie del certificado de sello digital que ampara al comprobante, de acuerdo con el acuse correspondiente a 20 posiciones otorgado por el sistema del SAT.",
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
        documentation: "Atributo requerido que sirve para incorporar el certificado de sello digital que ampara al comprobante, como texto en formato base 64.",
    },
    AttributeSpec {
        name: "CondicionesDePago",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,1000}"],
            min_length: Some(1),
            max_length: Some(1000),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar las condiciones comerciales aplicables para el pago del comprobante fiscal digital por Internet. Este atributo puede ser condicionado mediante atributos o complementos.",
    },
    AttributeSpec {
        name: "SubTotal",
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
        documentation: "Atributo requerido para representar la suma de los importes de los conceptos antes de descuentos e impuesto. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "Descuento",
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
        documentation: "Atributo condicional para representar el importe total de los descuentos aplicables antes de impuestos. No se permiten valores negativos. Se debe registrar cuando existan conceptos con descuento.",
    },
    AttributeSpec {
        name: "Moneda",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Moneda"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para identificar la clave de la moneda utilizada para expresar los montos, cuando se usa moneda nacional se registra MXN. Conforme con la especificación ISO 4217.",
    },
    AttributeSpec {
        name: "TipoCambio",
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
        documentation: "Atributo condicional para representar el tipo de cambio FIX conforme con la moneda usada. Es requerido cuando la clave de moneda es distinta de MXN y de XXX. El valor debe reflejar el número de pesos mexicanos que equivalen a una unidad de la divisa señalada en el atributo moneda. Si el valor está fuera del porcentaje aplicable a la moneda tomado del catálogo c_Moneda, el emisor debe obtener del PAC que vaya a timbrar el CFDI, de manera no automática, una clave de confirmación para ratificar que el valor es correcto e integrar dicha clave en el atributo Confirmacion.",
    },
    AttributeSpec {
        name: "Total",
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
        documentation: "Atributo requerido para representar la suma del subtotal, menos los descuentos aplicables, más las contribuciones recibidas (impuestos trasladados - federales y/o locales, derechos, productos, aprovechamientos, aportaciones de seguridad social, contribuciones de mejoras) menos los impuestos retenidos federales y/o locales. Si el valor es superior al límite que establezca el SAT en la Resolución Miscelánea Fiscal vigente, el emisor debe obtener del PAC que vaya a timbrar el CFDI, de manera no automática, una clave de confirmación para ratificar que el valor es correcto e integrar dicha clave en el atributo Confirmacion. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "TipoDeComprobante",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_TipoDeComprobante"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave del efecto del comprobante fiscal para el contribuyente emisor.",
    },
    AttributeSpec {
        name: "Exportacion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Exportacion"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar si el comprobante ampara una operación de exportación.",
    },
    AttributeSpec {
        name: "MetodoPago",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_MetodoPago"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para precisar la clave del método de pago que aplica para este comprobante fiscal digital por Internet, conforme al Artículo 29-A fracción VII incisos a y b del CFF.",
    },
    AttributeSpec {
        name: "LugarExpedicion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_CodigoPostal"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para incorporar el código postal del lugar de expedición del comprobante (domicilio de la matriz o de la sucursal).",
    },
    AttributeSpec {
        name: "Confirmacion",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[0-9a-zA-Z]{5}"],
            length: Some(5),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar la clave de confirmación que entregue el PAC para expedir el comprobante con importes grandes, con un tipo de cambio fuera del rango establecido o con ambos casos. Es requerido cuando se registra un tipo de cambio o un total fuera del rango establecido.",
    },
];

static COMPROBANTE_CHILDREN: [ChildSpec; 8] = [
    ChildSpec {
        name: "cfdi:InformacionGlobal",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &INFORMACION_GLOBAL_SPEC,
    },
    ChildSpec {
        name: "cfdi:CfdiRelacionados",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &CFDI_RELACIONADOS_SPEC,
    },
    ChildSpec {
        name: "cfdi:Emisor",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &EMISOR_SPEC,
    },
    ChildSpec {
        name: "cfdi:Receptor",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &RECEPTOR_SPEC,
    },
    ChildSpec {
        name: "cfdi:Conceptos",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &CONCEPTOS_SPEC,
    },
    ChildSpec {
        name: "cfdi:Impuestos",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &IMPUESTOS_SPEC,
    },
    ChildSpec {
        name: "cfdi:Complemento",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &COMPLEMENTO_SPEC,
    },
    ChildSpec {
        name: "cfdi:Addenda",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &ADDENDA_SPEC,
    },
];

static COMPROBANTE_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:Comprobante",
    namespace: NAMESPACE,
    rust_type: "Comprobante",
    documentation: "Estándar de Comprobante Fiscal Digital por Internet.",
    attributes: &COMPROBANTE_ATTRIBUTES,
    children: &COMPROBANTE_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Comprobante>,
};

define_element! {
    /// Nodo `cfdi:InformacionGlobal` (CFDI 4.0).
    ///
    /// Nodo condicional para precisar la información relacionada con el comprobante global.
    ///
    /// Se usa dentro de: [`Comprobante`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Periodicidad` | requerido | `catCFDI:c_Periodicidad` (catálogo) | Atributo requerido para expresar el período al que corresponde la información del comprobante global. |
    /// | `Meses` | requerido | `catCFDI:c_Meses` (catálogo) | Atributo requerido para expresar el mes o los meses al que corresponde la información del comprobante global. |
    /// | `Año` | requerido | `xs:short`; mínimo `2019` | Atributo requerido para expresar el año al que corresponde la información del comprobante global. |
    pub struct InformacionGlobal = "cfdi:InformacionGlobal";
    spec = INFORMACION_GLOBAL_SPEC, attributes = &INFORMACION_GLOBAL_ATTRIBUTES, children = &[];
}

static INFORMACION_GLOBAL_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "Periodicidad",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Periodicidad"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el período al que corresponde la información del comprobante global.",
    },
    AttributeSpec {
        name: "Meses",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Meses"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el mes o los meses al que corresponde la información del comprobante global.",
    },
    AttributeSpec {
        name: "Año",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:short",
            min_inclusive: Some("2019"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el año al que corresponde la información del comprobante global.",
    },
];

static INFORMACION_GLOBAL_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:InformacionGlobal",
    namespace: NAMESPACE,
    rust_type: "InformacionGlobal",
    documentation: "Nodo condicional para precisar la información relacionada con el comprobante global.",
    attributes: &INFORMACION_GLOBAL_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<InformacionGlobal>,
};

define_element! {
    /// Nodo `cfdi:CfdiRelacionados` (CFDI 4.0).
    ///
    /// Nodo opcional para precisar la información de los comprobantes relacionados.
    ///
    /// Se usa dentro de: [`Comprobante`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TipoRelacion` | requerido | `catCFDI:c_TipoRelacion` (catálogo) | Atributo requerido para indicar la clave de la relación que existe entre éste que se está generando y el o los CFDI previos. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cfdi:CfdiRelacionado` | 1 o más | [`CfdiRelacionado`] |
    pub struct CfdiRelacionados = "cfdi:CfdiRelacionados";
    order = [
        "cfdi:CfdiRelacionado",
    ];
    spec = CFDI_RELACIONADOS_SPEC, attributes = &CFDI_RELACIONADOS_ATTRIBUTES, children = &CFDI_RELACIONADOS_CHILDREN;
}

impl CfdiRelacionados {
    /// Agrega un nuevo nodo hijo `cfdi:CfdiRelacionado` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para precisar la información de los comprobantes relacionados.
    pub fn add_cfdi_relacionado(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut CfdiRelacionado {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cfdi:CfdiRelacionado`, uno por cada conjunto de atributos.
    pub fn multi_cfdi_relacionado<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_cfdi_relacionado(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cfdi:CfdiRelacionado`.
    pub fn iter_cfdi_relacionado(&self) -> impl Iterator<Item = &CfdiRelacionado> {
        self.node().elements::<CfdiRelacionado>()
    }
}

static CFDI_RELACIONADOS_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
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
    documentation: "Atributo requerido para indicar la clave de la relación que existe entre éste que se está generando y el o los CFDI previos.",
}];

static CFDI_RELACIONADOS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "cfdi:CfdiRelacionado",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &CFDI_RELACIONADO_SPEC,
}];

static CFDI_RELACIONADOS_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:CfdiRelacionados",
    namespace: NAMESPACE,
    rust_type: "CfdiRelacionados",
    documentation: "Nodo opcional para precisar la información de los comprobantes relacionados.",
    attributes: &CFDI_RELACIONADOS_ATTRIBUTES,
    children: &CFDI_RELACIONADOS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<CfdiRelacionados>,
};

define_element! {
    /// Nodo `cfdi:Emisor` (CFDI 4.0).
    ///
    /// Nodo requerido para expresar la información del contribuyente emisor del comprobante.
    ///
    /// Se usa dentro de: [`Comprobante`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Rfc` | requerido | `tdCFDI:t_RFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z&Ñ]{3,4}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[A-Z0-9]{2}[0-9A]` | Atributo requerido para registrar la Clave del Registro Federal de Contribuyentes correspondiente al contribuyente emisor del comprobante. |
    /// | `Nombre` | requerido | `xs:string`; longitud de 1 a 300; patrón `[^\|]{1,300}` | Atributo requerido para registrar el nombre, denominación o razón social del contribuyente inscrito en el RFC, del emisor del comprobante. |
    /// | `RegimenFiscal` | requerido | `catCFDI:c_RegimenFiscal` (catálogo) | Atributo requerido para incorporar la clave del régimen del contribuyente emisor al que aplicará el efecto fiscal de este comprobante. |
    /// | `FacAtrAdquirente` | opcional | `xs:string`; longitud 10; patrón `[0-9]{10}` | Atributo condicional para expresar el número de operación proporcionado por el SAT cuando se trate de un comprobante a través de un PCECFDI o un PCGCFDISP. |
    pub struct Emisor = "cfdi:Emisor";
    spec = EMISOR_SPEC, attributes = &EMISOR_ATTRIBUTES, children = &[];
}

static EMISOR_ATTRIBUTES: [AttributeSpec; 4] = [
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
        documentation: "Atributo requerido para registrar la Clave del Registro Federal de Contribuyentes correspondiente al contribuyente emisor del comprobante.",
    },
    AttributeSpec {
        name: "Nombre",
        required: true,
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
        documentation: "Atributo requerido para registrar el nombre, denominación o razón social del contribuyente inscrito en el RFC, del emisor del comprobante.",
    },
    AttributeSpec {
        name: "RegimenFiscal",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_RegimenFiscal"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para incorporar la clave del régimen del contribuyente emisor al que aplicará el efecto fiscal de este comprobante.",
    },
    AttributeSpec {
        name: "FacAtrAdquirente",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[0-9]{10}"],
            length: Some(10),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el número de operación proporcionado por el SAT cuando se trate de un comprobante a través de un PCECFDI o un PCGCFDISP.",
    },
];

static EMISOR_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:Emisor",
    namespace: NAMESPACE,
    rust_type: "Emisor",
    documentation: "Nodo requerido para expresar la información del contribuyente emisor del comprobante.",
    attributes: &EMISOR_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Emisor>,
};

define_element! {
    /// Nodo `cfdi:Receptor` (CFDI 4.0).
    ///
    /// Nodo requerido para precisar la información del contribuyente receptor del comprobante.
    ///
    /// Se usa dentro de: [`Comprobante`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Rfc` | requerido | `tdCFDI:t_RFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z&Ñ]{3,4}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[A-Z0-9]{2}[0-9A]` | Atributo requerido para registrar la Clave del Registro Federal de Contribuyentes correspondiente al contribuyente receptor del comprobante. |
    /// | `Nombre` | requerido | `xs:string`; longitud de 1 a 300; patrón `[^\|]{1,300}` | Atributo requerido para registrar el nombre(s), primer apellido, segundo apellido, según corresponda, denominación o razón social del contribuyente, inscrito en el RFC, del receptor del comprobante. |
    /// | `DomicilioFiscalReceptor` | requerido | `xs:string`; longitud 5; patrón `[0-9]{5}` | Atributo requerido para registrar el código postal del domicilio fiscal del receptor del comprobante. |
    /// | `ResidenciaFiscal` | opcional | `catCFDI:c_Pais` (catálogo) | Atributo condicional para registrar la clave del país de residencia para efectos fiscales del receptor del comprobante, cuando se trate de un extranjero, y que es conforme con la especificación ISO 3166-1 alpha-3. Es requerido cuando se incluya el complemento de comercio exterior o se registre el atributo NumRegIdTrib. |
    /// | `NumRegIdTrib` | opcional | `xs:string`; longitud de 1 a 40 | Atributo condicional para expresar el número de registro de identidad fiscal del receptor cuando sea residente en el extranjero. Es requerido cuando se incluya el complemento de comercio exterior. |
    /// | `RegimenFiscalReceptor` | requerido | `catCFDI:c_RegimenFiscal` (catálogo) | Atributo requerido para incorporar la clave del régimen fiscal del contribuyente receptor al que aplicará el efecto fiscal de este comprobante. |
    /// | `UsoCFDI` | requerido | `catCFDI:c_UsoCFDI` (catálogo) | Atributo requerido para expresar la clave del uso que dará a esta factura el receptor del CFDI. |
    pub struct Receptor = "cfdi:Receptor";
    spec = RECEPTOR_SPEC, attributes = &RECEPTOR_ATTRIBUTES, children = &[];
}

static RECEPTOR_ATTRIBUTES: [AttributeSpec; 7] = [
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
        documentation: "Atributo requerido para registrar la Clave del Registro Federal de Contribuyentes correspondiente al contribuyente receptor del comprobante.",
    },
    AttributeSpec {
        name: "Nombre",
        required: true,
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
        documentation: "Atributo requerido para registrar el nombre(s), primer apellido, segundo apellido, según corresponda, denominación o razón social del contribuyente, inscrito en el RFC, del receptor del comprobante.",
    },
    AttributeSpec {
        name: "DomicilioFiscalReceptor",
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
        documentation: "Atributo requerido para registrar el código postal del domicilio fiscal del receptor del comprobante.",
    },
    AttributeSpec {
        name: "ResidenciaFiscal",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Pais"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar la clave del país de residencia para efectos fiscales del receptor del comprobante, cuando se trate de un extranjero, y que es conforme con la especificación ISO 3166-1 alpha-3. Es requerido cuando se incluya el complemento de comercio exterior o se registre el atributo NumRegIdTrib.",
    },
    AttributeSpec {
        name: "NumRegIdTrib",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(40),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el número de registro de identidad fiscal del receptor cuando sea residente en el extranjero. Es requerido cuando se incluya el complemento de comercio exterior.",
    },
    AttributeSpec {
        name: "RegimenFiscalReceptor",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_RegimenFiscal"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para incorporar la clave del régimen fiscal del contribuyente receptor al que aplicará el efecto fiscal de este comprobante.",
    },
    AttributeSpec {
        name: "UsoCFDI",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_UsoCFDI"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave del uso que dará a esta factura el receptor del CFDI.",
    },
];

static RECEPTOR_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:Receptor",
    namespace: NAMESPACE,
    rust_type: "Receptor",
    documentation: "Nodo requerido para precisar la información del contribuyente receptor del comprobante.",
    attributes: &RECEPTOR_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Receptor>,
};

define_element! {
    /// Nodo `cfdi:Conceptos` (CFDI 4.0).
    ///
    /// Nodo requerido para listar los conceptos cubiertos por el comprobante.
    ///
    /// Se usa dentro de: [`Comprobante`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cfdi:Concepto` | 1 o más | [`Concepto`] |
    pub struct Conceptos = "cfdi:Conceptos";
    order = [
        "cfdi:Concepto",
    ];
    spec = CONCEPTOS_SPEC, attributes = &[], children = &CONCEPTOS_CHILDREN;
}

impl Conceptos {
    /// Agrega un nuevo nodo hijo `cfdi:Concepto` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para registrar la información detallada de un bien o servicio amparado en el comprobante.
    pub fn add_concepto(&mut self, attributes: impl IntoAttributes) -> &mut Concepto {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cfdi:Concepto`, uno por cada conjunto de atributos.
    pub fn multi_concepto<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_concepto(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cfdi:Concepto`.
    pub fn iter_concepto(&self) -> impl Iterator<Item = &Concepto> {
        self.node().elements::<Concepto>()
    }
}

static CONCEPTOS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "cfdi:Concepto",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &CONCEPTO_SPEC,
}];

static CONCEPTOS_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:Conceptos",
    namespace: NAMESPACE,
    rust_type: "Conceptos",
    documentation: "Nodo requerido para listar los conceptos cubiertos por el comprobante.",
    attributes: &[],
    children: &CONCEPTOS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Conceptos>,
};

define_element! {
    /// Nodo `cfdi:Impuestos` (CFDI 4.0).
    ///
    /// Nodo condicional para expresar el resumen de los impuestos aplicables.
    ///
    /// Se usa dentro de: [`Comprobante`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TotalImpuestosRetenidos` | opcional | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo condicional para expresar el total de los impuestos retenidos que se desprenden de los conceptos expresados en el comprobante fiscal digital por Internet. No se permiten valores negativos. Es requerido cuando en los conceptos se registren impuestos retenidos. |
    /// | `TotalImpuestosTrasladados` | opcional | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo condicional para expresar el total de los impuestos trasladados que se desprenden de los conceptos expresados en el comprobante fiscal digital por Internet. No se permiten valores negativos. Es requerido cuando en los conceptos se registren impuestos trasladados. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cfdi:Retenciones` | opcional | [`Retenciones`] |
    /// | `cfdi:Traslados` | opcional | [`Traslados`] |
    pub struct Impuestos = "cfdi:Impuestos";
    order = [
        "cfdi:Retenciones",
        "cfdi:Traslados",
    ];
    spec = IMPUESTOS_SPEC, attributes = &IMPUESTOS_ATTRIBUTES, children = &IMPUESTOS_CHILDREN;
}

impl Impuestos {
    /// Nodo hijo `cfdi:Retenciones` (opcional), si existe.
    ///
    /// Nodo condicional para capturar los impuestos retenidos aplicables.
    pub fn retenciones(&self) -> Option<&Retenciones> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cfdi:Retenciones`, creándolo si no existe.
    pub fn retenciones_mut(&mut self) -> &mut Retenciones {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cfdi:Retenciones`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para capturar los impuestos retenidos aplicables.
    pub fn add_retenciones(&mut self, attributes: impl IntoAttributes) -> &mut Retenciones {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `cfdi:Traslados` (opcional), si existe.
    ///
    /// Nodo condicional para capturar los impuestos trasladados aplicables.
    pub fn traslados(&self) -> Option<&Traslados> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cfdi:Traslados`, creándolo si no existe.
    pub fn traslados_mut(&mut self) -> &mut Traslados {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cfdi:Traslados`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para capturar los impuestos trasladados aplicables.
    pub fn add_traslados(&mut self, attributes: impl IntoAttributes) -> &mut Traslados {
        ElementChildren::single_child_with(self, attributes)
    }
}

static IMPUESTOS_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "TotalImpuestosRetenidos",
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
        documentation: "Atributo condicional para expresar el total de los impuestos retenidos que se desprenden de los conceptos expresados en el comprobante fiscal digital por Internet. No se permiten valores negativos. Es requerido cuando en los conceptos se registren impuestos retenidos.",
    },
    AttributeSpec {
        name: "TotalImpuestosTrasladados",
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
        documentation: "Atributo condicional para expresar el total de los impuestos trasladados que se desprenden de los conceptos expresados en el comprobante fiscal digital por Internet. No se permiten valores negativos. Es requerido cuando en los conceptos se registren impuestos trasladados.",
    },
];

static IMPUESTOS_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "cfdi:Retenciones",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &RETENCIONES_SPEC,
    },
    ChildSpec {
        name: "cfdi:Traslados",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &TRASLADOS_SPEC,
    },
];

static IMPUESTOS_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:Impuestos",
    namespace: NAMESPACE,
    rust_type: "Impuestos",
    documentation: "Nodo condicional para expresar el resumen de los impuestos aplicables.",
    attributes: &IMPUESTOS_ATTRIBUTES,
    children: &IMPUESTOS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Impuestos>,
};

define_element! {
    /// Nodo `cfdi:Complemento` (CFDI 4.0).
    ///
    /// Nodo opcional donde se incluye el complemento Timbre Fiscal Digital de manera obligatoria y los nodos complementarios determinados por el SAT, de acuerdo con las disposiciones particulares para un sector o actividad específica.
    ///
    /// Se usa dentro de: [`Comprobante`].
    ///
    /// # Nodos hijos
    ///
    ///
    /// Puede contener cualquier elemento (`xs:any`), por ejemplo un complemento; agrégalo con `add_element`.
    pub struct Complemento = "cfdi:Complemento";
    spec = COMPLEMENTO_SPEC, attributes = &[], children = &[];
}

static COMPLEMENTO_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:Complemento",
    namespace: NAMESPACE,
    rust_type: "Complemento",
    documentation: "Nodo opcional donde se incluye el complemento Timbre Fiscal Digital de manera obligatoria y los nodos complementarios determinados por el SAT, de acuerdo con las disposiciones particulares para un sector o actividad específica.",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: true,
    text: None,
    create: crate::elements::new_node::<Complemento>,
};

define_element! {
    /// Nodo `cfdi:Addenda` (CFDI 4.0).
    ///
    /// Nodo opcional para recibir las extensiones al presente formato que sean de utilidad al contribuyente. Para las reglas de uso del mismo, referirse al formato origen.
    ///
    /// Se usa dentro de: [`Comprobante`].
    ///
    /// # Nodos hijos
    ///
    ///
    /// Puede contener cualquier elemento (`xs:any`), por ejemplo un complemento; agrégalo con `add_element`.
    pub struct Addenda = "cfdi:Addenda";
    spec = ADDENDA_SPEC, attributes = &[], children = &[];
}

static ADDENDA_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:Addenda",
    namespace: NAMESPACE,
    rust_type: "Addenda",
    documentation: "Nodo opcional para recibir las extensiones al presente formato que sean de utilidad al contribuyente. Para las reglas de uso del mismo, referirse al formato origen.",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: true,
    text: None,
    create: crate::elements::new_node::<Addenda>,
};

define_element! {
    /// Nodo `cfdi:CfdiRelacionado` (CFDI 4.0).
    ///
    /// Nodo requerido para precisar la información de los comprobantes relacionados.
    ///
    /// Se usa dentro de: [`CfdiRelacionados`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `UUID` | requerido | `xs:string`; longitud 36; patrón `[a-f0-9A-F]{8}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{12}` | Atributo requerido para registrar el folio fiscal (UUID) de un CFDI relacionado con el presente comprobante, por ejemplo: Si el CFDI relacionado es un comprobante de traslado que sirve para registrar el movimiento de la mercancía. Si este comprobante se usa como nota de crédito o nota de débito del comprobante relacionado. Si este comprobante es una devolución sobre el comprobante relacionado. Si éste sustituye a una factura cancelada. |
    pub struct CfdiRelacionado = "cfdi:CfdiRelacionado";
    spec = CFDI_RELACIONADO_SPEC, attributes = &CFDI_RELACIONADO_ATTRIBUTES, children = &[];
}

static CFDI_RELACIONADO_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "UUID",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:string",
        patterns: &["[a-f0-9A-F]{8}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{12}"],
        length: Some(36),
        white_space: Some("collapse"),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo requerido para registrar el folio fiscal (UUID) de un CFDI relacionado con el presente comprobante, por ejemplo: Si el CFDI relacionado es un comprobante de traslado que sirve para registrar el movimiento de la mercancía. Si este comprobante se usa como nota de crédito o nota de débito del comprobante relacionado. Si este comprobante es una devolución sobre el comprobante relacionado. Si éste sustituye a una factura cancelada.",
}];

static CFDI_RELACIONADO_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:CfdiRelacionado",
    namespace: NAMESPACE,
    rust_type: "CfdiRelacionado",
    documentation: "Nodo requerido para precisar la información de los comprobantes relacionados.",
    attributes: &CFDI_RELACIONADO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<CfdiRelacionado>,
};

define_element! {
    /// Nodo `cfdi:Concepto` (CFDI 4.0).
    ///
    /// Nodo requerido para registrar la información detallada de un bien o servicio amparado en el comprobante.
    ///
    /// Se usa dentro de: [`Conceptos`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `ClaveProdServ` | requerido | `catCFDI:c_ClaveProdServ` (catálogo) | Atributo requerido para expresar la clave del producto o del servicio amparado por el presente concepto. Es requerido y deben utilizar las claves del catálogo de productos y servicios, cuando los conceptos que registren por sus actividades correspondan con dichos conceptos. |
    /// | `NoIdentificacion` | opcional | `xs:string`; longitud de 1 a 100; patrón `[^\|]{1,100}` | Atributo opcional para expresar el número de parte, identificador del producto o del servicio, la clave de producto o servicio, SKU o equivalente, propia de la operación del emisor, amparado por el presente concepto. Opcionalmente se puede utilizar claves del estándar GTIN. |
    /// | `Cantidad` | requerido | `xs:decimal`; hasta 6 decimales; mínimo `0.000001` | Atributo requerido para precisar la cantidad de bienes o servicios del tipo particular definido por el presente concepto. |
    /// | `ClaveUnidad` | requerido | `catCFDI:c_ClaveUnidad` (catálogo) | Atributo requerido para precisar la clave de unidad de medida estandarizada aplicable para la cantidad expresada en el concepto. La unidad debe corresponder con la descripción del concepto. |
    /// | `Unidad` | opcional | `xs:string`; longitud de 1 a 20; patrón `[^\|]{1,20}` | Atributo opcional para precisar la unidad de medida propia de la operación del emisor, aplicable para la cantidad expresada en el concepto. La unidad debe corresponder con la descripción del concepto. |
    /// | `Descripcion` | requerido | `xs:string`; longitud de 1 a 1000; patrón `[^\|]{1,1000}` | Atributo requerido para precisar la descripción del bien o servicio cubierto por el presente concepto. |
    /// | `ValorUnitario` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para precisar el valor o precio unitario del bien o servicio cubierto por el presente concepto. |
    /// | `Importe` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para precisar el importe total de los bienes o servicios del presente concepto. Debe ser equivalente al resultado de multiplicar la cantidad por el valor unitario expresado en el concepto. No se permiten valores negativos. |
    /// | `Descuento` | opcional | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo opcional para representar el importe de los descuentos aplicables al concepto. No se permiten valores negativos. |
    /// | `ObjetoImp` | requerido | `catCFDI:c_ObjetoImp` (catálogo) | Atributo requerido para expresar si la operación comercial es objeto o no de impuesto. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cfdi:Impuestos` | opcional | [`ConceptoImpuestos`] |
    /// | `cfdi:ACuentaTerceros` | opcional | [`ACuentaTerceros`] |
    /// | `cfdi:InformacionAduanera` | 0 o más | [`InformacionAduanera`] |
    /// | `cfdi:CuentaPredial` | 0 o más | [`CuentaPredial`] |
    /// | `cfdi:ComplementoConcepto` | opcional | [`ComplementoConcepto`] |
    /// | `cfdi:Parte` | 0 o más | [`Parte`] |
    pub struct Concepto = "cfdi:Concepto";
    order = [
        "cfdi:Impuestos",
        "cfdi:ACuentaTerceros",
        "cfdi:InformacionAduanera",
        "cfdi:CuentaPredial",
        "cfdi:ComplementoConcepto",
        "cfdi:Parte",
    ];
    spec = CONCEPTO_SPEC, attributes = &CONCEPTO_ATTRIBUTES, children = &CONCEPTO_CHILDREN;
}

impl Concepto {
    /// Nodo hijo `cfdi:Impuestos` (opcional), si existe.
    ///
    /// Nodo condicional para capturar los impuestos aplicables al presente concepto.
    pub fn impuestos(&self) -> Option<&ConceptoImpuestos> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cfdi:Impuestos`, creándolo si no existe.
    pub fn impuestos_mut(&mut self) -> &mut ConceptoImpuestos {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cfdi:Impuestos`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para capturar los impuestos aplicables al presente concepto.
    pub fn add_impuestos(&mut self, attributes: impl IntoAttributes) -> &mut ConceptoImpuestos {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `cfdi:ACuentaTerceros` (opcional), si existe.
    ///
    /// Nodo opcional para registrar información del contribuyente Tercero, a cuenta del que se realiza la operación.
    pub fn a_cuenta_terceros(&self) -> Option<&ACuentaTerceros> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cfdi:ACuentaTerceros`, creándolo si no existe.
    pub fn a_cuenta_terceros_mut(&mut self) -> &mut ACuentaTerceros {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cfdi:ACuentaTerceros`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para registrar información del contribuyente Tercero, a cuenta del que se realiza la operación.
    pub fn add_a_cuenta_terceros(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut ACuentaTerceros {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Agrega un nuevo nodo hijo `cfdi:InformacionAduanera` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para introducir la información aduanera aplicable cuando se trate de ventas de primera mano de mercancías importadas o se trate de operaciones de comercio exterior con bienes o servicios.
    pub fn add_informacion_aduanera(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut InformacionAduanera {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cfdi:InformacionAduanera`, uno por cada conjunto de atributos.
    pub fn multi_informacion_aduanera<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_informacion_aduanera(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cfdi:InformacionAduanera`.
    pub fn iter_informacion_aduanera(&self) -> impl Iterator<Item = &InformacionAduanera> {
        self.node().elements::<InformacionAduanera>()
    }

    /// Agrega un nuevo nodo hijo `cfdi:CuentaPredial` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para asentar el número de cuenta predial con el que fue registrado el inmueble, en el sistema catastral de la entidad federativa de que trate, o bien para incorporar los datos de identificación del certificado de participación inmobiliaria no amortizable.
    pub fn add_cuenta_predial(&mut self, attributes: impl IntoAttributes) -> &mut CuentaPredial {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cfdi:CuentaPredial`, uno por cada conjunto de atributos.
    pub fn multi_cuenta_predial<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_cuenta_predial(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cfdi:CuentaPredial`.
    pub fn iter_cuenta_predial(&self) -> impl Iterator<Item = &CuentaPredial> {
        self.node().elements::<CuentaPredial>()
    }

    /// Nodo hijo `cfdi:ComplementoConcepto` (opcional), si existe.
    ///
    /// Nodo opcional donde se incluyen los nodos complementarios de extensión al concepto definidos por el SAT, de acuerdo con las disposiciones particulares para un sector o actividad específica.
    pub fn complemento_concepto(&self) -> Option<&ComplementoConcepto> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cfdi:ComplementoConcepto`, creándolo si no existe.
    pub fn complemento_concepto_mut(&mut self) -> &mut ComplementoConcepto {
        ElementChildren::child_mut(self)
    }

    /// Agrega un elemento (por ejemplo un complemento) dentro de `cfdi:ComplementoConcepto`, creándolo si no existe,
    /// y devuelve una referencia mutable al elemento agregado.
    ///
    /// Nodo opcional donde se incluyen los nodos complementarios de extensión al concepto definidos por el SAT, de acuerdo con las disposiciones particulares para un sector o actividad específica.
    pub fn add_complemento_concepto<E: NodeWrapper>(&mut self, element: E) -> &mut E {
        self.complemento_concepto_mut()
            .node_mut()
            .add_element(element)
    }

    /// Agrega un nuevo nodo hijo `cfdi:Parte` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para expresar las partes o componentes que integran la totalidad del concepto expresado en el comprobante fiscal digital por Internet.
    pub fn add_parte(&mut self, attributes: impl IntoAttributes) -> &mut Parte {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cfdi:Parte`, uno por cada conjunto de atributos.
    pub fn multi_parte<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_parte(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cfdi:Parte`.
    pub fn iter_parte(&self) -> impl Iterator<Item = &Parte> {
        self.node().elements::<Parte>()
    }
}

static CONCEPTO_ATTRIBUTES: [AttributeSpec; 10] = [
    AttributeSpec {
        name: "ClaveProdServ",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_ClaveProdServ"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave del producto o del servicio amparado por el presente concepto. Es requerido y deben utilizar las claves del catálogo de productos y servicios, cuando los conceptos que registren por sus actividades correspondan con dichos conceptos.",
    },
    AttributeSpec {
        name: "NoIdentificacion",
        required: false,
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
        documentation: "Atributo opcional para expresar el número de parte, identificador del producto o del servicio, la clave de producto o servicio, SKU o equivalente, propia de la operación del emisor, amparado por el presente concepto. Opcionalmente se puede utilizar claves del estándar GTIN.",
    },
    AttributeSpec {
        name: "Cantidad",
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
        documentation: "Atributo requerido para precisar la cantidad de bienes o servicios del tipo particular definido por el presente concepto.",
    },
    AttributeSpec {
        name: "ClaveUnidad",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_ClaveUnidad"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para precisar la clave de unidad de medida estandarizada aplicable para la cantidad expresada en el concepto. La unidad debe corresponder con la descripción del concepto.",
    },
    AttributeSpec {
        name: "Unidad",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,20}"],
            min_length: Some(1),
            max_length: Some(20),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para precisar la unidad de medida propia de la operación del emisor, aplicable para la cantidad expresada en el concepto. La unidad debe corresponder con la descripción del concepto.",
    },
    AttributeSpec {
        name: "Descripcion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,1000}"],
            min_length: Some(1),
            max_length: Some(1000),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para precisar la descripción del bien o servicio cubierto por el presente concepto.",
    },
    AttributeSpec {
        name: "ValorUnitario",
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
        documentation: "Atributo requerido para precisar el valor o precio unitario del bien o servicio cubierto por el presente concepto.",
    },
    AttributeSpec {
        name: "Importe",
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
        documentation: "Atributo requerido para precisar el importe total de los bienes o servicios del presente concepto. Debe ser equivalente al resultado de multiplicar la cantidad por el valor unitario expresado en el concepto. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "Descuento",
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
        documentation: "Atributo opcional para representar el importe de los descuentos aplicables al concepto. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "ObjetoImp",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_ObjetoImp"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar si la operación comercial es objeto o no de impuesto.",
    },
];

static CONCEPTO_CHILDREN: [ChildSpec; 6] = [
    ChildSpec {
        name: "cfdi:Impuestos",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &CONCEPTO_IMPUESTOS_SPEC,
    },
    ChildSpec {
        name: "cfdi:ACuentaTerceros",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &A_CUENTA_TERCEROS_SPEC,
    },
    ChildSpec {
        name: "cfdi:InformacionAduanera",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &INFORMACION_ADUANERA_SPEC,
    },
    ChildSpec {
        name: "cfdi:CuentaPredial",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &CUENTA_PREDIAL_SPEC,
    },
    ChildSpec {
        name: "cfdi:ComplementoConcepto",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &COMPLEMENTO_CONCEPTO_SPEC,
    },
    ChildSpec {
        name: "cfdi:Parte",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &PARTE_SPEC,
    },
];

static CONCEPTO_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:Concepto",
    namespace: NAMESPACE,
    rust_type: "Concepto",
    documentation: "Nodo requerido para registrar la información detallada de un bien o servicio amparado en el comprobante.",
    attributes: &CONCEPTO_ATTRIBUTES,
    children: &CONCEPTO_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Concepto>,
};

define_element! {
    /// Nodo `cfdi:Retenciones` (CFDI 4.0).
    ///
    /// Nodo condicional para capturar los impuestos retenidos aplicables. Es requerido cuando en los conceptos se registre algún impuesto retenido.
    ///
    /// Se usa dentro de: [`Impuestos`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cfdi:Retencion` | 1 o más | [`Retencion`] |
    pub struct Retenciones = "cfdi:Retenciones";
    order = [
        "cfdi:Retencion",
    ];
    spec = RETENCIONES_SPEC, attributes = &[], children = &RETENCIONES_CHILDREN;
}

impl Retenciones {
    /// Agrega un nuevo nodo hijo `cfdi:Retencion` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para la información detallada de una retención de impuesto específico.
    pub fn add_retencion(&mut self, attributes: impl IntoAttributes) -> &mut Retencion {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cfdi:Retencion`, uno por cada conjunto de atributos.
    pub fn multi_retencion<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_retencion(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cfdi:Retencion`.
    pub fn iter_retencion(&self) -> impl Iterator<Item = &Retencion> {
        self.node().elements::<Retencion>()
    }
}

static RETENCIONES_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "cfdi:Retencion",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &RETENCION_SPEC,
}];

static RETENCIONES_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:Retenciones",
    namespace: NAMESPACE,
    rust_type: "Retenciones",
    documentation: "Nodo condicional para capturar los impuestos retenidos aplicables. Es requerido cuando en los conceptos se registre algún impuesto retenido.",
    attributes: &[],
    children: &RETENCIONES_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Retenciones>,
};

define_element! {
    /// Nodo `cfdi:Traslados` (CFDI 4.0).
    ///
    /// Nodo condicional para capturar los impuestos trasladados aplicables. Es requerido cuando en los conceptos se registre un impuesto trasladado.
    ///
    /// Se usa dentro de: [`Impuestos`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cfdi:Traslado` | 1 o más | [`Traslado`] |
    pub struct Traslados = "cfdi:Traslados";
    order = [
        "cfdi:Traslado",
    ];
    spec = TRASLADOS_SPEC, attributes = &[], children = &TRASLADOS_CHILDREN;
}

impl Traslados {
    /// Agrega un nuevo nodo hijo `cfdi:Traslado` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para la información detallada de un traslado de impuesto específico.
    pub fn add_traslado(&mut self, attributes: impl IntoAttributes) -> &mut Traslado {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cfdi:Traslado`, uno por cada conjunto de atributos.
    pub fn multi_traslado<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_traslado(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cfdi:Traslado`.
    pub fn iter_traslado(&self) -> impl Iterator<Item = &Traslado> {
        self.node().elements::<Traslado>()
    }
}

static TRASLADOS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "cfdi:Traslado",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &TRASLADO_SPEC,
}];

static TRASLADOS_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:Traslados",
    namespace: NAMESPACE,
    rust_type: "Traslados",
    documentation: "Nodo condicional para capturar los impuestos trasladados aplicables. Es requerido cuando en los conceptos se registre un impuesto trasladado.",
    attributes: &[],
    children: &TRASLADOS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Traslados>,
};

define_element! {
    /// Nodo `cfdi:Impuestos` (CFDI 4.0).
    ///
    /// Nodo condicional para capturar los impuestos aplicables al presente concepto.
    ///
    /// Se usa dentro de: [`Concepto`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cfdi:Traslados` | opcional | [`ConceptoTraslados`] |
    /// | `cfdi:Retenciones` | opcional | [`ConceptoRetenciones`] |
    pub struct ConceptoImpuestos = "cfdi:Impuestos";
    order = [
        "cfdi:Traslados",
        "cfdi:Retenciones",
    ];
    spec = CONCEPTO_IMPUESTOS_SPEC, attributes = &[], children = &CONCEPTO_IMPUESTOS_CHILDREN;
}

impl ConceptoImpuestos {
    /// Nodo hijo `cfdi:Traslados` (opcional), si existe.
    ///
    /// Nodo opcional para asentar los impuestos trasladados aplicables al presente concepto.
    pub fn traslados(&self) -> Option<&ConceptoTraslados> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cfdi:Traslados`, creándolo si no existe.
    pub fn traslados_mut(&mut self) -> &mut ConceptoTraslados {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cfdi:Traslados`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para asentar los impuestos trasladados aplicables al presente concepto.
    pub fn add_traslados(&mut self, attributes: impl IntoAttributes) -> &mut ConceptoTraslados {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `cfdi:Retenciones` (opcional), si existe.
    ///
    /// Nodo opcional para asentar los impuestos retenidos aplicables al presente concepto.
    pub fn retenciones(&self) -> Option<&ConceptoRetenciones> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cfdi:Retenciones`, creándolo si no existe.
    pub fn retenciones_mut(&mut self) -> &mut ConceptoRetenciones {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cfdi:Retenciones`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para asentar los impuestos retenidos aplicables al presente concepto.
    pub fn add_retenciones(&mut self, attributes: impl IntoAttributes) -> &mut ConceptoRetenciones {
        ElementChildren::single_child_with(self, attributes)
    }
}

static CONCEPTO_IMPUESTOS_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "cfdi:Traslados",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &CONCEPTO_TRASLADOS_SPEC,
    },
    ChildSpec {
        name: "cfdi:Retenciones",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &CONCEPTO_RETENCIONES_SPEC,
    },
];

static CONCEPTO_IMPUESTOS_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:Impuestos",
    namespace: NAMESPACE,
    rust_type: "ConceptoImpuestos",
    documentation: "Nodo condicional para capturar los impuestos aplicables al presente concepto.",
    attributes: &[],
    children: &CONCEPTO_IMPUESTOS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ConceptoImpuestos>,
};

define_element! {
    /// Nodo `cfdi:ACuentaTerceros` (CFDI 4.0).
    ///
    /// Nodo opcional para registrar información del contribuyente Tercero, a cuenta del que se realiza la operación.
    ///
    /// Se usa dentro de: [`Concepto`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `RfcACuentaTerceros` | requerido | `tdCFDI:t_RFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z&Ñ]{3,4}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[A-Z0-9]{2}[0-9A]` | Atributo requerido para registrar la Clave del Registro Federal de Contribuyentes del contribuyente Tercero, a cuenta del que se realiza la operación. |
    /// | `NombreACuentaTerceros` | requerido | `xs:string`; longitud de 1 a 300; patrón `[^\|]{1,300}` | Atributo requerido para registrar el nombre, denominación o razón social del contribuyente Tercero correspondiente con el Rfc, a cuenta del que se realiza la operación. |
    /// | `RegimenFiscalACuentaTerceros` | requerido | `catCFDI:c_RegimenFiscal` (catálogo) | Atributo requerido para incorporar la clave del régimen del contribuyente Tercero, a cuenta del que se realiza la operación. |
    /// | `DomicilioFiscalACuentaTerceros` | requerido | `xs:string`; longitud 5; patrón `[0-9]{5}` | Atributo requerido para incorporar el código postal del domicilio fiscal del Tercero, a cuenta del que se realiza la operación. |
    pub struct ACuentaTerceros = "cfdi:ACuentaTerceros";
    spec = A_CUENTA_TERCEROS_SPEC, attributes = &A_CUENTA_TERCEROS_ATTRIBUTES, children = &[];
}

static A_CUENTA_TERCEROS_ATTRIBUTES: [AttributeSpec; 4] = [
    AttributeSpec {
        name: "RfcACuentaTerceros",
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
        documentation: "Atributo requerido para registrar la Clave del Registro Federal de Contribuyentes del contribuyente Tercero, a cuenta del que se realiza la operación.",
    },
    AttributeSpec {
        name: "NombreACuentaTerceros",
        required: true,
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
        documentation: "Atributo requerido para registrar el nombre, denominación o razón social del contribuyente Tercero correspondiente con el Rfc, a cuenta del que se realiza la operación.",
    },
    AttributeSpec {
        name: "RegimenFiscalACuentaTerceros",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_RegimenFiscal"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para incorporar la clave del régimen del contribuyente Tercero, a cuenta del que se realiza la operación.",
    },
    AttributeSpec {
        name: "DomicilioFiscalACuentaTerceros",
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
        documentation: "Atributo requerido para incorporar el código postal del domicilio fiscal del Tercero, a cuenta del que se realiza la operación.",
    },
];

static A_CUENTA_TERCEROS_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:ACuentaTerceros",
    namespace: NAMESPACE,
    rust_type: "ACuentaTerceros",
    documentation: "Nodo opcional para registrar información del contribuyente Tercero, a cuenta del que se realiza la operación.",
    attributes: &A_CUENTA_TERCEROS_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ACuentaTerceros>,
};

define_element! {
    /// Nodo `cfdi:InformacionAduanera` (CFDI 4.0).
    ///
    /// Nodo opcional para introducir la información aduanera aplicable cuando se trate de ventas de primera mano de mercancías importadas o se trate de operaciones de comercio exterior con bienes o servicios.
    ///
    /// Se usa dentro de: [`Concepto`], [`Parte`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `NumeroPedimento` | requerido | `xs:string`; longitud 21; patrón `[0-9]{2}  [0-9]{2}  [0-9]{4}  [0-9]{7}` | Atributo requerido para expresar el número del pedimento que ampara la importación del bien que se expresa en el siguiente formato: últimos 2 dígitos del año de validación seguidos por dos espacios, 2 dígitos de la aduana de despacho seguidos por dos espacios, 4 dígitos del número de la patente seguidos por dos espacios, 1 dígito que corresponde al último dígito del año en curso, salvo que se trate de un pedimento consolidado iniciado en el año inmediato anterior o del pedimento original de una rectificación, seguido de 6 dígitos de la numeración progresiva por aduana. |
    pub struct InformacionAduanera = "cfdi:InformacionAduanera";
    spec = INFORMACION_ADUANERA_SPEC, attributes = &INFORMACION_ADUANERA_ATTRIBUTES, children = &[];
}

static INFORMACION_ADUANERA_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "NumeroPedimento",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:string",
        patterns: &["[0-9]{2}  [0-9]{2}  [0-9]{4}  [0-9]{7}"],
        length: Some(21),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo requerido para expresar el número del pedimento que ampara la importación del bien que se expresa en el siguiente formato: últimos 2 dígitos del año de validación seguidos por dos espacios, 2 dígitos de la aduana de despacho seguidos por dos espacios, 4 dígitos del número de la patente seguidos por dos espacios, 1 dígito que corresponde al último dígito del año en curso, salvo que se trate de un pedimento consolidado iniciado en el año inmediato anterior o del pedimento original de una rectificación, seguido de 6 dígitos de la numeración progresiva por aduana.",
}];

static INFORMACION_ADUANERA_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:InformacionAduanera",
    namespace: NAMESPACE,
    rust_type: "InformacionAduanera",
    documentation: "Nodo opcional para introducir la información aduanera aplicable cuando se trate de ventas de primera mano de mercancías importadas o se trate de operaciones de comercio exterior con bienes o servicios.",
    attributes: &INFORMACION_ADUANERA_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<InformacionAduanera>,
};

define_element! {
    /// Nodo `cfdi:CuentaPredial` (CFDI 4.0).
    ///
    /// Nodo opcional para asentar el número de cuenta predial con el que fue registrado el inmueble, en el sistema catastral de la entidad federativa de que trate, o bien para incorporar los datos de identificación del certificado de participación inmobiliaria no amortizable.
    ///
    /// Se usa dentro de: [`Concepto`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Numero` | requerido | `xs:string`; longitud de 1 a 150; patrón `[0-9a-zA-Z]{1,150}` | Atributo requerido para precisar el número de la cuenta predial del inmueble cubierto por el presente concepto, o bien para incorporar los datos de identificación del certificado de participación inmobiliaria no amortizable, tratándose de arrendamiento. |
    pub struct CuentaPredial = "cfdi:CuentaPredial";
    spec = CUENTA_PREDIAL_SPEC, attributes = &CUENTA_PREDIAL_ATTRIBUTES, children = &[];
}

static CUENTA_PREDIAL_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "Numero",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:string",
        patterns: &["[0-9a-zA-Z]{1,150}"],
        min_length: Some(1),
        max_length: Some(150),
        white_space: Some("collapse"),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo requerido para precisar el número de la cuenta predial del inmueble cubierto por el presente concepto, o bien para incorporar los datos de identificación del certificado de participación inmobiliaria no amortizable, tratándose de arrendamiento.",
}];

static CUENTA_PREDIAL_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:CuentaPredial",
    namespace: NAMESPACE,
    rust_type: "CuentaPredial",
    documentation: "Nodo opcional para asentar el número de cuenta predial con el que fue registrado el inmueble, en el sistema catastral de la entidad federativa de que trate, o bien para incorporar los datos de identificación del certificado de participación inmobiliaria no amortizable.",
    attributes: &CUENTA_PREDIAL_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<CuentaPredial>,
};

define_element! {
    /// Nodo `cfdi:ComplementoConcepto` (CFDI 4.0).
    ///
    /// Nodo opcional donde se incluyen los nodos complementarios de extensión al concepto definidos por el SAT, de acuerdo con las disposiciones particulares para un sector o actividad específica.
    ///
    /// Se usa dentro de: [`Concepto`].
    ///
    /// # Nodos hijos
    ///
    ///
    /// Puede contener cualquier elemento (`xs:any`), por ejemplo un complemento; agrégalo con `add_element`.
    pub struct ComplementoConcepto = "cfdi:ComplementoConcepto";
    spec = COMPLEMENTO_CONCEPTO_SPEC, attributes = &[], children = &[];
}

static COMPLEMENTO_CONCEPTO_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:ComplementoConcepto",
    namespace: NAMESPACE,
    rust_type: "ComplementoConcepto",
    documentation: "Nodo opcional donde se incluyen los nodos complementarios de extensión al concepto definidos por el SAT, de acuerdo con las disposiciones particulares para un sector o actividad específica.",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: true,
    text: None,
    create: crate::elements::new_node::<ComplementoConcepto>,
};

define_element! {
    /// Nodo `cfdi:Parte` (CFDI 4.0).
    ///
    /// Nodo opcional para expresar las partes o componentes que integran la totalidad del concepto expresado en el comprobante fiscal digital por Internet.
    ///
    /// Se usa dentro de: [`Concepto`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `ClaveProdServ` | requerido | `catCFDI:c_ClaveProdServ` (catálogo) | Atributo requerido para expresar la clave del producto o del servicio amparado por la presente parte. Es requerido y deben utilizar las claves del catálogo de productos y servicios, cuando los conceptos que registren por sus actividades correspondan con dichos conceptos. |
    /// | `NoIdentificacion` | opcional | `xs:string`; longitud de 1 a 100; patrón `[^\|]{1,100}` | Atributo opcional para expresar el número de serie, número de parte del bien o identificador del producto o del servicio amparado por la presente parte. Opcionalmente se puede utilizar claves del estándar GTIN. |
    /// | `Cantidad` | requerido | `xs:decimal`; hasta 6 decimales; mínimo `0.000001` | Atributo requerido para precisar la cantidad de bienes o servicios del tipo particular definido por la presente parte. |
    /// | `Unidad` | opcional | `xs:string`; longitud de 1 a 20; patrón `[^\|]{1,20}` | Atributo opcional para precisar la unidad de medida propia de la operación del emisor, aplicable para la cantidad expresada en la parte. La unidad debe corresponder con la descripción de la parte. |
    /// | `Descripcion` | requerido | `xs:string`; longitud de 1 a 1000; patrón `[^\|]{1,1000}` | Atributo requerido para precisar la descripción del bien o servicio cubierto por la presente parte. |
    /// | `ValorUnitario` | opcional | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo opcional para precisar el valor o precio unitario del bien o servicio cubierto por la presente parte. No se permiten valores negativos. |
    /// | `Importe` | opcional | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo opcional para precisar el importe total de los bienes o servicios de la presente parte. Debe ser equivalente al resultado de multiplicar la cantidad por el valor unitario expresado en la parte. No se permiten valores negativos. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cfdi:InformacionAduanera` | 0 o más | [`InformacionAduanera`] |
    pub struct Parte = "cfdi:Parte";
    order = [
        "cfdi:InformacionAduanera",
    ];
    spec = PARTE_SPEC, attributes = &PARTE_ATTRIBUTES, children = &PARTE_CHILDREN;
}

impl Parte {
    /// Agrega un nuevo nodo hijo `cfdi:InformacionAduanera` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para introducir la información aduanera aplicable cuando se trate de ventas de primera mano de mercancías importadas o se trate de operaciones de comercio exterior con bienes o servicios.
    pub fn add_informacion_aduanera(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut InformacionAduanera {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cfdi:InformacionAduanera`, uno por cada conjunto de atributos.
    pub fn multi_informacion_aduanera<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_informacion_aduanera(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cfdi:InformacionAduanera`.
    pub fn iter_informacion_aduanera(&self) -> impl Iterator<Item = &InformacionAduanera> {
        self.node().elements::<InformacionAduanera>()
    }
}

static PARTE_ATTRIBUTES: [AttributeSpec; 7] = [
    AttributeSpec {
        name: "ClaveProdServ",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_ClaveProdServ"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave del producto o del servicio amparado por la presente parte. Es requerido y deben utilizar las claves del catálogo de productos y servicios, cuando los conceptos que registren por sus actividades correspondan con dichos conceptos.",
    },
    AttributeSpec {
        name: "NoIdentificacion",
        required: false,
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
        documentation: "Atributo opcional para expresar el número de serie, número de parte del bien o identificador del producto o del servicio amparado por la presente parte. Opcionalmente se puede utilizar claves del estándar GTIN.",
    },
    AttributeSpec {
        name: "Cantidad",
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
        documentation: "Atributo requerido para precisar la cantidad de bienes o servicios del tipo particular definido por la presente parte.",
    },
    AttributeSpec {
        name: "Unidad",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,20}"],
            min_length: Some(1),
            max_length: Some(20),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para precisar la unidad de medida propia de la operación del emisor, aplicable para la cantidad expresada en la parte. La unidad debe corresponder con la descripción de la parte.",
    },
    AttributeSpec {
        name: "Descripcion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,1000}"],
            min_length: Some(1),
            max_length: Some(1000),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para precisar la descripción del bien o servicio cubierto por la presente parte.",
    },
    AttributeSpec {
        name: "ValorUnitario",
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
        documentation: "Atributo opcional para precisar el valor o precio unitario del bien o servicio cubierto por la presente parte. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "Importe",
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
        documentation: "Atributo opcional para precisar el importe total de los bienes o servicios de la presente parte. Debe ser equivalente al resultado de multiplicar la cantidad por el valor unitario expresado en la parte. No se permiten valores negativos.",
    },
];

static PARTE_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "cfdi:InformacionAduanera",
    min_occurs: 0,
    max_occurs: None,
    choice: None,
    element: &INFORMACION_ADUANERA_SPEC,
}];

static PARTE_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:Parte",
    namespace: NAMESPACE,
    rust_type: "Parte",
    documentation: "Nodo opcional para expresar las partes o componentes que integran la totalidad del concepto expresado en el comprobante fiscal digital por Internet.",
    attributes: &PARTE_ATTRIBUTES,
    children: &PARTE_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Parte>,
};

define_element! {
    /// Nodo `cfdi:Retencion` (CFDI 4.0).
    ///
    /// Nodo requerido para la información detallada de una retención de impuesto específico.
    ///
    /// Se usa dentro de: [`Retenciones`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Impuesto` | requerido | `catCFDI:c_Impuesto` (catálogo) | Atributo requerido para señalar la clave del tipo de impuesto retenido. |
    /// | `Importe` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para señalar el monto del impuesto retenido. No se permiten valores negativos. |
    pub struct Retencion = "cfdi:Retencion";
    spec = RETENCION_SPEC, attributes = &RETENCION_ATTRIBUTES, children = &[];
}

static RETENCION_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "Impuesto",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Impuesto"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar la clave del tipo de impuesto retenido.",
    },
    AttributeSpec {
        name: "Importe",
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
        documentation: "Atributo requerido para señalar el monto del impuesto retenido. No se permiten valores negativos.",
    },
];

static RETENCION_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:Retencion",
    namespace: NAMESPACE,
    rust_type: "Retencion",
    documentation: "Nodo requerido para la información detallada de una retención de impuesto específico.",
    attributes: &RETENCION_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Retencion>,
};

define_element! {
    /// Nodo `cfdi:Traslado` (CFDI 4.0).
    ///
    /// Nodo requerido para la información detallada de un traslado de impuesto específico.
    ///
    /// Se usa dentro de: [`Traslados`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Base` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para señalar la suma de los atributos Base de los conceptos del impuesto trasladado. No se permiten valores negativos. |
    /// | `Impuesto` | requerido | `catCFDI:c_Impuesto` (catálogo) | Atributo requerido para señalar la clave del tipo de impuesto trasladado. |
    /// | `TipoFactor` | requerido | `catCFDI:c_TipoFactor` (catálogo) | Atributo requerido para señalar la clave del tipo de factor que se aplica a la base del impuesto. |
    /// | `TasaOCuota` | opcional | `xs:decimal`; hasta 6 decimales; mínimo `0.000000` | Atributo condicional para señalar el valor de la tasa o cuota del impuesto que se traslada por los conceptos amparados en el comprobante. |
    /// | `Importe` | opcional | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo condicional para señalar la suma del importe del impuesto trasladado, agrupado por impuesto, TipoFactor y TasaOCuota. No se permiten valores negativos. |
    pub struct Traslado = "cfdi:Traslado";
    spec = TRASLADO_SPEC, attributes = &TRASLADO_ATTRIBUTES, children = &[];
}

static TRASLADO_ATTRIBUTES: [AttributeSpec; 5] = [
    AttributeSpec {
        name: "Base",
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
        documentation: "Atributo requerido para señalar la suma de los atributos Base de los conceptos del impuesto trasladado. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "Impuesto",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Impuesto"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar la clave del tipo de impuesto trasladado.",
    },
    AttributeSpec {
        name: "TipoFactor",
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
        name: "TasaOCuota",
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
        documentation: "Atributo condicional para señalar el valor de la tasa o cuota del impuesto que se traslada por los conceptos amparados en el comprobante.",
    },
    AttributeSpec {
        name: "Importe",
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
        documentation: "Atributo condicional para señalar la suma del importe del impuesto trasladado, agrupado por impuesto, TipoFactor y TasaOCuota. No se permiten valores negativos.",
    },
];

static TRASLADO_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:Traslado",
    namespace: NAMESPACE,
    rust_type: "Traslado",
    documentation: "Nodo requerido para la información detallada de un traslado de impuesto específico.",
    attributes: &TRASLADO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Traslado>,
};

define_element! {
    /// Nodo `cfdi:Traslados` (CFDI 4.0).
    ///
    /// Nodo opcional para asentar los impuestos trasladados aplicables al presente concepto.
    ///
    /// Se usa dentro de: [`ConceptoImpuestos`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cfdi:Traslado` | 1 o más | [`ConceptoTraslado`] |
    pub struct ConceptoTraslados = "cfdi:Traslados";
    order = [
        "cfdi:Traslado",
    ];
    spec = CONCEPTO_TRASLADOS_SPEC, attributes = &[], children = &CONCEPTO_TRASLADOS_CHILDREN;
}

impl ConceptoTraslados {
    /// Agrega un nuevo nodo hijo `cfdi:Traslado` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para asentar la información detallada de un traslado de impuestos aplicable al presente concepto.
    pub fn add_traslado(&mut self, attributes: impl IntoAttributes) -> &mut ConceptoTraslado {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cfdi:Traslado`, uno por cada conjunto de atributos.
    pub fn multi_traslado<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_traslado(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cfdi:Traslado`.
    pub fn iter_traslado(&self) -> impl Iterator<Item = &ConceptoTraslado> {
        self.node().elements::<ConceptoTraslado>()
    }
}

static CONCEPTO_TRASLADOS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "cfdi:Traslado",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &CONCEPTO_TRASLADO_SPEC,
}];

static CONCEPTO_TRASLADOS_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:Traslados",
    namespace: NAMESPACE,
    rust_type: "ConceptoTraslados",
    documentation: "Nodo opcional para asentar los impuestos trasladados aplicables al presente concepto.",
    attributes: &[],
    children: &CONCEPTO_TRASLADOS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ConceptoTraslados>,
};

define_element! {
    /// Nodo `cfdi:Retenciones` (CFDI 4.0).
    ///
    /// Nodo opcional para asentar los impuestos retenidos aplicables al presente concepto.
    ///
    /// Se usa dentro de: [`ConceptoImpuestos`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cfdi:Retencion` | 1 o más | [`ConceptoRetencion`] |
    pub struct ConceptoRetenciones = "cfdi:Retenciones";
    order = [
        "cfdi:Retencion",
    ];
    spec = CONCEPTO_RETENCIONES_SPEC, attributes = &[], children = &CONCEPTO_RETENCIONES_CHILDREN;
}

impl ConceptoRetenciones {
    /// Agrega un nuevo nodo hijo `cfdi:Retencion` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para asentar la información detallada de una retención de impuestos aplicable al presente concepto.
    pub fn add_retencion(&mut self, attributes: impl IntoAttributes) -> &mut ConceptoRetencion {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cfdi:Retencion`, uno por cada conjunto de atributos.
    pub fn multi_retencion<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_retencion(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cfdi:Retencion`.
    pub fn iter_retencion(&self) -> impl Iterator<Item = &ConceptoRetencion> {
        self.node().elements::<ConceptoRetencion>()
    }
}

static CONCEPTO_RETENCIONES_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "cfdi:Retencion",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &CONCEPTO_RETENCION_SPEC,
}];

static CONCEPTO_RETENCIONES_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:Retenciones",
    namespace: NAMESPACE,
    rust_type: "ConceptoRetenciones",
    documentation: "Nodo opcional para asentar los impuestos retenidos aplicables al presente concepto.",
    attributes: &[],
    children: &CONCEPTO_RETENCIONES_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ConceptoRetenciones>,
};

define_element! {
    /// Nodo `cfdi:Traslado` (CFDI 4.0).
    ///
    /// Nodo requerido para asentar la información detallada de un traslado de impuestos aplicable al presente concepto.
    ///
    /// Se usa dentro de: [`ConceptoTraslados`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Base` | requerido | `xs:decimal`; hasta 6 decimales; mínimo `0.000001` | Atributo requerido para señalar la base para el cálculo del impuesto, la determinación de la base se realiza de acuerdo con las disposiciones fiscales vigentes. No se permiten valores negativos. |
    /// | `Impuesto` | requerido | `catCFDI:c_Impuesto` (catálogo) | Atributo requerido para señalar la clave del tipo de impuesto trasladado aplicable al concepto. |
    /// | `TipoFactor` | requerido | `catCFDI:c_TipoFactor` (catálogo) | Atributo requerido para señalar la clave del tipo de factor que se aplica a la base del impuesto. |
    /// | `TasaOCuota` | opcional | `xs:decimal`; hasta 6 decimales; mínimo `0.000000` | Atributo condicional para señalar el valor de la tasa o cuota del impuesto que se traslada para el presente concepto. Es requerido cuando el atributo TipoFactor tenga una clave que corresponda a Tasa o Cuota. |
    /// | `Importe` | opcional | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo condicional para señalar el importe del impuesto trasladado que aplica al concepto. No se permiten valores negativos. Es requerido cuando TipoFactor sea Tasa o Cuota. |
    pub struct ConceptoTraslado = "cfdi:Traslado";
    spec = CONCEPTO_TRASLADO_SPEC, attributes = &CONCEPTO_TRASLADO_ATTRIBUTES, children = &[];
}

static CONCEPTO_TRASLADO_ATTRIBUTES: [AttributeSpec; 5] = [
    AttributeSpec {
        name: "Base",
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
        documentation: "Atributo requerido para señalar la base para el cálculo del impuesto, la determinación de la base se realiza de acuerdo con las disposiciones fiscales vigentes. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "Impuesto",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Impuesto"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar la clave del tipo de impuesto trasladado aplicable al concepto.",
    },
    AttributeSpec {
        name: "TipoFactor",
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
        name: "TasaOCuota",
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
        documentation: "Atributo condicional para señalar el valor de la tasa o cuota del impuesto que se traslada para el presente concepto. Es requerido cuando el atributo TipoFactor tenga una clave que corresponda a Tasa o Cuota.",
    },
    AttributeSpec {
        name: "Importe",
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
        documentation: "Atributo condicional para señalar el importe del impuesto trasladado que aplica al concepto. No se permiten valores negativos. Es requerido cuando TipoFactor sea Tasa o Cuota.",
    },
];

static CONCEPTO_TRASLADO_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:Traslado",
    namespace: NAMESPACE,
    rust_type: "ConceptoTraslado",
    documentation: "Nodo requerido para asentar la información detallada de un traslado de impuestos aplicable al presente concepto.",
    attributes: &CONCEPTO_TRASLADO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ConceptoTraslado>,
};

define_element! {
    /// Nodo `cfdi:Retencion` (CFDI 4.0).
    ///
    /// Nodo requerido para asentar la información detallada de una retención de impuestos aplicable al presente concepto.
    ///
    /// Se usa dentro de: [`ConceptoRetenciones`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Base` | requerido | `xs:decimal`; hasta 6 decimales; mínimo `0.000001` | Atributo requerido para señalar la base para el cálculo de la retención, la determinación de la base se realiza de acuerdo con las disposiciones fiscales vigentes. No se permiten valores negativos. |
    /// | `Impuesto` | requerido | `catCFDI:c_Impuesto` (catálogo) | Atributo requerido para señalar la clave del tipo de impuesto retenido aplicable al concepto. |
    /// | `TipoFactor` | requerido | `catCFDI:c_TipoFactor` (catálogo) | Atributo requerido para señalar la clave del tipo de factor que se aplica a la base del impuesto. |
    /// | `TasaOCuota` | requerido | `xs:decimal`; hasta 6 decimales; mínimo `0.000000` | Atributo requerido para señalar la tasa o cuota del impuesto que se retiene para el presente concepto. |
    /// | `Importe` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para señalar el importe del impuesto retenido que aplica al concepto. No se permiten valores negativos. |
    pub struct ConceptoRetencion = "cfdi:Retencion";
    spec = CONCEPTO_RETENCION_SPEC, attributes = &CONCEPTO_RETENCION_ATTRIBUTES, children = &[];
}

static CONCEPTO_RETENCION_ATTRIBUTES: [AttributeSpec; 5] = [
    AttributeSpec {
        name: "Base",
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
        documentation: "Atributo requerido para señalar la base para el cálculo de la retención, la determinación de la base se realiza de acuerdo con las disposiciones fiscales vigentes. No se permiten valores negativos.",
    },
    AttributeSpec {
        name: "Impuesto",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Impuesto"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar la clave del tipo de impuesto retenido aplicable al concepto.",
    },
    AttributeSpec {
        name: "TipoFactor",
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
        name: "TasaOCuota",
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
        documentation: "Atributo requerido para señalar la tasa o cuota del impuesto que se retiene para el presente concepto.",
    },
    AttributeSpec {
        name: "Importe",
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
        documentation: "Atributo requerido para señalar el importe del impuesto retenido que aplica al concepto. No se permiten valores negativos.",
    },
];

static CONCEPTO_RETENCION_SPEC: ElementSpec = ElementSpec {
    name: "cfdi:Retencion",
    namespace: NAMESPACE,
    rust_type: "ConceptoRetencion",
    documentation: "Nodo requerido para asentar la información detallada de una retención de impuestos aplicable al presente concepto.",
    attributes: &CONCEPTO_RETENCION_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ConceptoRetencion>,
};
