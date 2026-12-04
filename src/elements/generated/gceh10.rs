// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Gastos de Hidrocarburos 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/GastosHidrocarburos10/GastosHidrocarburos10.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/GastosHidrocarburos10` |
//! | Prefijo | `gceh` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/GastosHidrocarburos10/GastosHidrocarburos10.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`GastosHidrocarburos`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Gastos de Hidrocarburos 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/GastosHidrocarburos10";
/// Prefijo canónico del SAT para Gastos de Hidrocarburos 1.0.
pub const PREFIX: &str = "gceh";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/sitio_internet/cfd/GastosHidrocarburos10/GastosHidrocarburos10.xsd";

/// Metadatos del esquema de Gastos de Hidrocarburos 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "gceh10",
    title: "Gastos de Hidrocarburos 1.0",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&GASTOS_HIDROCARBUROS_SPEC],
};

define_element! {
    /// Nodo `gceh:GastosHidrocarburos` (Gastos de Hidrocarburos 1.0).
    ///
    /// Complemento para incorporar la información sobre los gastos del consorcio derivados de la ejecución de un contrato de exploración o extracción de hidrocarburos.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:gceh="http://www.sat.gob.mx/GastosHidrocarburos10"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/GastosHidrocarburos10 http://www.sat.gob.mx/sitio_internet/cfd/GastosHidrocarburos10/GastosHidrocarburos10.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:string` | Atributo requerido que indicar la versión del complemento. |
    /// | `NumeroContrato` | requerido | `xs:string`; longitud de 1 a 50; patrón `[^\|]{1,50}` | Atributo requerido para expresar el número de contrato asignado por la Comisión Nacional de Hidrocarburos con el cual se encuentra vinculado el gasto. |
    /// | `AreaContractual` | opcional | `xs:string`; longitud de 1 a 50; patrón `[^\|]{1,50}` | Atributo opcional para especificar el centro de costos del área contractual al cual se encuentra relacionado el costo, gasto o inversión, conforme a los “Lineamientos para la elaboración y presentación de los costos, gastos e inversiones; la procura de bienes y servicios en los contratos y asignaciones; la verificación contable y financiera de los contratos, y la actualización de regalías en contratos y del derecho de extracción de hidrocarburos”, emitidos por la Secretaria de Hacienda y Crédito Público. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `gceh:Erogacion` | 1 o más | [`Erogacion`] |
    pub struct GastosHidrocarburos = "gceh:GastosHidrocarburos";
    order = [
        "gceh:Erogacion",
    ];
    fixed = [
        ("xmlns:gceh", "http://www.sat.gob.mx/GastosHidrocarburos10"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/GastosHidrocarburos10 http://www.sat.gob.mx/sitio_internet/cfd/GastosHidrocarburos10/GastosHidrocarburos10.xsd"),
        ("Version", "1.0"),
    ];
    spec = GASTOS_HIDROCARBUROS_SPEC, attributes = &GASTOS_HIDROCARBUROS_ATTRIBUTES, children = &GASTOS_HIDROCARBUROS_CHILDREN;
}

impl GastosHidrocarburos {
    /// Agrega un nuevo nodo hijo `gceh:Erogacion` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para capturar los datos de la erogación.
    pub fn add_erogacion(&mut self, attributes: impl IntoAttributes) -> &mut Erogacion {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `gceh:Erogacion`, uno por cada conjunto de atributos.
    pub fn multi_erogacion<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_erogacion(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `gceh:Erogacion`.
    pub fn iter_erogacion(&self) -> impl Iterator<Item = &Erogacion> {
        self.node().elements::<Erogacion>()
    }
}

static GASTOS_HIDROCARBUROS_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que indicar la versión del complemento.",
    },
    AttributeSpec {
        name: "NumeroContrato",
        required: true,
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
        documentation: "Atributo requerido para expresar el número de contrato asignado por la Comisión Nacional de Hidrocarburos con el cual se encuentra vinculado el gasto.",
    },
    AttributeSpec {
        name: "AreaContractual",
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
        documentation: "Atributo opcional para especificar el centro de costos del área contractual al cual se encuentra relacionado el costo, gasto o inversión, conforme a los “Lineamientos para la elaboración y presentación de los costos, gastos e inversiones; la procura de bienes y servicios en los contratos y asignaciones; la verificación contable y financiera de los contratos, y la actualización de regalías en contratos y del derecho de extracción de hidrocarburos”, emitidos por la Secretaria de Hacienda y Crédito Público.",
    },
];

static GASTOS_HIDROCARBUROS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "gceh:Erogacion",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &EROGACION_SPEC,
}];

