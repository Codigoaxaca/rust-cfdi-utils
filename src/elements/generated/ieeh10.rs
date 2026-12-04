// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Ingresos de Hidrocarburos 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/IngresosHidrocarburos10/IngresosHidrocarburos.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/IngresosHidrocarburos10` |
//! | Prefijo | `ieeh` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/IngresosHidrocarburos10/IngresosHidrocarburos.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`IngresosHidrocarburos`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Ingresos de Hidrocarburos 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/IngresosHidrocarburos10";
/// Prefijo canónico del SAT para Ingresos de Hidrocarburos 1.0.
pub const PREFIX: &str = "ieeh";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/sitio_internet/cfd/IngresosHidrocarburos10/IngresosHidrocarburos.xsd";

/// Metadatos del esquema de Ingresos de Hidrocarburos 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "ieeh10",
    title: "Ingresos de Hidrocarburos 1.0",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&INGRESOS_HIDROCARBUROS_SPEC],
};

define_element! {
    /// Nodo `ieeh:IngresosHidrocarburos` (Ingresos de Hidrocarburos 1.0).
    ///
    /// Complemento para incorporar la información sobre Ingresos atribuibles a los Integrantes de un consorcio derivados de la contraprestación de un contrato de exploración o extracción de hidrocarburos.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:ieeh="http://www.sat.gob.mx/IngresosHidrocarburos10"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/IngresosHidrocarburos10 http://www.sat.gob.mx/sitio_internet/cfd/IngresosHidrocarburos10/IngresosHidrocarburos.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:string` | Atributo requerido que indica la versión del complemento. |
    /// | `NumeroContrato` | requerido | `xs:string`; longitud de 1 a 50; patrón `[^\|]{1,50}` | Atributo requerido para expresar el número de contrato asignado por la Comisión Nacional de Hidrocarburos con el cual se encuentra vinculado el ingreso. |
    /// | `ContraprestacionPagadaOperador` | requerido | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo requerido para precisar el importe total de las contraprestaciones pagadas al operador del consorcio. |
    /// | `Porcentaje` | requerido | `xs:decimal`; hasta 3 decimales; mínimo `0.001`; máximo `100.000` | Atributo requerido para expresar el porcentaje que ampara el CFDI que emite cada integrante del consorcio al operador, respecto del total de las contraprestaciones entregadas al operador del consorcio por el FMP. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `ieeh:DocumentoRelacionado` | 1 o más | [`DocumentoRelacionado`] |
    pub struct IngresosHidrocarburos = "ieeh:IngresosHidrocarburos";
    order = [
        "ieeh:DocumentoRelacionado",
    ];
    fixed = [
        ("xmlns:ieeh", "http://www.sat.gob.mx/IngresosHidrocarburos10"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/IngresosHidrocarburos10 http://www.sat.gob.mx/sitio_internet/cfd/IngresosHidrocarburos10/IngresosHidrocarburos.xsd"),
        ("Version", "1.0"),
    ];
    spec = INGRESOS_HIDROCARBUROS_SPEC, attributes = &INGRESOS_HIDROCARBUROS_ATTRIBUTES, children = &INGRESOS_HIDROCARBUROS_CHILDREN;
}

impl IngresosHidrocarburos {
    /// Agrega un nuevo nodo hijo `ieeh:DocumentoRelacionado` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar la información del documento relacionado al ingreso.
    pub fn add_documento_relacionado(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut DocumentoRelacionado {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `ieeh:DocumentoRelacionado`, uno por cada conjunto de atributos.
    pub fn multi_documento_relacionado<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_documento_relacionado(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `ieeh:DocumentoRelacionado`.
    pub fn iter_documento_relacionado(&self) -> impl Iterator<Item = &DocumentoRelacionado> {
        self.node().elements::<DocumentoRelacionado>()
    }
}

static INGRESOS_HIDROCARBUROS_ATTRIBUTES: [AttributeSpec; 4] = [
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
        documentation: "Atributo requerido que indica la versión del complemento.",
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
        documentation: "Atributo requerido para expresar el número de contrato asignado por la Comisión Nacional de Hidrocarburos con el cual se encuentra vinculado el ingreso.",
    },
    AttributeSpec {
        name: "ContraprestacionPagadaOperador",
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
        documentation: "Atributo requerido para precisar el importe total de las contraprestaciones pagadas al operador del consorcio.",
    },
    AttributeSpec {
        name: "Porcentaje",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(3),
            min_inclusive: Some("0.001"),
            max_inclusive: Some("100.000"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el porcentaje que ampara el CFDI que emite cada integrante del consorcio al operador, respecto del total de las contraprestaciones entregadas al operador del consorcio por el FMP.",
    },
];

static INGRESOS_HIDROCARBUROS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "ieeh:DocumentoRelacionado",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &DOCUMENTO_RELACIONADO_SPEC,
}];

static INGRESOS_HIDROCARBUROS_SPEC: ElementSpec = ElementSpec {
    name: "ieeh:IngresosHidrocarburos",
    namespace: NAMESPACE,
    rust_type: "IngresosHidrocarburos",
    documentation: "Complemento para incorporar la información sobre Ingresos atribuibles a los Integrantes de un consorcio derivados de la contraprestación de un contrato de exploración o extracción de hidrocarburos.",
    attributes: &INGRESOS_HIDROCARBUROS_ATTRIBUTES,
    children: &INGRESOS_HIDROCARBUROS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<IngresosHidrocarburos>,
};

define_element! {
    /// Nodo `ieeh:DocumentoRelacionado` (Ingresos de Hidrocarburos 1.0).
    ///
    /// Nodo requerido para expresar la información del documento relacionado al ingreso.
    ///
    /// Se usa dentro de: [`IngresosHidrocarburos`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `FolioFiscalVinculado` | requerido | `xs:string`; longitud 36; patrón `[a-f0-9A-F]{8}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{12}` | Atributo requerido para expresar el folio fiscal del CFDI expedido por el operador del consorcio al FMP. |
    /// | `FechaFolioFiscalVinculado` | requerido | `xs:date`; patrón `([0-9]{4})-(0[1-9]\|1[0-2])-(0[1-9]\|[12][0-9]\|3[01])` | Atributo requerido para expresar la fecha del CFDI expedido por el operador del consorcio al FMP. Se expresa en la forma aaaa-mm-dd, de acuerdo con la especificación ISO 8601. |
    /// | `Mes` | requerido | `catCEH:Meses` (catálogo) | Atributo requerido para expresar el mes que corresponda al CFDI expedido por el operador del consorcio al FMP. |
    pub struct DocumentoRelacionado = "ieeh:DocumentoRelacionado";
    spec = DOCUMENTO_RELACIONADO_SPEC, attributes = &DOCUMENTO_RELACIONADO_ATTRIBUTES, children = &[];
}

static DOCUMENTO_RELACIONADO_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "FolioFiscalVinculado",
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
        documentation: "Atributo requerido para expresar el folio fiscal del CFDI expedido por el operador del consorcio al FMP.",
    },
    AttributeSpec {
        name: "FechaFolioFiscalVinculado",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:date",
            patterns: &["([0-9]{4})-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la fecha del CFDI expedido por el operador del consorcio al FMP. Se expresa en la forma aaaa-mm-dd, de acuerdo con la especificación ISO 8601.",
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
        documentation: "Atributo requerido para expresar el mes que corresponda al CFDI expedido por el operador del consorcio al FMP.",
    },
];

static DOCUMENTO_RELACIONADO_SPEC: ElementSpec = ElementSpec {
    name: "ieeh:DocumentoRelacionado",
    namespace: NAMESPACE,
    rust_type: "DocumentoRelacionado",
    documentation: "Nodo requerido para expresar la información del documento relacionado al ingreso.",
    attributes: &DOCUMENTO_RELACIONADO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DocumentoRelacionado>,
};
