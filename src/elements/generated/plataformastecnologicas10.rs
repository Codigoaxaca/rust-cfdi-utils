// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Servicios de Plataformas Tecnológicas 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/esquemas/retencionpago/1/PlataformasTecnologicas10/ServiciosPlataformasTecnologicas10.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/esquemas/retencionpago/1/PlataformasTecnologicas10` |
//! | Prefijo | `plataformasTecnologicas` |
//! | Esquema XSD | <http://www.sat.gob.mx/esquemas/retencionpago/1/PlataformasTecnologicas10/ServiciosPlataformasTecnologicas10.xsd> |
//! | Uso | Complemento del comprobante de retenciones (`retenciones:Complemento`) |
//! | Elemento raíz | [`ServiciosPlataformasTecnologicas`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Servicios de Plataformas Tecnológicas 1.0.
pub const NAMESPACE: &str =
    "http://www.sat.gob.mx/esquemas/retencionpago/1/PlataformasTecnologicas10";
/// Prefijo canónico del SAT para Servicios de Plataformas Tecnológicas 1.0.
pub const PREFIX: &str = "plataformasTecnologicas";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/esquemas/retencionpago/1/PlataformasTecnologicas10/ServiciosPlataformasTecnologicas10.xsd";

/// Metadatos del esquema de Servicios de Plataformas Tecnológicas 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "plataformastecnologicas10",
    title: "Servicios de Plataformas Tecnológicas 1.0",
    kind: SchemaKind::ComplementoRetenciones,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&SERVICIOS_PLATAFORMAS_TECNOLOGICAS_SPEC],
};