static GASTOS_HIDROCARBUROS_SPEC: ElementSpec = ElementSpec {
    name: "gceh:GastosHidrocarburos",
    namespace: NAMESPACE,
    rust_type: "GastosHidrocarburos",
    documentation: "Complemento para incorporar la información sobre los gastos del consorcio derivados de la ejecución de un contrato de exploración o extracción de hidrocarburos.",
    attributes: &GASTOS_HIDROCARBUROS_ATTRIBUTES,
    children: &GASTOS_HIDROCARBUROS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<GastosHidrocarburos>,
};

define_element! {
    /// Nodo `gceh:Erogacion` (Gastos de Hidrocarburos 1.0).
    ///
    /// Nodo requerido para capturar los datos de la erogación.
    ///
    /// Se usa dentro de: [`GastosHidrocarburos`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TipoErogacion` | requerido | `xs:string`; valores: `Costo`, `Gasto`, `Inversión` | Atributo requerido para señalar el tipo de erogación realizada por el operador. |
    /// | `MontocuErogacion` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para expresar el importe de cada uno de los costos, gastos o inversiones efectuados en el mes de que se trate y que integran el total del monto del CFDI emitido al integrante del consorcio y que se encuentran amparados en el CFDI o en el comprobante fiscal que cumpla con lo dispuesto en la regla 2.7.1.16. (o la regla que corresponda en la RMF del ejercicio de que se trate), expedido a favor del operador del consorcio. |
    /// | `Porcentaje` | requerido | `xs:decimal`; hasta 3 decimales; mínimo `00.001`; máximo `99.999` | Atributo requerido para expresar el porcentaje que representa el importe total del CFDI que se expide al integrante del consorcio por los costos, gastos o inversiones efectuados en el mes de que se trate, en relación al importe total de los comprobantes expedidos al operador del consorcio. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `gceh:DocumentoRelacionado` | 1 o más | [`DocumentoRelacionado`] |
    /// | `gceh:Actividades` | 0 o más | [`Actividades`] |
    /// | `gceh:CentroCostos` | 0 o más | [`CentroCostos`] |
    pub struct Erogacion = "gceh:Erogacion";
    order = [
        "gceh:DocumentoRelacionado",
        "gceh:Actividades",
        "gceh:CentroCostos",
    ];
    spec = EROGACION_SPEC, attributes = &EROGACION_ATTRIBUTES, children = &EROGACION_CHILDREN;
}

impl Erogacion {
    /// Agrega un nuevo nodo hijo `gceh:DocumentoRelacionado` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar la información del documento relacionado a la erogación.
    pub fn add_documento_relacionado(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut DocumentoRelacionado {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `gceh:DocumentoRelacionado`, uno por cada conjunto de atributos.
    pub fn multi_documento_relacionado<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_documento_relacionado(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `gceh:DocumentoRelacionado`.
    pub fn iter_documento_relacionado(&self) -> impl Iterator<Item = &DocumentoRelacionado> {
        self.node().elements::<DocumentoRelacionado>()
    }

    /// Agrega un nuevo nodo hijo `gceh:Actividades` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para registrar las actividades petroleras.
    pub fn add_actividades(&mut self, attributes: impl IntoAttributes) -> &mut Actividades {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `gceh:Actividades`, uno por cada conjunto de atributos.
    pub fn multi_actividades<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_actividades(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `gceh:Actividades`.
    pub fn iter_actividades(&self) -> impl Iterator<Item = &Actividades> {
        self.node().elements::<Actividades>()
    }

    /// Agrega un nuevo nodo hijo `gceh:CentroCostos` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para capturar los datos complementarios del centro de costos al cual se encuentra relacionado el costo, gasto o inversión, especificando el pozo, yacimiento, campo y área contractual correspondiente.
    pub fn add_centro_costos(&mut self, attributes: impl IntoAttributes) -> &mut CentroCostos {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `gceh:CentroCostos`, uno por cada conjunto de atributos.
    pub fn multi_centro_costos<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_centro_costos(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `gceh:CentroCostos`.
    pub fn iter_centro_costos(&self) -> impl Iterator<Item = &CentroCostos> {
        self.node().elements::<CentroCostos>()
    }
}

static EROGACION_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "TipoErogacion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["Costo", "Gasto", "Inversión"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para señalar el tipo de erogación realizada por el operador.",
    },
    AttributeSpec {
        name: "MontocuErogacion",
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
        documentation: "Atributo requerido para expresar el importe de cada uno de los costos, gastos o inversiones efectuados en el mes de que se trate y que integran el total del monto del CFDI emitido al integrante del consorcio y que se encuentran amparados en el CFDI o en el comprobante fiscal que cumpla con lo dispuesto en la regla 2.7.1.16. (o la regla que corresponda en la RMF del ejercicio de que se trate), expedido a favor del operador del consorcio.",
    },
    AttributeSpec {
        name: "Porcentaje",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(3),
            min_inclusive: Some("00.001"),
            max_inclusive: Some("99.999"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el porcentaje que representa el importe total del CFDI que se expide al integrante del consorcio por los costos, gastos o inversiones efectuados en el mes de que se trate, en relación al importe total de los comprobantes expedidos al operador del consorcio.",
    },
];

static EROGACION_CHILDREN: [ChildSpec; 3] = [
    ChildSpec {
        name: "gceh:DocumentoRelacionado",
        min_occurs: 1,
        max_occurs: None,
        choice: None,
        element: &DOCUMENTO_RELACIONADO_SPEC,
    },
    ChildSpec {
        name: "gceh:Actividades",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &ACTIVIDADES_SPEC,
    },
    ChildSpec {
        name: "gceh:CentroCostos",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &CENTRO_COSTOS_SPEC,
    },
];

static EROGACION_SPEC: ElementSpec = ElementSpec {
    name: "gceh:Erogacion",
    namespace: NAMESPACE,
    rust_type: "Erogacion",
    documentation: "Nodo requerido para capturar los datos de la erogación.",
    attributes: &EROGACION_ATTRIBUTES,
    children: &EROGACION_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Erogacion>,
};

define_element! {
    /// Nodo `gceh:DocumentoRelacionado` (Gastos de Hidrocarburos 1.0).
    ///
    /// Nodo requerido para expresar la información del documento relacionado a la erogación.
    ///
    /// Se usa dentro de: [`Erogacion`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `OrigenErogacion` | requerido | `xs:string`; valores: `Nacional`, `Extranjero` | Atributo requerido para expresar el origen de la operación nacional o extranjera, por lo que cuando sea nacional, deberá señalarse el FolioFiscalVinculado y cuando sea extranjera, deberá señalarse el NumeroPedimentoVinculado. |
    /// | `FolioFiscalVinculado` | opcional | `xs:string`; longitud 36; patrón `[a-f0-9A-F]{8}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{12}` | Atributo condicional para expresar el folio fiscal del CFDI emitido al operador del consorcio con motivo de los costos, gastos o inversiones. |
    /// | `RFCProveedor` | opcional | `xs:string`; longitud de 12 a 13; patrón `[A-Z&Ñ]{3,4}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[A-Z0-9]{2}[0-9A]` | Atributo condicional para expresar el RFC del proveedor que expidió el CFDI a favor del operador del consorcio, con el que se encuentra vinculado el costo, gasto o inversión. |
    /// | `MontoTotalIVA` | opcional | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo condicional para expresar el monto total del IVA del CFDI expedido al operador del consorcio, el cual se encuentra vinculado con el CFDI emitido al integrante del consorcio. |
    /// | `MontoRetencionISR` | opcional | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo condicional para expresar el monto de retención del ISR que conste en el CFDI expedido al operador del consorcio. |
    /// | `MontoRetencionIVA` | opcional | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo condicional para expresar el monto de retención del IVA que conste en el CFDI expedido al operador del consorcio. |
    /// | `MontoRetencionOtrosImpuestos` | opcional | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo condicional para expresar el monto de retención de otros impuestos que conste en el CFDI expedido al operador del consorcio. |
    /// | `NumeroPedimentoVinculado` | opcional | `xs:string`; longitud 21; patrón `[0-9]{2}  [0-9]{2}  [0-9]{4}  [0-9]{7}` | Atributo condicional para expresar el número del pedimento de importación tramitado por el operador del consorcio con motivo de los costos, gastos o inversiones realizados en el extranjero, se expresa en el siguiente formato: últimos 2 dígitos del año de validación seguidos por dos espacios, 2 dígitos de la aduana de despacho seguidos por dos espacios, 4 dígitos del número de la patente seguidos por dos espacios, 1 dígito que corresponde al último dígito del año en curso, salvo que se trate de un pedimento consolidado iniciado en el año inmediato anterior o del pedimento original de una rectificación, seguido de 6 dígitos de la numeración progresiva por aduana. |
    /// | `ClavePedimentoVinculado` | opcional | `catCEH:ClavePedimento` (catálogo) | Atributo condicional para expresar la clave del pedimento de importación tramitado por el operador del consorcio con motivo de los costos, gastos o inversiones, realizadas en el extranjero. |
    /// | `ClavePagoPedimentoVinculado` | opcional | `catCEH:ClavePagoPedimento` (catálogo) | Atributo condicional para expresar la clave de pago del pedimento tramitado por el operador del consorcio con motivo de los costos, gastos o inversiones, realizadas en el extranjero. |
    /// | `MontoIVAPedimento` | opcional | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo condicional para expresar el IVA pagado del pedimento de importación tramitado por el operador del consorcio con motivo de los costos, gastos o inversiones, realizadas en el extranjero. |
    /// | `OtrosImpuestosPagadosPedimento` | opcional | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo condicional para expresar el monto total de otros impuestos pagados en el pedimento de importación, diferente de IVA, tramitado por el operador del consorcio con motivo de los costos, gastos o inversiones, realizadas en el extranjero. |
    /// | `FechaFolioFiscalVinculado` | opcional | `xs:date`; patrón `([0-9]{4})-(0[1-9]\|1[0-2])-(0[1-9]\|[12][0-9]\|3[01])` | Atributo condicional para expresar la fecha del comprobante fiscal, emitido al operador del consorcio con motivo de los costos, gastos o inversiones. Se expresa en la forma aaaa-mm-dd, de acuerdo con la especificación ISO 8601. |
    /// | `Mes` | requerido | `catCEH:Meses` (catálogo) | Atributo requerido para expresar el mes al que corresponden los costos, gastos o inversiones efectuadas. |
    /// | `MontoTotalErogaciones` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para expresar el monto total del costo, gasto o inversión, según corresponda, que conste en el CFDI o en el comprobante fiscal que cumpla con lo dispuesto en la regla 2.7.1.16. (o la regla que corresponda en la RMF del ejercicio que se trate), emitido a favor del operador del consorcio, el cual se encuentra vinculado con el CFDI emitido al integrante del consorcio. |
    pub struct DocumentoRelacionado = "gceh:DocumentoRelacionado";
    spec = DOCUMENTO_RELACIONADO_SPEC, attributes = &DOCUMENTO_RELACIONADO_ATTRIBUTES, children = &[];
}

static DOCUMENTO_RELACIONADO_ATTRIBUTES: [AttributeSpec; 15] = [
    AttributeSpec {
        name: "OrigenErogacion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["Nacional", "Extranjero"],
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el origen de la operación nacional o extranjera, por lo que cuando sea nacional, deberá señalarse el FolioFiscalVinculado y cuando sea extranjera, deberá señalarse el NumeroPedimentoVinculado.",
    },
    AttributeSpec {
        name: "FolioFiscalVinculado",
        required: false,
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
        documentation: "Atributo condicional para expresar el folio fiscal del CFDI emitido al operador del consorcio con motivo de los costos, gastos o inversiones.",
    },
    AttributeSpec {
        name: "RFCProveedor",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &[
                "[A-Z&Ñ]{3,4}[0-9]{2}(0[1-9]|1[012])(0[1-9]|[12][0-9]|3[01])[A-Z0-9]{2}[0-9A]",
            ],
            min_length: Some(12),
            max_length: Some(13),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el RFC del proveedor que expidió el CFDI a favor del operador del consorcio, con el que se encuentra vinculado el costo, gasto o inversión.",
    },
    AttributeSpec {
        name: "MontoTotalIVA",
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
        documentation: "Atributo condicional para expresar el monto total del IVA del CFDI expedido al operador del consorcio, el cual se encuentra vinculado con el CFDI emitido al integrante del consorcio.",
    },
    AttributeSpec {
        name: "MontoRetencionISR",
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
        documentation: "Atributo condicional para expresar el monto de retención del ISR que conste en el CFDI expedido al operador del consorcio.",
    },
    AttributeSpec {
        name: "MontoRetencionIVA",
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
        documentation: "Atributo condicional para expresar el monto de retención del IVA que conste en el CFDI expedido al operador del consorcio.",
    },
    AttributeSpec {
        name: "MontoRetencionOtrosImpuestos",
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
        documentation: "Atributo condicional para expresar el monto de retención de otros impuestos que conste en el CFDI expedido al operador del consorcio.",
    },
    AttributeSpec {
        name: "NumeroPedimentoVinculado",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[0-9]{2}  [0-9]{2}  [0-9]{4}  [0-9]{7}"],
            length: Some(21),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el número del pedimento de importación tramitado por el operador del consorcio con motivo de los costos, gastos o inversiones realizados en el extranjero, se expresa en el siguiente formato: últimos 2 dígitos del año de validación seguidos por dos espacios, 2 dígitos de la aduana de despacho seguidos por dos espacios, 4 dígitos del número de la patente seguidos por dos espacios, 1 dígito que corresponde al último dígito del año en curso, salvo que se trate de un pedimento consolidado iniciado en el año inmediato anterior o del pedimento original de una rectificación, seguido de 6 dígitos de la numeración progresiva por aduana.",
    },
    AttributeSpec {
        name: "ClavePedimentoVinculado",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCEH:ClavePedimento"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar la clave del pedimento de importación tramitado por el operador del consorcio con motivo de los costos, gastos o inversiones, realizadas en el extranjero.",
    },
    AttributeSpec {
        name: "ClavePagoPedimentoVinculado",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCEH:ClavePagoPedimento"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar la clave de pago del pedimento tramitado por el operador del consorcio con motivo de los costos, gastos o inversiones, realizadas en el extranjero.",
    },
    AttributeSpec {
        name: "MontoIVAPedimento",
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
        documentation: "Atributo condicional para expresar el IVA pagado del pedimento de importación tramitado por el operador del consorcio con motivo de los costos, gastos o inversiones, realizadas en el extranjero.",
    },
    AttributeSpec {
        name: "OtrosImpuestosPagadosPedimento",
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
        documentation: "Atributo condicional para expresar el monto total de otros impuestos pagados en el pedimento de importación, diferente de IVA, tramitado por el operador del consorcio con motivo de los costos, gastos o inversiones, realizadas en el extranjero.",
    },
    AttributeSpec {
        name: "FechaFolioFiscalVinculado",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:date",
            patterns: &["([0-9]{4})-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar la fecha del comprobante fiscal, emitido al operador del consorcio con motivo de los costos, gastos o inversiones. Se expresa en la forma aaaa-mm-dd, de acuerdo con la especificación ISO 8601.",
    },
    AttributeSpec {
        name: "Mes",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCEH:Meses"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el mes al que corresponden los costos, gastos o inversiones efectuadas.",
    },
    AttributeSpec {
        name: "MontoTotalErogaciones",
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
        documentation: "Atributo requerido para expresar el monto total del costo, gasto o inversión, según corresponda, que conste en el CFDI o en el comprobante fiscal que cumpla con lo dispuesto en la regla 2.7.1.16. (o la regla que corresponda en la RMF del ejercicio que se trate), emitido a favor del operador del consorcio, el cual se encuentra vinculado con el CFDI emitido al integrante del consorcio.",
    },
];

static DOCUMENTO_RELACIONADO_SPEC: ElementSpec = ElementSpec {
    name: "gceh:DocumentoRelacionado",
    namespace: NAMESPACE,
    rust_type: "DocumentoRelacionado",
    documentation: "Nodo requerido para expresar la información del documento relacionado a la erogación.",
    attributes: &DOCUMENTO_RELACIONADO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DocumentoRelacionado>,
};

define_element! {
    /// Nodo `gceh:Actividades` (Gastos de Hidrocarburos 1.0).
    ///
    /// Nodo opcional para registrar las actividades petroleras.
    ///
    /// Se usa dentro de: [`Erogacion`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `ActividadRelacionada` | opcional | `catCEH:Actividades` (catálogo) | Atributo opcional para expresar la actividad con la cual se encuentra relacionado el costo, gasto o inversión de que se trata, conforme a los “Lineamientos para la elaboración y presentación de los costos, gastos e inversiones; la procura de bienes y servicios en los contratos y asignaciones; la verificación contable y financiera de los contratos, y la actualización de regalías en contratos y del derecho de extracción de hidrocarburos”, emitidos por la Secretaria de Hacienda y Crédito Público. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `gceh:SubActividades` | 0 o más | [`SubActividades`] |
    pub struct Actividades = "gceh:Actividades";
    order = [
        "gceh:SubActividades",
    ];
    spec = ACTIVIDADES_SPEC, attributes = &ACTIVIDADES_ATTRIBUTES, children = &ACTIVIDADES_CHILDREN;
}

impl Actividades {
    /// Agrega un nuevo nodo hijo `gceh:SubActividades` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para registrar las sub actividades relacionadas a cada actividad petrolera.
    pub fn add_sub_actividades(&mut self, attributes: impl IntoAttributes) -> &mut SubActividades {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `gceh:SubActividades`, uno por cada conjunto de atributos.
    pub fn multi_sub_actividades<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_sub_actividades(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `gceh:SubActividades`.
    pub fn iter_sub_actividades(&self) -> impl Iterator<Item = &SubActividades> {
        self.node().elements::<SubActividades>()
    }
}

static ACTIVIDADES_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "ActividadRelacionada",
    required: false,
    fixed: None,
    default: None,
    value: ValueSpec {
        type_name: Some("catCEH:Actividades"),
        base: "xs:string",
        catalog: true,
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo opcional para expresar la actividad con la cual se encuentra relacionado el costo, gasto o inversión de que se trata, conforme a los “Lineamientos para la elaboración y presentación de los costos, gastos e inversiones; la procura de bienes y servicios en los contratos y asignaciones; la verificación contable y financiera de los contratos, y la actualización de regalías en contratos y del derecho de extracción de hidrocarburos”, emitidos por la Secretaria de Hacienda y Crédito Público.",
}];

static ACTIVIDADES_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "gceh:SubActividades",
    min_occurs: 0,
    max_occurs: None,
    choice: None,
    element: &SUB_ACTIVIDADES_SPEC,
}];

static ACTIVIDADES_SPEC: ElementSpec = ElementSpec {
    name: "gceh:Actividades",
    namespace: NAMESPACE,
    rust_type: "Actividades",
    documentation: "Nodo opcional para registrar las actividades petroleras.",
    attributes: &ACTIVIDADES_ATTRIBUTES,
    children: &ACTIVIDADES_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Actividades>,
};

define_element! {
    /// Nodo `gceh:CentroCostos` (Gastos de Hidrocarburos 1.0).
    ///
    /// Nodo opcional para capturar los datos complementarios del centro de costos al cual se encuentra relacionado el costo, gasto o inversión, especificando el pozo, yacimiento, campo y área contractual correspondiente.
    ///
    /// Se usa dentro de: [`Erogacion`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Campo` | opcional | `xs:string`; longitud de 1 a 50; patrón `[^\|]{1,50}` | Atributo opcional para especificar el centro de costos del campo al cual se encuentra relacionado el costo, gasto o inversión, conforme a los “Lineamientos para la elaboración y presentación de los costos, gastos e inversiones; la procura de bienes y servicios en los contratos y asignaciones; la verificación contable y financiera de los contratos, y la actualización de regalías en contratos y del derecho de extracción de hidrocarburos”, emitidos por la Secretaria de Hacienda y Crédito Público. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `gceh:Yacimientos` | 0 o más | [`Yacimientos`] |
    pub struct CentroCostos = "gceh:CentroCostos";
    order = [
        "gceh:Yacimientos",
    ];
    spec = CENTRO_COSTOS_SPEC, attributes = &CENTRO_COSTOS_ATTRIBUTES, children = &CENTRO_COSTOS_CHILDREN;
}

impl CentroCostos {
    /// Agrega un nuevo nodo hijo `gceh:Yacimientos` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para registrar el centro de costos del yacimiento al cual se encuentra relacionado el campo.
    pub fn add_yacimientos(&mut self, attributes: impl IntoAttributes) -> &mut Yacimientos {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `gceh:Yacimientos`, uno por cada conjunto de atributos.
    pub fn multi_yacimientos<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_yacimientos(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `gceh:Yacimientos`.
    pub fn iter_yacimientos(&self) -> impl Iterator<Item = &Yacimientos> {
        self.node().elements::<Yacimientos>()
    }
}

static CENTRO_COSTOS_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "Campo",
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
    documentation: "Atributo opcional para especificar el centro de costos del campo al cual se encuentra relacionado el costo, gasto o inversión, conforme a los “Lineamientos para la elaboración y presentación de los costos, gastos e inversiones; la procura de bienes y servicios en los contratos y asignaciones; la verificación contable y financiera de los contratos, y la actualización de regalías en contratos y del derecho de extracción de hidrocarburos”, emitidos por la Secretaria de Hacienda y Crédito Público.",
}];

static CENTRO_COSTOS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "gceh:Yacimientos",
    min_occurs: 0,
    max_occurs: None,
    choice: None,
    element: &YACIMIENTOS_SPEC,
}];

static CENTRO_COSTOS_SPEC: ElementSpec = ElementSpec {
    name: "gceh:CentroCostos",
    namespace: NAMESPACE,
    rust_type: "CentroCostos",
    documentation: "Nodo opcional para capturar los datos complementarios del centro de costos al cual se encuentra relacionado el costo, gasto o inversión, especificando el pozo, yacimiento, campo y área contractual correspondiente.",
    attributes: &CENTRO_COSTOS_ATTRIBUTES,
    children: &CENTRO_COSTOS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<CentroCostos>,
};

define_element! {
    /// Nodo `gceh:SubActividades` (Gastos de Hidrocarburos 1.0).
    ///
    /// Nodo opcional para registrar las sub actividades relacionadas a cada actividad petrolera.
    ///
    /// Se usa dentro de: [`Actividades`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `SubActividadRelacionada` | opcional | `catCEH:SubActividad` (catálogo) | Atributo opcional para expresar la subactividad con la cual se encuentra relacionado el costo, gasto o inversión de que se trata, conforme a los “Lineamientos para la elaboración y presentación de los costos, gastos e inversiones; la procura de bienes y servicios en los contratos y asignaciones; la verificación contable y financiera de los contratos, y la actualización de regalías en contratos y del derecho de extracción de hidrocarburos”, emitidos por la Secretaria de Hacienda y Crédito Público. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `gceh:Tareas` | 0 o más | [`Tareas`] |
    pub struct SubActividades = "gceh:SubActividades";
    order = [
        "gceh:Tareas",
    ];
    spec = SUB_ACTIVIDADES_SPEC, attributes = &SUB_ACTIVIDADES_ATTRIBUTES, children = &SUB_ACTIVIDADES_CHILDREN;
}

impl SubActividades {
    /// Agrega un nuevo nodo hijo `gceh:Tareas` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para registrar las tareas relacionadas a cada sub actividad petrolera.
    pub fn add_tareas(&mut self, attributes: impl IntoAttributes) -> &mut Tareas {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `gceh:Tareas`, uno por cada conjunto de atributos.
    pub fn multi_tareas<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_tareas(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `gceh:Tareas`.
    pub fn iter_tareas(&self) -> impl Iterator<Item = &Tareas> {
        self.node().elements::<Tareas>()
    }
}

static SUB_ACTIVIDADES_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "SubActividadRelacionada",
    required: false,
    fixed: None,
    default: None,
    value: ValueSpec {
        type_name: Some("catCEH:SubActividad"),
        base: "xs:string",
        catalog: true,
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo opcional para expresar la subactividad con la cual se encuentra relacionado el costo, gasto o inversión de que se trata, conforme a los “Lineamientos para la elaboración y presentación de los costos, gastos e inversiones; la procura de bienes y servicios en los contratos y asignaciones; la verificación contable y financiera de los contratos, y la actualización de regalías en contratos y del derecho de extracción de hidrocarburos”, emitidos por la Secretaria de Hacienda y Crédito Público.",
}];

static SUB_ACTIVIDADES_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "gceh:Tareas",
    min_occurs: 0,
    max_occurs: None,
    choice: None,
    element: &TAREAS_SPEC,
}];

static SUB_ACTIVIDADES_SPEC: ElementSpec = ElementSpec {
    name: "gceh:SubActividades",
    namespace: NAMESPACE,
    rust_type: "SubActividades",
    documentation: "Nodo opcional para registrar las sub actividades relacionadas a cada actividad petrolera.",
    attributes: &SUB_ACTIVIDADES_ATTRIBUTES,
    children: &SUB_ACTIVIDADES_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<SubActividades>,
};

define_element! {
    /// Nodo `gceh:Yacimientos` (Gastos de Hidrocarburos 1.0).
    ///
    /// Nodo opcional para registrar el centro de costos del yacimiento al cual se encuentra relacionado el campo.
    ///
    /// Se usa dentro de: [`CentroCostos`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Yacimiento` | opcional | `xs:string`; longitud de 1 a 50; patrón `[^\|]{1,50}` | Atributo opcional para especificar el centro de costos del yacimiento al cual se encuentra relacionado el costo, gasto o inversión, conforme a los “Lineamientos para la elaboración y presentación de los costos, gastos e inversiones; la procura de bienes y servicios en los contratos y asignaciones; la verificación contable y financiera de los contratos, y la actualización de regalías en contratos y del derecho de extracción de hidrocarburos”, emitidos por la Secretaria de Hacienda y Crédito Público. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `gceh:Pozos` | 0 o más | [`Pozos`] |
    pub struct Yacimientos = "gceh:Yacimientos";
    order = [
        "gceh:Pozos",
    ];
    spec = YACIMIENTOS_SPEC, attributes = &YACIMIENTOS_ATTRIBUTES, children = &YACIMIENTOS_CHILDREN;
}

impl Yacimientos {
    /// Agrega un nuevo nodo hijo `gceh:Pozos` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para registrar el centro de costos del Pozo al cual se encuentra relacionado el Yacimiento.
    pub fn add_pozos(&mut self, attributes: impl IntoAttributes) -> &mut Pozos {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `gceh:Pozos`, uno por cada conjunto de atributos.
    pub fn multi_pozos<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_pozos(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `gceh:Pozos`.
    pub fn iter_pozos(&self) -> impl Iterator<Item = &Pozos> {
        self.node().elements::<Pozos>()
    }
}

static YACIMIENTOS_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "Yacimiento",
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
    documentation: "Atributo opcional para especificar el centro de costos del yacimiento al cual se encuentra relacionado el costo, gasto o inversión, conforme a los “Lineamientos para la elaboración y presentación de los costos, gastos e inversiones; la procura de bienes y servicios en los contratos y asignaciones; la verificación contable y financiera de los contratos, y la actualización de regalías en contratos y del derecho de extracción de hidrocarburos”, emitidos por la Secretaria de Hacienda y Crédito Público.",
}];

static YACIMIENTOS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "gceh:Pozos",
    min_occurs: 0,
    max_occurs: None,
    choice: None,
    element: &POZOS_SPEC,
}];

static YACIMIENTOS_SPEC: ElementSpec = ElementSpec {
    name: "gceh:Yacimientos",
    namespace: NAMESPACE,
    rust_type: "Yacimientos",
    documentation: "Nodo opcional para registrar el centro de costos del yacimiento al cual se encuentra relacionado el campo.",
    attributes: &YACIMIENTOS_ATTRIBUTES,
    children: &YACIMIENTOS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Yacimientos>,
};

define_element! {
    /// Nodo `gceh:Tareas` (Gastos de Hidrocarburos 1.0).
    ///
    /// Nodo opcional para registrar las tareas relacionadas a cada sub actividad petrolera.
    ///
    /// Se usa dentro de: [`SubActividades`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TareaRelacionada` | opcional | `catCEH:Tareas` (catálogo) | Atributo opcional para expresar la tarea con la cual se encuentra relacionado el costo, gasto o inversión de que se trata, conforme a los “Lineamientos para la elaboración y presentación de los costos, gastos e inversiones; la procura de bienes y servicios en los contratos y asignaciones; la verificación contable y financiera de los contratos, y la actualización de regalías en contratos y del derecho de extracción de hidrocarburos”, emitidos por la Secretaria de Hacienda y Crédito Público. |
    pub struct Tareas = "gceh:Tareas";
    spec = TAREAS_SPEC, attributes = &TAREAS_ATTRIBUTES, children = &[];
}

static TAREAS_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "TareaRelacionada",
    required: false,
    fixed: None,
    default: None,
    value: ValueSpec {
        type_name: Some("catCEH:Tareas"),
        base: "xs:string",
        catalog: true,
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo opcional para expresar la tarea con la cual se encuentra relacionado el costo, gasto o inversión de que se trata, conforme a los “Lineamientos para la elaboración y presentación de los costos, gastos e inversiones; la procura de bienes y servicios en los contratos y asignaciones; la verificación contable y financiera de los contratos, y la actualización de regalías en contratos y del derecho de extracción de hidrocarburos”, emitidos por la Secretaria de Hacienda y Crédito Público.",
}];