define_element! {
    /// Nodo `plataformasTecnologicas:ServiciosPlataformasTecnologicas` (Servicios de Plataformas Tecnológicas 1.0).
    ///
    /// Complemento para expresar la información sobre la enajenación de bienes y los servicios prestados por personas físicas o personas morales que utilicen plataformas tecnológicas.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:plataformasTecnologicas="http://www.sat.gob.mx/esquemas/retencionpago/1/PlataformasTecnologicas10"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/esquemas/retencionpago/1/PlataformasTecnologicas10 http://www.sat.gob.mx/esquemas/retencionpago/1/PlataformasTecnologicas10/ServiciosPlataformasTecnologicas10.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:anySimpleType` | Atributo requerido con valor prefijado que indica la versión del complemento Servicios de Plataformas Tecnológicas. |
    /// | `Periodicidad` | requerido | `c_retenciones:c_Periodicidad` (catálogo) | Atributo requerido para especificar el periodo de retención. |
    /// | `NumServ` | requerido | `xs:integer`; mínimo `1` | Atributo requerido para expresar el número de operaciones celebradas por concepto de servicios o enajenación de bienes realizadas en el periodo. |
    /// | `MonTotServSIVA` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para expresar monto total de las operaciones realizadas en el periodo, sin incluir el monto del IVA; según corresponda. |
    /// | `TotalIVATrasladado` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para expresar el monto total del IVA trasladado por las operaciones realizadas en el periodo. |
    /// | `TotalIVARetenido` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para expresar el monto total del IVA retenido por las operaciones realizadas en el periodo. |
    /// | `TotalISRRetenido` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para expresar el monto total del ISR retenido por las operaciones realizadas en el periodo. |
    /// | `DifIVAEntregadoPrestServ` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para expresar la diferencia del IVA entregado al prestador del servicio o enajenante de bienes en el periodo. |
    /// | `MonTotalporUsoPlataforma` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para expresar el monto total cobrado al prestador del servicio o enajenante de bienes por el uso de la plataforma en el periodo. |
    /// | `MonTotalContribucionGubernamental` | opcional | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo condicional para expresar la suma de los atributos “ImpContrib“ del nodo hijo “ContribucionGubernamental” del periodo que corresponda. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `plataformasTecnologicas:Servicios` | requerido | [`Servicios`] |
    pub struct ServiciosPlataformasTecnologicas = "plataformasTecnologicas:ServiciosPlataformasTecnologicas";
    order = [
        "plataformasTecnologicas:Servicios",
    ];
    fixed = [
        ("xmlns:plataformasTecnologicas", "http://www.sat.gob.mx/esquemas/retencionpago/1/PlataformasTecnologicas10"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/esquemas/retencionpago/1/PlataformasTecnologicas10 http://www.sat.gob.mx/esquemas/retencionpago/1/PlataformasTecnologicas10/ServiciosPlataformasTecnologicas10.xsd"),
        ("Version", "1.0"),
    ];
    spec = SERVICIOS_PLATAFORMAS_TECNOLOGICAS_SPEC, attributes = &SERVICIOS_PLATAFORMAS_TECNOLOGICAS_ATTRIBUTES, children = &SERVICIOS_PLATAFORMAS_TECNOLOGICAS_CHILDREN;
}

impl ServiciosPlataformasTecnologicas {
    /// Nodo hijo `plataformasTecnologicas:Servicios` (requerido), si existe.
    ///
    /// Nodo requerido para detallar la información de operaciones celebradas por personas físicas o personas morales que utilicen plataformas tecnológicas.
    pub fn servicios(&self) -> Option<&Servicios> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `plataformasTecnologicas:Servicios`, creándolo si no existe.
    pub fn servicios_mut(&mut self) -> &mut Servicios {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `plataformasTecnologicas:Servicios`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para detallar la información de operaciones celebradas por personas físicas o personas morales que utilicen plataformas tecnológicas.
    pub fn add_servicios(&mut self, attributes: impl IntoAttributes) -> &mut Servicios {
        ElementChildren::single_child_with(self, attributes)
    }
}

static SERVICIOS_PLATAFORMAS_TECNOLOGICAS_ATTRIBUTES: [AttributeSpec; 10] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:anySimpleType",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido con valor prefijado que indica la versión del complemento Servicios de Plataformas Tecnológicas.",
    },
    AttributeSpec {
        name: "Periodicidad",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("c_retenciones:c_Periodicidad"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para especificar el periodo de retención.",
    },
    AttributeSpec {
        name: "NumServ",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:integer",
            min_inclusive: Some("1"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el número de operaciones celebradas por concepto de servicios o enajenación de bienes realizadas en el periodo.",
    },
    AttributeSpec {
        name: "MonTotServSIVA",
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
        documentation: "Atributo requerido para expresar monto total de las operaciones realizadas en el periodo, sin incluir el monto del IVA; según corresponda.",
    },
    AttributeSpec {
        name: "TotalIVATrasladado",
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
        documentation: "Atributo requerido para expresar el monto total del IVA trasladado por las operaciones realizadas en el periodo.",
    },
    AttributeSpec {
        name: "TotalIVARetenido",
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
        documentation: "Atributo requerido para expresar el monto total del IVA retenido por las operaciones realizadas en el periodo.",
    },
    AttributeSpec {
        name: "TotalISRRetenido",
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
        documentation: "Atributo requerido para expresar el monto total del ISR retenido por las operaciones realizadas en el periodo.",
    },
    AttributeSpec {
        name: "DifIVAEntregadoPrestServ",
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
        documentation: "Atributo requerido para expresar la diferencia del IVA entregado al prestador del servicio o enajenante de bienes en el periodo.",
    },
    AttributeSpec {
        name: "MonTotalporUsoPlataforma",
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
        documentation: "Atributo requerido para expresar el monto total cobrado al prestador del servicio o enajenante de bienes por el uso de la plataforma en el periodo.",
    },
    AttributeSpec {
        name: "MonTotalContribucionGubernamental",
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
        documentation: "Atributo condicional para expresar la suma de los atributos “ImpContrib“ del nodo hijo “ContribucionGubernamental” del periodo que corresponda.",
    },
];

static SERVICIOS_PLATAFORMAS_TECNOLOGICAS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "plataformasTecnologicas:Servicios",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &SERVICIOS_SPEC,
}];