static TAREAS_SPEC: ElementSpec = ElementSpec {
    name: "gceh:Tareas",
    namespace: NAMESPACE,
    rust_type: "Tareas",
    documentation: "Nodo opcional para registrar las tareas relacionadas a cada sub actividad petrolera.",
    attributes: &TAREAS_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Tareas>,
};

define_element! {
    /// Nodo `gceh:Pozos` (Gastos de Hidrocarburos 1.0).
    ///
    /// Nodo opcional para registrar el centro de costos del Pozo al cual se encuentra relacionado el Yacimiento.
    ///
    /// Se usa dentro de: [`Yacimientos`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Pozo` | opcional | `xs:string`; longitud de 1 a 50; patrón `[^\|]{1,50}` | Atributo opcional para especificar el centro de costos del pozo al cual se encuentra relacionado el costo, gasto o inversión, conforme a los “Lineamientos para la elaboración y presentación de los costos, gastos e inversiones; la procura de bienes y servicios en los contratos y asignaciones; la verificación contable y financiera de los contratos, y la actualización de regalías en contratos y del derecho de extracción de hidrocarburos”, emitidos por la Secretaria de Hacienda y Crédito Público. |
    pub struct Pozos = "gceh:Pozos";
    spec = POZOS_SPEC, attributes = &POZOS_ATTRIBUTES, children = &[];
}

static POZOS_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "Pozo",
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
    documentation: "Atributo opcional para especificar el centro de costos del pozo al cual se encuentra relacionado el costo, gasto o inversión, conforme a los “Lineamientos para la elaboración y presentación de los costos, gastos e inversiones; la procura de bienes y servicios en los contratos y asignaciones; la verificación contable y financiera de los contratos, y la actualización de regalías en contratos y del derecho de extracción de hidrocarburos”, emitidos por la Secretaria de Hacienda y Crédito Público.",
}];

static POZOS_SPEC: ElementSpec = ElementSpec {
    name: "gceh:Pozos",
    namespace: NAMESPACE,
    rust_type: "Pozos",
    documentation: "Nodo opcional para registrar el centro de costos del Pozo al cual se encuentra relacionado el Yacimiento.",
    attributes: &POZOS_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Pozos>,
};