static SERVICIOS_PLATAFORMAS_TECNOLOGICAS_SPEC: ElementSpec = ElementSpec {
    name: "plataformasTecnologicas:ServiciosPlataformasTecnologicas",
    namespace: NAMESPACE,
    rust_type: "ServiciosPlataformasTecnologicas",
    documentation: "Complemento para expresar la información sobre la enajenación de bienes y los servicios prestados por personas físicas o personas morales que utilicen plataformas tecnológicas.",
    attributes: &SERVICIOS_PLATAFORMAS_TECNOLOGICAS_ATTRIBUTES,
    children: &SERVICIOS_PLATAFORMAS_TECNOLOGICAS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ServiciosPlataformasTecnologicas>,
};

define_element! {
    /// Nodo `plataformasTecnologicas:Servicios` (Servicios de Plataformas Tecnológicas 1.0).
    ///
    /// Nodo requerido para detallar la información de operaciones celebradas por personas físicas o personas morales que utilicen plataformas tecnológicas.
    ///
    /// Se usa dentro de: [`ServiciosPlataformasTecnologicas`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `plataformasTecnologicas:DetallesDelServicio` | 1 o más | [`DetallesDelServicio`] |
    pub struct Servicios = "plataformasTecnologicas:Servicios";
    order = [
        "plataformasTecnologicas:DetallesDelServicio",
    ];
    spec = SERVICIOS_SPEC, attributes = &[], children = &SERVICIOS_CHILDREN;
}

impl Servicios {
    /// Agrega un nuevo nodo hijo `plataformasTecnologicas:DetallesDelServicio` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para detallar la información de la enajenación de bienes y los tipos de servicios realizadas por personas físicas o personas morales utilizando plataformas tecnológicas.
    pub fn add_detalles_del_servicio(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut DetallesDelServicio {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `plataformasTecnologicas:DetallesDelServicio`, uno por cada conjunto de atributos.
    pub fn multi_detalles_del_servicio<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_detalles_del_servicio(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `plataformasTecnologicas:DetallesDelServicio`.
    pub fn iter_detalles_del_servicio(&self) -> impl Iterator<Item = &DetallesDelServicio> {
        self.node().elements::<DetallesDelServicio>()
    }
}

static SERVICIOS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "plataformasTecnologicas:DetallesDelServicio",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &DETALLES_DEL_SERVICIO_SPEC,
}];

static SERVICIOS_SPEC: ElementSpec = ElementSpec {
    name: "plataformasTecnologicas:Servicios",
    namespace: NAMESPACE,
    rust_type: "Servicios",
    documentation: "Nodo requerido para detallar la información de operaciones celebradas por personas físicas o personas morales que utilicen plataformas tecnológicas.",
    attributes: &[],
    children: &SERVICIOS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Servicios>,
};

define_element! {
    /// Nodo `plataformasTecnologicas:DetallesDelServicio` (Servicios de Plataformas Tecnológicas 1.0).
    ///
    /// Nodo requerido para detallar la información de la enajenación de bienes y los tipos de servicios realizadas por personas físicas o personas morales utilizando plataformas tecnológicas.
    ///
    /// Se usa dentro de: [`Servicios`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `FormaPagoServ` | requerido | `CatPlataformasTecnologicas:c_FormaPagoServ` (catálogo) | Atributo requerido para expresar la clave de la forma de pago con la que se liquida el servicio prestado o la enajenación de bienes. |
    /// | `TipoDeServ` | requerido | `CatPlataformasTecnologicas:c_TipoDeServ` (catálogo) | Atributo requerido para expresar la clave del tipo de servicio prestado o la enajenación de bienes, según corresponda. |
    /// | `SubTipServ` | opcional | `CatPlataformasTecnologicas:c_SubTipoServ` (catálogo) | Atributo condicional para identificar el subtipo del servicio prestado. |
    /// | `RFCTerceroAutorizado` | opcional | `tdCFDI:t_RFC_PF` (`xs:string`); longitud mínima 13; patrón `[A-Z&Ñ]{4}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[A-Z0-9]{2}[0-9A]` | Atributo opcional para registrar el RFC del tercero autorizado como personal de apoyo, por quien está registrado en la plataforma tecnológica para prestar servicios o en su caso, enajenar bienes. |
    /// | `FechaServ` | requerido | `tdCFDI:t_Fecha` (`xs:date`); patrón `((19\|20)[0-9][0-9])-(0[1-9]\|1[0-2])-(0[1-9]\|[12][0-9]\|3[01])` | Atributo requerido para expresar la fecha en la que el cliente paga el servicio o el bien. |
    /// | `PrecioServSinIVA` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para expresar el precio del bien o servicio (sin incluir IVA). |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `plataformasTecnologicas:ImpuestosTrasladadosdelServicio` | opcional | [`ImpuestosTrasladadosdelServicio`] |
    /// | `plataformasTecnologicas:ContribucionGubernamental` | opcional | [`ContribucionGubernamental`] |
    /// | `plataformasTecnologicas:ComisionDelServicio` | opcional | [`ComisionDelServicio`] |
    pub struct DetallesDelServicio = "plataformasTecnologicas:DetallesDelServicio";
    order = [
        "plataformasTecnologicas:ImpuestosTrasladadosdelServicio",
        "plataformasTecnologicas:ContribucionGubernamental",
        "plataformasTecnologicas:ComisionDelServicio",
    ];
    spec = DETALLES_DEL_SERVICIO_SPEC, attributes = &DETALLES_DEL_SERVICIO_ATTRIBUTES, children = &DETALLES_DEL_SERVICIO_CHILDREN;
}

impl DetallesDelServicio {
    /// Nodo hijo `plataformasTecnologicas:ImpuestosTrasladadosdelServicio` (opcional), si existe.
    ///
    /// Nodo condicional para detallar la información de los impuestos trasladados respecto de las operaciones realizadas por personas físicas o personas morales utilizando plataformas tecnológicas.
    pub fn impuestos_trasladadosdel_servicio(&self) -> Option<&ImpuestosTrasladadosdelServicio> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `plataformasTecnologicas:ImpuestosTrasladadosdelServicio`, creándolo si no existe.
    pub fn impuestos_trasladadosdel_servicio_mut(
        &mut self,
    ) -> &mut ImpuestosTrasladadosdelServicio {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `plataformasTecnologicas:ImpuestosTrasladadosdelServicio`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para detallar la información de los impuestos trasladados respecto de las operaciones realizadas por personas físicas o personas morales utilizando plataformas tecnológicas.
    pub fn add_impuestos_trasladadosdel_servicio(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut ImpuestosTrasladadosdelServicio {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `plataformasTecnologicas:ContribucionGubernamental` (opcional), si existe.
    ///
    /// Nodo opcional para detallar la información de las contribuciones gubernamentales pagadas por los servicios realizados por personas físicas utilizando plataformas tecnológicas; por ejemplo, impuesto sobre hospedaje.
    pub fn contribucion_gubernamental(&self) -> Option<&ContribucionGubernamental> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `plataformasTecnologicas:ContribucionGubernamental`, creándolo si no existe.
    pub fn contribucion_gubernamental_mut(&mut self) -> &mut ContribucionGubernamental {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `plataformasTecnologicas:ContribucionGubernamental`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para detallar la información de las contribuciones gubernamentales pagadas por los servicios realizados por personas físicas utilizando plataformas tecnológicas; por ejemplo, impuesto sobre hospedaje.
    pub fn add_contribucion_gubernamental(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut ContribucionGubernamental {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `plataformasTecnologicas:ComisionDelServicio` (opcional), si existe.
    ///
    /// Nodo condicional para detallar la información de la comisión pagada por el uso de plataformas tecnológicas por cada servicio prestado o enajenación relacionado.
    pub fn comision_del_servicio(&self) -> Option<&ComisionDelServicio> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `plataformasTecnologicas:ComisionDelServicio`, creándolo si no existe.
    pub fn comision_del_servicio_mut(&mut self) -> &mut ComisionDelServicio {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `plataformasTecnologicas:ComisionDelServicio`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para detallar la información de la comisión pagada por el uso de plataformas tecnológicas por cada servicio prestado o enajenación relacionado.
    pub fn add_comision_del_servicio(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut ComisionDelServicio {
        ElementChildren::single_child_with(self, attributes)
    }
}

static DETALLES_DEL_SERVICIO_ATTRIBUTES: [AttributeSpec; 6] = [
    AttributeSpec {
        name: "FormaPagoServ",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("CatPlataformasTecnologicas:c_FormaPagoServ"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave de la forma de pago con la que se liquida el servicio prestado o la enajenación de bienes.",
    },
    AttributeSpec {
        name: "TipoDeServ",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("CatPlataformasTecnologicas:c_TipoDeServ"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave del tipo de servicio prestado o la enajenación de bienes, según corresponda.",
    },
    AttributeSpec {
        name: "SubTipServ",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("CatPlataformasTecnologicas:c_SubTipoServ"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para identificar el subtipo del servicio prestado.",
    },
    AttributeSpec {
        name: "RFCTerceroAutorizado",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_RFC_PF"),
            base: "xs:string",
            patterns: &[
                "[A-Z&Ñ]{4}[0-9]{2}(0[1-9]|1[012])(0[1-9]|[12][0-9]|3[01])[A-Z0-9]{2}[0-9A]",
            ],
            min_length: Some(13),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar el RFC del tercero autorizado como personal de apoyo, por quien está registrado en la plataforma tecnológica para prestar servicios o en su caso, enajenar bienes.",
    },
    AttributeSpec {
        name: "FechaServ",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Fecha"),
            base: "xs:date",
            patterns: &["((19|20)[0-9][0-9])-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la fecha en la que el cliente paga el servicio o el bien.",
    },
    AttributeSpec {
        name: "PrecioServSinIVA",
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
        documentation: "Atributo requerido para expresar el precio del bien o servicio (sin incluir IVA).",
    },
];

static DETALLES_DEL_SERVICIO_CHILDREN: [ChildSpec; 3] = [
    ChildSpec {
        name: "plataformasTecnologicas:ImpuestosTrasladadosdelServicio",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &IMPUESTOS_TRASLADADOSDEL_SERVICIO_SPEC,
    },
    ChildSpec {
        name: "plataformasTecnologicas:ContribucionGubernamental",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &CONTRIBUCION_GUBERNAMENTAL_SPEC,
    },
    ChildSpec {
        name: "plataformasTecnologicas:ComisionDelServicio",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &COMISION_DEL_SERVICIO_SPEC,
    },
];

static DETALLES_DEL_SERVICIO_SPEC: ElementSpec = ElementSpec {
    name: "plataformasTecnologicas:DetallesDelServicio",
    namespace: NAMESPACE,
    rust_type: "DetallesDelServicio",
    documentation: "Nodo requerido para detallar la información de la enajenación de bienes y los tipos de servicios realizadas por personas físicas o personas morales utilizando plataformas tecnológicas.",
    attributes: &DETALLES_DEL_SERVICIO_ATTRIBUTES,
    children: &DETALLES_DEL_SERVICIO_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DetallesDelServicio>,
};

define_element! {
    /// Nodo `plataformasTecnologicas:ImpuestosTrasladadosdelServicio` (Servicios de Plataformas Tecnológicas 1.0).
    ///
    /// Nodo condicional para detallar la información de los impuestos trasladados respecto de las operaciones realizadas por personas físicas o personas morales utilizando plataformas tecnológicas.
    ///
    /// Se usa dentro de: [`DetallesDelServicio`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Base` | requerido | `xs:decimal`; hasta 6 decimales; mínimo `0.000001`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para señalar la base para el cálculo del impuesto, la determinación de la base se realiza de acuerdo con las disposiciones fiscales vigentes. No se permiten valores negativos. |
    /// | `Impuesto` | requerido | `c_retenciones:c_TipoImpuesto` (catálogo) | Atributo requerido para señalar la clave del tipo de impuesto trasladado aplicable al bien o servicio. |
    /// | `TipoFactor` | requerido, fijo `Tasa` | `xs:string` | Atributo requerido para señalar la clave del tipo de factor que se aplica a la base del impuesto. |
    /// | `TasaCuota` | requerido | `CatPlataformasTecnologicas:c_TasaCuota` (catálogo) | Atributo requerido para señalar el valor de la tasa o cuota del impuesto que se traslada para el bien o servicio. |
    /// | `Importe` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para señalar el importe del impuesto trasladado que aplica al bien o servicio. No se permiten valores negativos. |
    pub struct ImpuestosTrasladadosdelServicio = "plataformasTecnologicas:ImpuestosTrasladadosdelServicio";
    spec = IMPUESTOS_TRASLADADOSDEL_SERVICIO_SPEC, attributes = &IMPUESTOS_TRASLADADOSDEL_SERVICIO_ATTRIBUTES, children = &[];
}

static IMPUESTOS_TRASLADADOSDEL_SERVICIO_ATTRIBUTES: [AttributeSpec; 5] = [
    AttributeSpec {
        name: "Base",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,6})?"],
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
            type_name: Some("c_retenciones:c_TipoImpuesto"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar la clave del tipo de impuesto trasladado aplicable al bien o servicio.",
    },
    AttributeSpec {
        name: "TipoFactor",
        required: true,
        fixed: Some("Tasa"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar la clave del tipo de factor que se aplica a la base del impuesto.",
    },
    AttributeSpec {
        name: "TasaCuota",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("CatPlataformasTecnologicas:c_TasaCuota"),
            base: "xs:decimal",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar el valor de la tasa o cuota del impuesto que se traslada para el bien o servicio.",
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
        documentation: "Atributo requerido para señalar el importe del impuesto trasladado que aplica al bien o servicio. No se permiten valores negativos.",
    },
];

static IMPUESTOS_TRASLADADOSDEL_SERVICIO_SPEC: ElementSpec = ElementSpec {
    name: "plataformasTecnologicas:ImpuestosTrasladadosdelServicio",
    namespace: NAMESPACE,
    rust_type: "ImpuestosTrasladadosdelServicio",
    documentation: "Nodo condicional para detallar la información de los impuestos trasladados respecto de las operaciones realizadas por personas físicas o personas morales utilizando plataformas tecnológicas.",
    attributes: &IMPUESTOS_TRASLADADOSDEL_SERVICIO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ImpuestosTrasladadosdelServicio>,
};

define_element! {
    /// Nodo `plataformasTecnologicas:ContribucionGubernamental` (Servicios de Plataformas Tecnológicas 1.0).
    ///
    /// Nodo opcional para detallar la información de las contribuciones gubernamentales pagadas por los servicios realizados por personas físicas utilizando plataformas tecnológicas; por ejemplo, impuesto sobre hospedaje.
    ///
    /// Se usa dentro de: [`DetallesDelServicio`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `ImpContrib` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para registrar el importe de la contribución gubernamental pagada por los servicios realizados por personas físicas utilizando plataformas tecnológicas. |
    /// | `EntidadDondePagaLaContribucion` | requerido | `c_retenciones:c_EntidadesFederativas` (catálogo) | Atributo requerido para registrar la clave de la Entidad Federativa donde se efectúa el pago de la contribución gubernamental. |
    pub struct ContribucionGubernamental = "plataformasTecnologicas:ContribucionGubernamental";
    spec = CONTRIBUCION_GUBERNAMENTAL_SPEC, attributes = &CONTRIBUCION_GUBERNAMENTAL_ATTRIBUTES, children = &[];
}

static CONTRIBUCION_GUBERNAMENTAL_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "ImpContrib",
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
        documentation: "Atributo requerido para registrar el importe de la contribución gubernamental pagada por los servicios realizados por personas físicas utilizando plataformas tecnológicas.",
    },
    AttributeSpec {
        name: "EntidadDondePagaLaContribucion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("c_retenciones:c_EntidadesFederativas"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la clave de la Entidad Federativa donde se efectúa el pago de la contribución gubernamental.",
    },
];

static CONTRIBUCION_GUBERNAMENTAL_SPEC: ElementSpec = ElementSpec {
    name: "plataformasTecnologicas:ContribucionGubernamental",
    namespace: NAMESPACE,
    rust_type: "ContribucionGubernamental",
    documentation: "Nodo opcional para detallar la información de las contribuciones gubernamentales pagadas por los servicios realizados por personas físicas utilizando plataformas tecnológicas; por ejemplo, impuesto sobre hospedaje.",
    attributes: &CONTRIBUCION_GUBERNAMENTAL_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ContribucionGubernamental>,
};

define_element! {
    /// Nodo `plataformasTecnologicas:ComisionDelServicio` (Servicios de Plataformas Tecnológicas 1.0).
    ///
    /// Nodo condicional para detallar la información de la comisión pagada por el uso de plataformas tecnológicas por cada servicio prestado o enajenación relacionado.
    ///
    /// Se usa dentro de: [`DetallesDelServicio`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Base` | opcional | `xs:decimal`; hasta 6 decimales; mínimo `0.000001`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo opcional para registrar la base de la comisión del servicio de la plataforma, pagadas por personas físicas o personas morales utilizando plataformas tecnológicas. |
    /// | `Porcentaje` | opcional | `xs:decimal`; hasta 3 decimales; mínimo `0.001`; máximo `1.0` | Atributo opcional para detallar el valor del porcentaje cobrado por la comisión del uso del servicio de las plataformas tecnológicas. |
    /// | `Importe` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para detallar el valor del importe cobrado por la comisión del uso del servicio de las plataformas tecnológicas. |
    pub struct ComisionDelServicio = "plataformasTecnologicas:ComisionDelServicio";
    spec = COMISION_DEL_SERVICIO_SPEC, attributes = &COMISION_DEL_SERVICIO_ATTRIBUTES, children = &[];
}

static COMISION_DEL_SERVICIO_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "Base",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,6})?"],
            fraction_digits: Some(6),
            min_inclusive: Some("0.000001"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar la base de la comisión del servicio de la plataforma, pagadas por personas físicas o personas morales utilizando plataformas tecnológicas.",
    },
    AttributeSpec {
        name: "Porcentaje",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(3),
            min_inclusive: Some("0.001"),
            max_inclusive: Some("1.0"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para detallar el valor del porcentaje cobrado por la comisión del uso del servicio de las plataformas tecnológicas.",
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
        documentation: "Atributo requerido para detallar el valor del importe cobrado por la comisión del uso del servicio de las plataformas tecnológicas.",
    },
];

static COMISION_DEL_SERVICIO_SPEC: ElementSpec = ElementSpec {
    name: "plataformasTecnologicas:ComisionDelServicio",
    namespace: NAMESPACE,
    rust_type: "ComisionDelServicio",
    documentation: "Nodo condicional para detallar la información de la comisión pagada por el uso de plataformas tecnológicas por cada servicio prestado o enajenación relacionado.",
    attributes: &COMISION_DEL_SERVICIO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ComisionDelServicio>,
};
