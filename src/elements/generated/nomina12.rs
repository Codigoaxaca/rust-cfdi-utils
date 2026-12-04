// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Nómina 1.2.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/nomina/nomina12.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/nomina12` |
//! | Prefijo | `nomina12` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/nomina/nomina12.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`Nomina`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Nómina 1.2.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/nomina12";
/// Prefijo canónico del SAT para Nómina 1.2.
pub const PREFIX: &str = "nomina12";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/sitio_internet/cfd/nomina/nomina12.xsd";

/// Metadatos del esquema de Nómina 1.2.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "nomina12",
    title: "Nómina 1.2",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&NOMINA_SPEC],
};

define_element! {
    /// Nodo `nomina12:Nomina` (Nómina 1.2).
    ///
    /// Complemento para incorporar al Comprobante Fiscal Digital por Internet (CFDI) la información que ampara conceptos de ingresos por salarios, la prestación de un servicio personal subordinado o conceptos asimilados a salarios (Nómina).
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:nomina12="http://www.sat.gob.mx/nomina12"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/nomina12 http://www.sat.gob.mx/sitio_internet/cfd/nomina/nomina12.xsd"`
    /// - `Version="1.2"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.2` | `xs:string` | Atributo requerido para la expresión de la versión del complemento. |
    /// | `TipoNomina` | requerido | `catNomina:c_TipoNomina` (catálogo) | Atributo requerido para indicar el tipo de nómina, puede ser O= Nómina ordinaria o E= Nómina extraordinaria. |
    /// | `FechaPago` | requerido | `tdCFDI:t_Fecha` (`xs:date`); patrón `((19\|20)[0-9][0-9])-(0[1-9]\|1[0-2])-(0[1-9]\|[12][0-9]\|3[01])` | Atributo requerido para la expresión de la fecha efectiva de erogación del gasto. Se expresa en la forma AAAA-MM-DD, de acuerdo con la especificación ISO 8601. |
    /// | `FechaInicialPago` | requerido | `tdCFDI:t_Fecha` (`xs:date`); patrón `((19\|20)[0-9][0-9])-(0[1-9]\|1[0-2])-(0[1-9]\|[12][0-9]\|3[01])` | Atributo requerido para la expresión de la fecha inicial del período de pago. Se expresa en la forma AAAA-MM-DD, de acuerdo con la especificación ISO 8601. |
    /// | `FechaFinalPago` | requerido | `tdCFDI:t_Fecha` (`xs:date`); patrón `((19\|20)[0-9][0-9])-(0[1-9]\|1[0-2])-(0[1-9]\|[12][0-9]\|3[01])` | Atributo requerido para la expresión de la fecha final del período de pago. Se expresa en la forma AAAA-MM-DD, de acuerdo con la especificación ISO 8601. |
    /// | `NumDiasPagados` | requerido | `xs:decimal`; hasta 3 decimales; mínimo `0.001`; máximo `36160.000`; patrón `(([1-9][0-9]{0,4})\|[0])(.[0-9]{3})?` | Atributo requerido para la expresión del número o la fracción de días pagados. |
    /// | `TotalPercepciones` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para representar la suma de las percepciones. |
    /// | `TotalDeducciones` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para representar la suma de las deducciones aplicables. |
    /// | `TotalOtrosPagos` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para representar la suma de otros pagos. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `nomina12:Emisor` | opcional | [`Emisor`] |
    /// | `nomina12:Receptor` | requerido | [`Receptor`] |
    /// | `nomina12:Percepciones` | opcional | [`Percepciones`] |
    /// | `nomina12:Deducciones` | opcional | [`Deducciones`] |
    /// | `nomina12:OtrosPagos` | opcional | [`OtrosPagos`] |
    /// | `nomina12:Incapacidades` | opcional | [`Incapacidades`] |
    pub struct Nomina = "nomina12:Nomina";
    order = [
        "nomina12:Emisor",
        "nomina12:Receptor",
        "nomina12:Percepciones",
        "nomina12:Deducciones",
        "nomina12:OtrosPagos",
        "nomina12:Incapacidades",
    ];
    fixed = [
        ("xmlns:nomina12", "http://www.sat.gob.mx/nomina12"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/nomina12 http://www.sat.gob.mx/sitio_internet/cfd/nomina/nomina12.xsd"),
        ("Version", "1.2"),
    ];
    spec = NOMINA_SPEC, attributes = &NOMINA_ATTRIBUTES, children = &NOMINA_CHILDREN;
}

impl Nomina {
    /// Nodo hijo `nomina12:Emisor` (opcional), si existe.
    ///
    /// Nodo condicional para expresar la información del contribuyente emisor del comprobante de nómina.
    pub fn emisor(&self) -> Option<&Emisor> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `nomina12:Emisor`, creándolo si no existe.
    pub fn emisor_mut(&mut self) -> &mut Emisor {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `nomina12:Emisor`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para expresar la información del contribuyente emisor del comprobante de nómina.
    pub fn add_emisor(&mut self, attributes: impl IntoAttributes) -> &mut Emisor {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `nomina12:Receptor` (requerido), si existe.
    ///
    /// Nodo requerido para precisar la información del contribuyente receptor del comprobante de nómina.
    pub fn receptor(&self) -> Option<&Receptor> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `nomina12:Receptor`, creándolo si no existe.
    pub fn receptor_mut(&mut self) -> &mut Receptor {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `nomina12:Receptor`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para precisar la información del contribuyente receptor del comprobante de nómina.
    pub fn add_receptor(&mut self, attributes: impl IntoAttributes) -> &mut Receptor {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `nomina12:Percepciones` (opcional), si existe.
    ///
    /// Nodo condicional para expresar las percepciones aplicables.
    pub fn percepciones(&self) -> Option<&Percepciones> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `nomina12:Percepciones`, creándolo si no existe.
    pub fn percepciones_mut(&mut self) -> &mut Percepciones {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `nomina12:Percepciones`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para expresar las percepciones aplicables.
    pub fn add_percepciones(&mut self, attributes: impl IntoAttributes) -> &mut Percepciones {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `nomina12:Deducciones` (opcional), si existe.
    ///
    /// Nodo opcional para expresar las deducciones aplicables.
    pub fn deducciones(&self) -> Option<&Deducciones> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `nomina12:Deducciones`, creándolo si no existe.
    pub fn deducciones_mut(&mut self) -> &mut Deducciones {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `nomina12:Deducciones`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para expresar las deducciones aplicables.
    pub fn add_deducciones(&mut self, attributes: impl IntoAttributes) -> &mut Deducciones {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `nomina12:OtrosPagos` (opcional), si existe.
    ///
    /// Nodo condicional para expresar otros pagos aplicables.
    pub fn otros_pagos(&self) -> Option<&OtrosPagos> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `nomina12:OtrosPagos`, creándolo si no existe.
    pub fn otros_pagos_mut(&mut self) -> &mut OtrosPagos {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `nomina12:OtrosPagos`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para expresar otros pagos aplicables.
    pub fn add_otros_pagos(&mut self, attributes: impl IntoAttributes) -> &mut OtrosPagos {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `nomina12:Incapacidades` (opcional), si existe.
    ///
    /// Nodo condicional para expresar información de las incapacidades.
    pub fn incapacidades(&self) -> Option<&Incapacidades> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `nomina12:Incapacidades`, creándolo si no existe.
    pub fn incapacidades_mut(&mut self) -> &mut Incapacidades {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `nomina12:Incapacidades`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para expresar información de las incapacidades.
    pub fn add_incapacidades(&mut self, attributes: impl IntoAttributes) -> &mut Incapacidades {
        ElementChildren::single_child_with(self, attributes)
    }
}

static NOMINA_ATTRIBUTES: [AttributeSpec; 9] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("1.2"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la expresión de la versión del complemento.",
    },
    AttributeSpec {
        name: "TipoNomina",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catNomina:c_TipoNomina"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para indicar el tipo de nómina, puede ser O= Nómina ordinaria o E= Nómina extraordinaria.",
    },
    AttributeSpec {
        name: "FechaPago",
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
        documentation: "Atributo requerido para la expresión de la fecha efectiva de erogación del gasto. Se expresa en la forma AAAA-MM-DD, de acuerdo con la especificación ISO 8601.",
    },
    AttributeSpec {
        name: "FechaInicialPago",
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
        documentation: "Atributo requerido para la expresión de la fecha inicial del período de pago. Se expresa en la forma AAAA-MM-DD, de acuerdo con la especificación ISO 8601.",
    },
    AttributeSpec {
        name: "FechaFinalPago",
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
        documentation: "Atributo requerido para la expresión de la fecha final del período de pago. Se expresa en la forma AAAA-MM-DD, de acuerdo con la especificación ISO 8601.",
    },
    AttributeSpec {
        name: "NumDiasPagados",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            patterns: &["(([1-9][0-9]{0,4})|[0])(.[0-9]{3})?"],
            fraction_digits: Some(3),
            min_inclusive: Some("0.001"),
            max_inclusive: Some("36160.000"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la expresión del número o la fracción de días pagados.",
    },
    AttributeSpec {
        name: "TotalPercepciones",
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
        documentation: "Atributo condicional para representar la suma de las percepciones.",
    },
    AttributeSpec {
        name: "TotalDeducciones",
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
        documentation: "Atributo condicional para representar la suma de las deducciones aplicables.",
    },
    AttributeSpec {
        name: "TotalOtrosPagos",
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
        documentation: "Atributo condicional para representar la suma de otros pagos.",
    },
];

static NOMINA_CHILDREN: [ChildSpec; 6] = [
    ChildSpec {
        name: "nomina12:Emisor",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &EMISOR_SPEC,
    },
    ChildSpec {
        name: "nomina12:Receptor",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &RECEPTOR_SPEC,
    },
    ChildSpec {
        name: "nomina12:Percepciones",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &PERCEPCIONES_SPEC,
    },
    ChildSpec {
        name: "nomina12:Deducciones",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &DEDUCCIONES_SPEC,
    },
    ChildSpec {
        name: "nomina12:OtrosPagos",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &OTROS_PAGOS_SPEC,
    },
    ChildSpec {
        name: "nomina12:Incapacidades",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &INCAPACIDADES_SPEC,
    },
];

static NOMINA_SPEC: ElementSpec = ElementSpec {
    name: "nomina12:Nomina",
    namespace: NAMESPACE,
    rust_type: "Nomina",
    documentation: "Complemento para incorporar al Comprobante Fiscal Digital por Internet (CFDI) la información que ampara conceptos de ingresos por salarios, la prestación de un servicio personal subordinado o conceptos asimilados a salarios (Nómina).",
    attributes: &NOMINA_ATTRIBUTES,
    children: &NOMINA_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Nomina>,
};

define_element! {
    /// Nodo `nomina12:Emisor` (Nómina 1.2).
    ///
    /// Nodo condicional para expresar la información del contribuyente emisor del comprobante de nómina.
    ///
    /// Se usa dentro de: [`Nomina`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Curp` | opcional | `tdCFDI:t_CURP` (`xs:string`); longitud 18; patrón `[A-Z][AEIOUX][A-Z]{2}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[MHX]([ABCMTZ]S\|[BCJMOT]C\|[CNPST]L\|[GNQ]T\|[GQS]R\|C[MH]\|[MY]N\|[DH]G\|NE\|VZ\|DF\|SP)[BCDFGHJ-NP-TV-Z]{3}[0-9A-Z][0-9]` | Atributo condicional para expresar la CURP del emisor del comprobante de nómina cuando es una persona física. |
    /// | `RegistroPatronal` | opcional | `xs:string`; longitud de 1 a 20; patrón `[^\|]{1,20}` | Atributo condicional para expresar el registro patronal, clave de ramo - pagaduría o la que le asigne la institución de seguridad social al patrón, a 20 posiciones máximo. Se debe ingresar cuando se cuente con él, o se esté obligado conforme a otras disposiciones distintas a las fiscales. |
    /// | `RfcPatronOrigen` | opcional | `tdCFDI:t_RFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z&Ñ]{3,4}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[A-Z0-9]{2}[0-9A]` | Atributo opcional para expresar el RFC de la persona que fungió como patrón cuando el pago al trabajador se realice a través de un tercero como vehículo o herramienta de pago. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `nomina12:EntidadSNCF` | opcional | [`EntidadSNCF`] |
    pub struct Emisor = "nomina12:Emisor";
    order = [
        "nomina12:EntidadSNCF",
    ];
    spec = EMISOR_SPEC, attributes = &EMISOR_ATTRIBUTES, children = &EMISOR_CHILDREN;
}

impl Emisor {
    /// Nodo hijo `nomina12:EntidadSNCF` (opcional), si existe.
    ///
    /// Nodo condicional para que las entidades adheridas al Sistema Nacional de Coordinación Fiscal realicen la identificación del origen de los recursos utilizados en el pago de nómina del personal que presta o desempeña un servicio personal subordinado en las dependencias de la entidad federativa, del municipio o demarcación territorial de la Ciudad de México, así como en sus respectivos organismos autónomos y entidades paraestatales y paramunicipales
    pub fn entidad_sncf(&self) -> Option<&EntidadSNCF> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `nomina12:EntidadSNCF`, creándolo si no existe.
    pub fn entidad_sncf_mut(&mut self) -> &mut EntidadSNCF {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `nomina12:EntidadSNCF`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para que las entidades adheridas al Sistema Nacional de Coordinación Fiscal realicen la identificación del origen de los recursos utilizados en el pago de nómina del personal que presta o desempeña un servicio personal subordinado en las dependencias de la entidad federativa, del municipio o demarcación territorial de la Ciudad de México, así como en sus respectivos organismos autónomos y entidades paraestatales y paramunicipales
    pub fn add_entidad_sncf(&mut self, attributes: impl IntoAttributes) -> &mut EntidadSNCF {
        ElementChildren::single_child_with(self, attributes)
    }
}

static EMISOR_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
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
        documentation: "Atributo condicional para expresar la CURP del emisor del comprobante de nómina cuando es una persona física.",
    },
    AttributeSpec {
        name: "RegistroPatronal",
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
        documentation: "Atributo condicional para expresar el registro patronal, clave de ramo - pagaduría o la que le asigne la institución de seguridad social al patrón, a 20 posiciones máximo. Se debe ingresar cuando se cuente con él, o se esté obligado conforme a otras disposiciones distintas a las fiscales.",
    },
    AttributeSpec {
        name: "RfcPatronOrigen",
        required: false,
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
        documentation: "Atributo opcional para expresar el RFC de la persona que fungió como patrón cuando el pago al trabajador se realice a través de un tercero como vehículo o herramienta de pago.",
    },
];

static EMISOR_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "nomina12:EntidadSNCF",
    min_occurs: 0,
    max_occurs: Some(1),
    choice: None,
    element: &ENTIDAD_SNCF_SPEC,
}];

static EMISOR_SPEC: ElementSpec = ElementSpec {
    name: "nomina12:Emisor",
    namespace: NAMESPACE,
    rust_type: "Emisor",
    documentation: "Nodo condicional para expresar la información del contribuyente emisor del comprobante de nómina.",
    attributes: &EMISOR_ATTRIBUTES,
    children: &EMISOR_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Emisor>,
};

define_element! {
    /// Nodo `nomina12:Receptor` (Nómina 1.2).
    ///
    /// Nodo requerido para precisar la información del contribuyente receptor del comprobante de nómina.
    ///
    /// Se usa dentro de: [`Nomina`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Curp` | requerido | `tdCFDI:t_CURP` (`xs:string`); longitud 18; patrón `[A-Z][AEIOUX][A-Z]{2}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[MHX]([ABCMTZ]S\|[BCJMOT]C\|[CNPST]L\|[GNQ]T\|[GQS]R\|C[MH]\|[MY]N\|[DH]G\|NE\|VZ\|DF\|SP)[BCDFGHJ-NP-TV-Z]{3}[0-9A-Z][0-9]` | Atributo requerido para expresar la CURP del receptor del comprobante de nómina. |
    /// | `NumSeguridadSocial` | opcional | `xs:string`; longitud de 1 a 15; patrón `[0-9]{1,15}` | Atributo condicional para expresar el número de seguridad social del trabajador. Se debe ingresar cuando se cuente con él, o se esté obligado conforme a otras disposiciones distintas a las fiscales. |
    /// | `FechaInicioRelLaboral` | opcional | `tdCFDI:t_Fecha` (`xs:date`); patrón `((19\|20)[0-9][0-9])-(0[1-9]\|1[0-2])-(0[1-9]\|[12][0-9]\|3[01])` | Atributo condicional para expresar la fecha de inicio de la relación laboral entre el empleador y el empleado. Se expresa en la forma AAAA-MM-DD, de acuerdo con la especificación ISO 8601. Se debe ingresar cuando se cuente con él, o se esté obligado conforme a otras disposiciones distintas a las fiscales. |
    /// | `Antigüedad` | opcional | `xs:string`; patrón `P(([1-9][0-9]{0,3})\|0)W\|P([1-9][0-9]?Y)?(([1-9]\|1[012])M)?(0\|[1-9]\|[12][0-9]\|3[01])D` | Atributo condicional para expresar el número de semanas o el periodo de años, meses y días que el empleado ha mantenido relación laboral con el empleador. Se debe ingresar cuando se cuente con él, o se esté obligado conforme a otras disposiciones distintas a las fiscales. |
    /// | `TipoContrato` | requerido | `catNomina:c_TipoContrato` (catálogo) | Atributo requerido para expresar el tipo de contrato que tiene el trabajador. |
    /// | `Sindicalizado` | opcional | `xs:string`; valores: `Sí`, `No` | Atributo opcional para indicar si el trabajador está asociado a un sindicato. Si se omite se asume que no está asociado a algún sindicato. |
    /// | `TipoJornada` | opcional | `catNomina:c_TipoJornada` (catálogo) | Atributo condicional para expresar el tipo de jornada que cubre el trabajador. Se debe ingresar cuando se esté obligado conforme a otras disposiciones distintas a las fiscales. |
    /// | `TipoRegimen` | requerido | `catNomina:c_TipoRegimen` (catálogo) | Atributo requerido para la expresión de la clave del régimen por el cual se tiene contratado al trabajador. |
    /// | `NumEmpleado` | requerido | `xs:string`; longitud de 1 a 15; patrón `[^\|]{1,15}` | Atributo requerido para expresar el número de empleado de 1 a 15 posiciones. |
    /// | `Departamento` | opcional | `xs:string`; longitud de 1 a 100; patrón `[^\|]{1,100}` | Atributo opcional para la expresión del departamento o área a la que pertenece el trabajador. |
    /// | `Puesto` | opcional | `xs:string`; longitud de 1 a 100; patrón `[^\|]{1,100}` | Atributo opcional para la expresión del puesto asignado al empleado o actividad que realiza. |
    /// | `RiesgoPuesto` | opcional | `catNomina:c_RiesgoPuesto` (catálogo) | Atributo opcional para expresar la clave conforme a la Clase en que deben inscribirse los patrones, de acuerdo con las actividades que desempeñan sus trabajadores, según lo previsto en el artículo 196 del Reglamento en Materia de Afiliación Clasificación de Empresas, Recaudación y Fiscalización, o conforme con la normatividad del Instituto de Seguridad Social del trabajador. Se debe ingresar cuando se cuente con él, o se esté obligado conforme a otras disposiciones distintas a las fiscales. |
    /// | `PeriodicidadPago` | requerido | `catNomina:c_PeriodicidadPago` (catálogo) | Atributo requerido para la forma en que se establece el pago del salario. |
    /// | `Banco` | opcional | `catNomina:c_Banco` (catálogo) | Atributo condicional para la expresión de la clave del Banco conforme al catálogo, donde se realiza el depósito de nómina. |
    /// | `CuentaBancaria` | opcional | `tdCFDI:t_CuentaBancaria` (`xs:integer`); patrón `[0-9]{10,18}` | Atributo condicional para la expresión de la cuenta bancaria a 11 posiciones o número de teléfono celular a 10 posiciones o número de tarjeta de crédito, débito o servicios a 15 ó 16 posiciones o la CLABE a 18 posiciones o número de monedero electrónico, donde se realiza el depósito de nómina. |
    /// | `SalarioBaseCotApor` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo opcional para expresar la retribución otorgada al trabajador, que se integra por los pagos hechos en efectivo por cuota diaria, gratificaciones, percepciones, alimentación, habitación, primas, comisiones, prestaciones en especie y cualquiera otra cantidad o prestación que se entregue al trabajador por su trabajo, sin considerar los conceptos que se excluyen de conformidad con el Artículo 27 de la Ley del Seguro Social, o la integración de los pagos conforme la normatividad del Instituto de Seguridad Social del trabajador. (Se emplea para pagar las cuotas y aportaciones de Seguridad Social). Se debe ingresar cuando se esté obligado conforme a otras disposiciones distintas a las fiscales. |
    /// | `SalarioDiarioIntegrado` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo opcional para expresar el salario que se integra con los pagos hechos en efectivo por cuota diaria, gratificaciones, percepciones, habitación, primas, comisiones, prestaciones en especie y cualquier otra cantidad o prestación que se entregue al trabajador por su trabajo, de conformidad con el Art. 84 de la Ley Federal del Trabajo. (Se utiliza para el cálculo de las indemnizaciones). Se debe ingresar cuando se esté obligado conforme a otras disposiciones distintas a las fiscales. |
    /// | `ClaveEntFed` | requerido | `catCFDI:c_Estado` (catálogo) | Atributo requerido para expresar la clave de la entidad federativa en donde el receptor del recibo prestó el servicio. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `nomina12:SubContratacion` | 0 o más | [`SubContratacion`] |
    pub struct Receptor = "nomina12:Receptor";
    order = [
        "nomina12:SubContratacion",
    ];
    spec = RECEPTOR_SPEC, attributes = &RECEPTOR_ATTRIBUTES, children = &RECEPTOR_CHILDREN;
}

impl Receptor {
    /// Agrega un nuevo nodo hijo `nomina12:SubContratacion` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para expresar la lista de las personas que los subcontrataron.
    pub fn add_sub_contratacion(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut SubContratacion {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `nomina12:SubContratacion`, uno por cada conjunto de atributos.
    pub fn multi_sub_contratacion<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_sub_contratacion(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `nomina12:SubContratacion`.
    pub fn iter_sub_contratacion(&self) -> impl Iterator<Item = &SubContratacion> {
        self.node().elements::<SubContratacion>()
    }
}

static RECEPTOR_ATTRIBUTES: [AttributeSpec; 18] = [
    AttributeSpec {
        name: "Curp",
        required: true,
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
        documentation: "Atributo requerido para expresar la CURP del receptor del comprobante de nómina.",
    },
    AttributeSpec {
        name: "NumSeguridadSocial",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[0-9]{1,15}"],
            min_length: Some(1),
            max_length: Some(15),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el número de seguridad social del trabajador. Se debe ingresar cuando se cuente con él, o se esté obligado conforme a otras disposiciones distintas a las fiscales.",
    },
    AttributeSpec {
        name: "FechaInicioRelLaboral",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Fecha"),
            base: "xs:date",
            patterns: &["((19|20)[0-9][0-9])-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar la fecha de inicio de la relación laboral entre el empleador y el empleado. Se expresa en la forma AAAA-MM-DD, de acuerdo con la especificación ISO 8601. Se debe ingresar cuando se cuente con él, o se esté obligado conforme a otras disposiciones distintas a las fiscales.",
    },
    AttributeSpec {
        name: "Antigüedad",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &[
                "P(([1-9][0-9]{0,3})|0)W|P([1-9][0-9]?Y)?(([1-9]|1[012])M)?(0|[1-9]|[12][0-9]|3[01])D",
            ],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el número de semanas o el periodo de años, meses y días que el empleado ha mantenido relación laboral con el empleador. Se debe ingresar cuando se cuente con él, o se esté obligado conforme a otras disposiciones distintas a las fiscales.",
    },
    AttributeSpec {
        name: "TipoContrato",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catNomina:c_TipoContrato"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el tipo de contrato que tiene el trabajador.",
    },
    AttributeSpec {
        name: "Sindicalizado",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["Sí", "No"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para indicar si el trabajador está asociado a un sindicato. Si se omite se asume que no está asociado a algún sindicato.",
    },
    AttributeSpec {
        name: "TipoJornada",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catNomina:c_TipoJornada"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el tipo de jornada que cubre el trabajador. Se debe ingresar cuando se esté obligado conforme a otras disposiciones distintas a las fiscales.",
    },
    AttributeSpec {
        name: "TipoRegimen",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catNomina:c_TipoRegimen"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la expresión de la clave del régimen por el cual se tiene contratado al trabajador.",
    },
    AttributeSpec {
        name: "NumEmpleado",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,15}"],
            min_length: Some(1),
            max_length: Some(15),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el número de empleado de 1 a 15 posiciones.",
    },
    AttributeSpec {
        name: "Departamento",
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
        documentation: "Atributo opcional para la expresión del departamento o área a la que pertenece el trabajador.",
    },
    AttributeSpec {
        name: "Puesto",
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
        documentation: "Atributo opcional para la expresión del puesto asignado al empleado o actividad que realiza.",
    },
    AttributeSpec {
        name: "RiesgoPuesto",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catNomina:c_RiesgoPuesto"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar la clave conforme a la Clase en que deben inscribirse los patrones, de acuerdo con las actividades que desempeñan sus trabajadores, según lo previsto en el artículo 196 del Reglamento en Materia de Afiliación Clasificación de Empresas, Recaudación y Fiscalización, o conforme con la normatividad del Instituto de Seguridad Social del trabajador. Se debe ingresar cuando se cuente con él, o se esté obligado conforme a otras disposiciones distintas a las fiscales.",
    },
    AttributeSpec {
        name: "PeriodicidadPago",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catNomina:c_PeriodicidadPago"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la forma en que se establece el pago del salario.",
    },
    AttributeSpec {
        name: "Banco",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catNomina:c_Banco"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para la expresión de la clave del Banco conforme al catálogo, donde se realiza el depósito de nómina.",
    },
    AttributeSpec {
        name: "CuentaBancaria",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_CuentaBancaria"),
            base: "xs:integer",
            patterns: &["[0-9]{10,18}"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para la expresión de la cuenta bancaria a 11 posiciones o número de teléfono celular a 10 posiciones o número de tarjeta de crédito, débito o servicios a 15 ó 16 posiciones o la CLABE a 18 posiciones o número de monedero electrónico, donde se realiza el depósito de nómina.",
    },
    AttributeSpec {
        name: "SalarioBaseCotApor",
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
        documentation: "Atributo opcional para expresar la retribución otorgada al trabajador, que se integra por los pagos hechos en efectivo por cuota diaria, gratificaciones, percepciones, alimentación, habitación, primas, comisiones, prestaciones en especie y cualquiera otra cantidad o prestación que se entregue al trabajador por su trabajo, sin considerar los conceptos que se excluyen de conformidad con el Artículo 27 de la Ley del Seguro Social, o la integración de los pagos conforme la normatividad del Instituto de Seguridad Social del trabajador. (Se emplea para pagar las cuotas y aportaciones de Seguridad Social). Se debe ingresar cuando se esté obligado conforme a otras disposiciones distintas a las fiscales.",
    },
    AttributeSpec {
        name: "SalarioDiarioIntegrado",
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
        documentation: "Atributo opcional para expresar el salario que se integra con los pagos hechos en efectivo por cuota diaria, gratificaciones, percepciones, habitación, primas, comisiones, prestaciones en especie y cualquier otra cantidad o prestación que se entregue al trabajador por su trabajo, de conformidad con el Art. 84 de la Ley Federal del Trabajo. (Se utiliza para el cálculo de las indemnizaciones). Se debe ingresar cuando se esté obligado conforme a otras disposiciones distintas a las fiscales.",
    },
    AttributeSpec {
        name: "ClaveEntFed",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Estado"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave de la entidad federativa en donde el receptor del recibo prestó el servicio.",
    },
];

static RECEPTOR_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "nomina12:SubContratacion",
    min_occurs: 0,
    max_occurs: None,
    choice: None,
    element: &SUB_CONTRATACION_SPEC,
}];

static RECEPTOR_SPEC: ElementSpec = ElementSpec {
    name: "nomina12:Receptor",
    namespace: NAMESPACE,
    rust_type: "Receptor",
    documentation: "Nodo requerido para precisar la información del contribuyente receptor del comprobante de nómina.",
    attributes: &RECEPTOR_ATTRIBUTES,
    children: &RECEPTOR_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Receptor>,
};

define_element! {
    /// Nodo `nomina12:Percepciones` (Nómina 1.2).
    ///
    /// Nodo condicional para expresar las percepciones aplicables.
    ///
    /// Se usa dentro de: [`Nomina`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TotalSueldos` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para expresar el total de percepciones brutas (gravadas y exentas) por sueldos y salarios y conceptos asimilados a salarios. |
    /// | `TotalSeparacionIndemnizacion` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para expresar el importe exento y gravado de las claves tipo percepción 022 Prima por Antigüedad, 023 Pagos por separación y 025 Indemnizaciones. |
    /// | `TotalJubilacionPensionRetiro` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para expresar el importe exento y gravado de las claves tipo percepción 039 Jubilaciones, pensiones o haberes de retiro en una exhibición y 044 Jubilaciones, pensiones o haberes de retiro en parcialidades. |
    /// | `TotalGravado` | requerido | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo requerido para expresar el total de percepciones gravadas que se relacionan en el comprobante. |
    /// | `TotalExento` | requerido | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo requerido para expresar el total de percepciones exentas que se relacionan en el comprobante. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `nomina12:Percepcion` | 1 o más | [`Percepcion`] |
    /// | `nomina12:JubilacionPensionRetiro` | opcional | [`JubilacionPensionRetiro`] |
    /// | `nomina12:SeparacionIndemnizacion` | opcional | [`SeparacionIndemnizacion`] |
    pub struct Percepciones = "nomina12:Percepciones";
    order = [
        "nomina12:Percepcion",
        "nomina12:JubilacionPensionRetiro",
        "nomina12:SeparacionIndemnizacion",
    ];
    spec = PERCEPCIONES_SPEC, attributes = &PERCEPCIONES_ATTRIBUTES, children = &PERCEPCIONES_CHILDREN;
}

impl Percepciones {
    /// Agrega un nuevo nodo hijo `nomina12:Percepcion` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar la información detallada de una percepción
    pub fn add_percepcion(&mut self, attributes: impl IntoAttributes) -> &mut Percepcion {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `nomina12:Percepcion`, uno por cada conjunto de atributos.
    pub fn multi_percepcion<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_percepcion(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `nomina12:Percepcion`.
    pub fn iter_percepcion(&self) -> impl Iterator<Item = &Percepcion> {
        self.node().elements::<Percepcion>()
    }

    /// Nodo hijo `nomina12:JubilacionPensionRetiro` (opcional), si existe.
    ///
    /// Nodo condicional para expresar la información detallada de pagos por jubilación, pensiones o haberes de retiro.
    pub fn jubilacion_pension_retiro(&self) -> Option<&JubilacionPensionRetiro> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `nomina12:JubilacionPensionRetiro`, creándolo si no existe.
    pub fn jubilacion_pension_retiro_mut(&mut self) -> &mut JubilacionPensionRetiro {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `nomina12:JubilacionPensionRetiro`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para expresar la información detallada de pagos por jubilación, pensiones o haberes de retiro.
    pub fn add_jubilacion_pension_retiro(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut JubilacionPensionRetiro {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `nomina12:SeparacionIndemnizacion` (opcional), si existe.
    ///
    /// Nodo condicional para expresar la información detallada de otros pagos por separación.
    pub fn separacion_indemnizacion(&self) -> Option<&SeparacionIndemnizacion> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `nomina12:SeparacionIndemnizacion`, creándolo si no existe.
    pub fn separacion_indemnizacion_mut(&mut self) -> &mut SeparacionIndemnizacion {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `nomina12:SeparacionIndemnizacion`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para expresar la información detallada de otros pagos por separación.
    pub fn add_separacion_indemnizacion(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut SeparacionIndemnizacion {
        ElementChildren::single_child_with(self, attributes)
    }
}

static PERCEPCIONES_ATTRIBUTES: [AttributeSpec; 5] = [
    AttributeSpec {
        name: "TotalSueldos",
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
        documentation: "Atributo condicional para expresar el total de percepciones brutas (gravadas y exentas) por sueldos y salarios y conceptos asimilados a salarios.",
    },
    AttributeSpec {
        name: "TotalSeparacionIndemnizacion",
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
        documentation: "Atributo condicional para expresar el importe exento y gravado de las claves tipo percepción 022 Prima por Antigüedad, 023 Pagos por separación y 025 Indemnizaciones.",
    },
    AttributeSpec {
        name: "TotalJubilacionPensionRetiro",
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
        documentation: "Atributo condicional para expresar el importe exento y gravado de las claves tipo percepción 039 Jubilaciones, pensiones o haberes de retiro en una exhibición y 044 Jubilaciones, pensiones o haberes de retiro en parcialidades.",
    },
    AttributeSpec {
        name: "TotalGravado",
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
        documentation: "Atributo requerido para expresar el total de percepciones gravadas que se relacionan en el comprobante.",
    },
    AttributeSpec {
        name: "TotalExento",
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
        documentation: "Atributo requerido para expresar el total de percepciones exentas que se relacionan en el comprobante.",
    },
];

static PERCEPCIONES_CHILDREN: [ChildSpec; 3] = [
    ChildSpec {
        name: "nomina12:Percepcion",
        min_occurs: 1,
        max_occurs: None,
        choice: None,
        element: &PERCEPCION_SPEC,
    },
    ChildSpec {
        name: "nomina12:JubilacionPensionRetiro",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &JUBILACION_PENSION_RETIRO_SPEC,
    },
    ChildSpec {
        name: "nomina12:SeparacionIndemnizacion",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &SEPARACION_INDEMNIZACION_SPEC,
    },
];

static PERCEPCIONES_SPEC: ElementSpec = ElementSpec {
    name: "nomina12:Percepciones",
    namespace: NAMESPACE,
    rust_type: "Percepciones",
    documentation: "Nodo condicional para expresar las percepciones aplicables.",
    attributes: &PERCEPCIONES_ATTRIBUTES,
    children: &PERCEPCIONES_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Percepciones>,
};

define_element! {
    /// Nodo `nomina12:Deducciones` (Nómina 1.2).
    ///
    /// Nodo opcional para expresar las deducciones aplicables.
    ///
    /// Se usa dentro de: [`Nomina`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TotalOtrasDeducciones` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para expresar el total de deducciones que se relacionan en el comprobante, donde la clave de tipo de deducción sea distinta a la 002 correspondiente a ISR. |
    /// | `TotalImpuestosRetenidos` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para expresar el total de los impuestos federales retenidos, es decir, donde la clave de tipo de deducción sea 002 correspondiente a ISR. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `nomina12:Deduccion` | 1 o más | [`Deduccion`] |
    pub struct Deducciones = "nomina12:Deducciones";
    order = [
        "nomina12:Deduccion",
    ];
    spec = DEDUCCIONES_SPEC, attributes = &DEDUCCIONES_ATTRIBUTES, children = &DEDUCCIONES_CHILDREN;
}

impl Deducciones {
    /// Agrega un nuevo nodo hijo `nomina12:Deduccion` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar la información detallada de una deducción.
    pub fn add_deduccion(&mut self, attributes: impl IntoAttributes) -> &mut Deduccion {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `nomina12:Deduccion`, uno por cada conjunto de atributos.
    pub fn multi_deduccion<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_deduccion(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `nomina12:Deduccion`.
    pub fn iter_deduccion(&self) -> impl Iterator<Item = &Deduccion> {
        self.node().elements::<Deduccion>()
    }
}

static DEDUCCIONES_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "TotalOtrasDeducciones",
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
        documentation: "Atributo condicional para expresar el total de deducciones que se relacionan en el comprobante, donde la clave de tipo de deducción sea distinta a la 002 correspondiente a ISR.",
    },
    AttributeSpec {
        name: "TotalImpuestosRetenidos",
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
        documentation: "Atributo condicional para expresar el total de los impuestos federales retenidos, es decir, donde la clave de tipo de deducción sea 002 correspondiente a ISR.",
    },
];

static DEDUCCIONES_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "nomina12:Deduccion",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &DEDUCCION_SPEC,
}];

static DEDUCCIONES_SPEC: ElementSpec = ElementSpec {
    name: "nomina12:Deducciones",
    namespace: NAMESPACE,
    rust_type: "Deducciones",
    documentation: "Nodo opcional para expresar las deducciones aplicables.",
    attributes: &DEDUCCIONES_ATTRIBUTES,
    children: &DEDUCCIONES_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Deducciones>,
};

define_element! {
    /// Nodo `nomina12:OtrosPagos` (Nómina 1.2).
    ///
    /// Nodo condicional para expresar otros pagos aplicables.
    ///
    /// Se usa dentro de: [`Nomina`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `nomina12:OtroPago` | 1 o más | [`OtroPago`] |
    pub struct OtrosPagos = "nomina12:OtrosPagos";
    order = [
        "nomina12:OtroPago",
    ];
    spec = OTROS_PAGOS_SPEC, attributes = &[], children = &OTROS_PAGOS_CHILDREN;
}

impl OtrosPagos {
    /// Agrega un nuevo nodo hijo `nomina12:OtroPago` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar la información detallada del otro pago.
    pub fn add_otro_pago(&mut self, attributes: impl IntoAttributes) -> &mut OtroPago {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `nomina12:OtroPago`, uno por cada conjunto de atributos.
    pub fn multi_otro_pago<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_otro_pago(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `nomina12:OtroPago`.
    pub fn iter_otro_pago(&self) -> impl Iterator<Item = &OtroPago> {
        self.node().elements::<OtroPago>()
    }
}

static OTROS_PAGOS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "nomina12:OtroPago",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &OTRO_PAGO_SPEC,
}];

static OTROS_PAGOS_SPEC: ElementSpec = ElementSpec {
    name: "nomina12:OtrosPagos",
    namespace: NAMESPACE,
    rust_type: "OtrosPagos",
    documentation: "Nodo condicional para expresar otros pagos aplicables.",
    attributes: &[],
    children: &OTROS_PAGOS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<OtrosPagos>,
};

define_element! {
    /// Nodo `nomina12:Incapacidades` (Nómina 1.2).
    ///
    /// Nodo condicional para expresar información de las incapacidades.
    ///
    /// Se usa dentro de: [`Nomina`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `nomina12:Incapacidad` | 1 o más | [`Incapacidad`] |
    pub struct Incapacidades = "nomina12:Incapacidades";
    order = [
        "nomina12:Incapacidad",
    ];
    spec = INCAPACIDADES_SPEC, attributes = &[], children = &INCAPACIDADES_CHILDREN;
}

impl Incapacidades {
    /// Agrega un nuevo nodo hijo `nomina12:Incapacidad` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar información de las incapacidades.
    pub fn add_incapacidad(&mut self, attributes: impl IntoAttributes) -> &mut Incapacidad {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `nomina12:Incapacidad`, uno por cada conjunto de atributos.
    pub fn multi_incapacidad<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_incapacidad(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `nomina12:Incapacidad`.
    pub fn iter_incapacidad(&self) -> impl Iterator<Item = &Incapacidad> {
        self.node().elements::<Incapacidad>()
    }
}

static INCAPACIDADES_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "nomina12:Incapacidad",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &INCAPACIDAD_SPEC,
}];

static INCAPACIDADES_SPEC: ElementSpec = ElementSpec {
    name: "nomina12:Incapacidades",
    namespace: NAMESPACE,
    rust_type: "Incapacidades",
    documentation: "Nodo condicional para expresar información de las incapacidades.",
    attributes: &[],
    children: &INCAPACIDADES_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Incapacidades>,
};

define_element! {
    /// Nodo `nomina12:EntidadSNCF` (Nómina 1.2).
    ///
    /// Nodo condicional para que las entidades adheridas al Sistema Nacional de Coordinación Fiscal realicen la identificación del origen de los recursos utilizados en el pago de nómina del personal que presta o desempeña un servicio personal subordinado en las dependencias de la entidad federativa, del municipio o demarcación territorial de la Ciudad de México, así como en sus respectivos organismos autónomos y entidades paraestatales y paramunicipales
    ///
    /// Se usa dentro de: [`Emisor`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `OrigenRecurso` | requerido | `catNomina:c_OrigenRecurso` (catálogo) | Atributo requerido para identificar el origen del recurso utilizado para el pago de nómina del personal que presta o desempeña un servicio personal subordinado o asimilado a salarios en las dependencias. |
    /// | `MontoRecursoPropio` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para expresar el monto del recurso pagado con cargo a sus participaciones u otros ingresos locales (importe bruto de los ingresos propios, es decir total de gravados y exentos), cuando el origen es mixto. |
    pub struct EntidadSNCF = "nomina12:EntidadSNCF";
    spec = ENTIDAD_SNCF_SPEC, attributes = &ENTIDAD_SNCF_ATTRIBUTES, children = &[];
}

static ENTIDAD_SNCF_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "OrigenRecurso",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catNomina:c_OrigenRecurso"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para identificar el origen del recurso utilizado para el pago de nómina del personal que presta o desempeña un servicio personal subordinado o asimilado a salarios en las dependencias.",
    },
    AttributeSpec {
        name: "MontoRecursoPropio",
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
        documentation: "Atributo condicional para expresar el monto del recurso pagado con cargo a sus participaciones u otros ingresos locales (importe bruto de los ingresos propios, es decir total de gravados y exentos), cuando el origen es mixto.",
    },
];

static ENTIDAD_SNCF_SPEC: ElementSpec = ElementSpec {
    name: "nomina12:EntidadSNCF",
    namespace: NAMESPACE,
    rust_type: "EntidadSNCF",
    documentation: "Nodo condicional para que las entidades adheridas al Sistema Nacional de Coordinación Fiscal realicen la identificación del origen de los recursos utilizados en el pago de nómina del personal que presta o desempeña un servicio personal subordinado en las dependencias de la entidad federativa, del municipio o demarcación territorial de la Ciudad de México, así como en sus respectivos organismos autónomos y entidades paraestatales y paramunicipales",
    attributes: &ENTIDAD_SNCF_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<EntidadSNCF>,
};

define_element! {
    /// Nodo `nomina12:SubContratacion` (Nómina 1.2).
    ///
    /// Nodo condicional para expresar la lista de las personas que los subcontrataron.
    ///
    /// Se usa dentro de: [`Receptor`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `RfcLabora` | requerido | `tdCFDI:t_RFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z&Ñ]{3,4}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[A-Z0-9]{2}[0-9A]` | Atributo requerido para expresar el RFC de la persona que subcontrata. |
    /// | `PorcentajeTiempo` | requerido | `xs:decimal`; mínimo `0.001`; máximo `100.000`; patrón `[0-9]{1,3}(.([0-9]{1,3}))?` | Atributo requerido para expresar el porcentaje del tiempo que prestó sus servicios con el RFC que lo subcontrata. |
    pub struct SubContratacion = "nomina12:SubContratacion";
    spec = SUB_CONTRATACION_SPEC, attributes = &SUB_CONTRATACION_ATTRIBUTES, children = &[];
}

static SUB_CONTRATACION_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "RfcLabora",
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
        documentation: "Atributo requerido para expresar el RFC de la persona que subcontrata.",
    },
    AttributeSpec {
        name: "PorcentajeTiempo",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            patterns: &["[0-9]{1,3}(.([0-9]{1,3}))?"],
            min_inclusive: Some("0.001"),
            max_inclusive: Some("100.000"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el porcentaje del tiempo que prestó sus servicios con el RFC que lo subcontrata.",
    },
];

static SUB_CONTRATACION_SPEC: ElementSpec = ElementSpec {
    name: "nomina12:SubContratacion",
    namespace: NAMESPACE,
    rust_type: "SubContratacion",
    documentation: "Nodo condicional para expresar la lista de las personas que los subcontrataron.",
    attributes: &SUB_CONTRATACION_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<SubContratacion>,
};

define_element! {
    /// Nodo `nomina12:Percepcion` (Nómina 1.2).
    ///
    /// Nodo requerido para expresar la información detallada de una percepción
    ///
    /// Se usa dentro de: [`Percepciones`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TipoPercepcion` | requerido | `catNomina:c_TipoPercepcion` (catálogo) | Atributo requerido para expresar la Clave agrupadora bajo la cual se clasifica la percepción. |
    /// | `Clave` | requerido | `xs:string`; longitud de 3 a 15; patrón `[^\|]{3,15}` | Atributo requerido para expresar la clave de percepción de nómina propia de la contabilidad de cada patrón, puede conformarse desde 3 hasta 15 caracteres. |
    /// | `Concepto` | requerido | `xs:string`; longitud de 1 a 100; patrón `[^\|]{1,100}` | Atributo requerido para la descripción del concepto de percepción |
    /// | `ImporteGravado` | requerido | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo requerido, representa el importe gravado de un concepto de percepción. |
    /// | `ImporteExento` | requerido | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo requerido, representa el importe exento de un concepto de percepción. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `nomina12:AccionesOTitulos` | opcional | [`AccionesOTitulos`] |
    /// | `nomina12:HorasExtra` | 0 o más | [`HorasExtra`] |
    pub struct Percepcion = "nomina12:Percepcion";
    order = [
        "nomina12:AccionesOTitulos",
        "nomina12:HorasExtra",
    ];
    spec = PERCEPCION_SPEC, attributes = &PERCEPCION_ATTRIBUTES, children = &PERCEPCION_CHILDREN;
}

impl Percepcion {
    /// Nodo hijo `nomina12:AccionesOTitulos` (opcional), si existe.
    ///
    /// Nodo condicional para expresar ingresos por acciones o títulos valor que representan bienes.
    pub fn acciones_o_titulos(&self) -> Option<&AccionesOTitulos> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `nomina12:AccionesOTitulos`, creándolo si no existe.
    pub fn acciones_o_titulos_mut(&mut self) -> &mut AccionesOTitulos {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `nomina12:AccionesOTitulos`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para expresar ingresos por acciones o títulos valor que representan bienes.
    pub fn add_acciones_o_titulos(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut AccionesOTitulos {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Agrega un nuevo nodo hijo `nomina12:HorasExtra` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para expresar las horas extra aplicables.
    pub fn add_horas_extra(&mut self, attributes: impl IntoAttributes) -> &mut HorasExtra {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `nomina12:HorasExtra`, uno por cada conjunto de atributos.
    pub fn multi_horas_extra<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_horas_extra(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `nomina12:HorasExtra`.
    pub fn iter_horas_extra(&self) -> impl Iterator<Item = &HorasExtra> {
        self.node().elements::<HorasExtra>()
    }
}

static PERCEPCION_ATTRIBUTES: [AttributeSpec; 5] = [
    AttributeSpec {
        name: "TipoPercepcion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catNomina:c_TipoPercepcion"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la Clave agrupadora bajo la cual se clasifica la percepción.",
    },
    AttributeSpec {
        name: "Clave",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{3,15}"],
            min_length: Some(3),
            max_length: Some(15),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave de percepción de nómina propia de la contabilidad de cada patrón, puede conformarse desde 3 hasta 15 caracteres.",
    },
    AttributeSpec {
        name: "Concepto",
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
        documentation: "Atributo requerido para la descripción del concepto de percepción",
    },
    AttributeSpec {
        name: "ImporteGravado",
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
        documentation: "Atributo requerido, representa el importe gravado de un concepto de percepción.",
    },
    AttributeSpec {
        name: "ImporteExento",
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
        documentation: "Atributo requerido, representa el importe exento de un concepto de percepción.",
    },
];

static PERCEPCION_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "nomina12:AccionesOTitulos",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &ACCIONES_O_TITULOS_SPEC,
    },
    ChildSpec {
        name: "nomina12:HorasExtra",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &HORAS_EXTRA_SPEC,
    },
];

static PERCEPCION_SPEC: ElementSpec = ElementSpec {
    name: "nomina12:Percepcion",
    namespace: NAMESPACE,
    rust_type: "Percepcion",
    documentation: "Nodo requerido para expresar la información detallada de una percepción",
    attributes: &PERCEPCION_ATTRIBUTES,
    children: &PERCEPCION_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Percepcion>,
};

define_element! {
    /// Nodo `nomina12:JubilacionPensionRetiro` (Nómina 1.2).
    ///
    /// Nodo condicional para expresar la información detallada de pagos por jubilación, pensiones o haberes de retiro.
    ///
    /// Se usa dentro de: [`Percepciones`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TotalUnaExhibicion` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional que indica el monto total del pago cuando se realiza en una sola exhibición. |
    /// | `TotalParcialidad` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para expresar los ingresos totales por pago cuando se hace en parcialidades. |
    /// | `MontoDiario` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para expresar el monto diario percibido por jubilación, pensiones o haberes de retiro cuando se realiza en parcialidades. |
    /// | `IngresoAcumulable` | requerido | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo requerido para expresar los ingresos acumulables. |
    /// | `IngresoNoAcumulable` | requerido | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo requerido para expresar los ingresos no acumulables. |
    pub struct JubilacionPensionRetiro = "nomina12:JubilacionPensionRetiro";
    spec = JUBILACION_PENSION_RETIRO_SPEC, attributes = &JUBILACION_PENSION_RETIRO_ATTRIBUTES, children = &[];
}

static JUBILACION_PENSION_RETIRO_ATTRIBUTES: [AttributeSpec; 5] = [
    AttributeSpec {
        name: "TotalUnaExhibicion",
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
        documentation: "Atributo condicional que indica el monto total del pago cuando se realiza en una sola exhibición.",
    },
    AttributeSpec {
        name: "TotalParcialidad",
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
        documentation: "Atributo condicional para expresar los ingresos totales por pago cuando se hace en parcialidades.",
    },
    AttributeSpec {
        name: "MontoDiario",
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
        documentation: "Atributo condicional para expresar el monto diario percibido por jubilación, pensiones o haberes de retiro cuando se realiza en parcialidades.",
    },
    AttributeSpec {
        name: "IngresoAcumulable",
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
        documentation: "Atributo requerido para expresar los ingresos acumulables.",
    },
    AttributeSpec {
        name: "IngresoNoAcumulable",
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
        documentation: "Atributo requerido para expresar los ingresos no acumulables.",
    },
];

static JUBILACION_PENSION_RETIRO_SPEC: ElementSpec = ElementSpec {
    name: "nomina12:JubilacionPensionRetiro",
    namespace: NAMESPACE,
    rust_type: "JubilacionPensionRetiro",
    documentation: "Nodo condicional para expresar la información detallada de pagos por jubilación, pensiones o haberes de retiro.",
    attributes: &JUBILACION_PENSION_RETIRO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<JubilacionPensionRetiro>,
};

define_element! {
    /// Nodo `nomina12:SeparacionIndemnizacion` (Nómina 1.2).
    ///
    /// Nodo condicional para expresar la información detallada de otros pagos por separación.
    ///
    /// Se usa dentro de: [`Percepciones`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TotalPagado` | requerido | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo requerido que indica el monto total del pago. |
    /// | `NumAñosServicio` | requerido | `xs:int`; mínimo `0`; máximo `99` | Atributo requerido para expresar el número de años de servicio del trabajador. Se redondea al entero superior si la cifra contiene años y meses y hay más de 6 meses. |
    /// | `UltimoSueldoMensOrd` | requerido | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo requerido que indica el último sueldo mensual ordinario. |
    /// | `IngresoAcumulable` | requerido | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo requerido para expresar los ingresos acumulables. |
    /// | `IngresoNoAcumulable` | requerido | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo requerido que indica los ingresos no acumulables. |
    pub struct SeparacionIndemnizacion = "nomina12:SeparacionIndemnizacion";
    spec = SEPARACION_INDEMNIZACION_SPEC, attributes = &SEPARACION_INDEMNIZACION_ATTRIBUTES, children = &[];
}

static SEPARACION_INDEMNIZACION_ATTRIBUTES: [AttributeSpec; 5] = [
    AttributeSpec {
        name: "TotalPagado",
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
        documentation: "Atributo requerido que indica el monto total del pago.",
    },
    AttributeSpec {
        name: "NumAñosServicio",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:int",
            min_inclusive: Some("0"),
            max_inclusive: Some("99"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el número de años de servicio del trabajador. Se redondea al entero superior si la cifra contiene años y meses y hay más de 6 meses.",
    },
    AttributeSpec {
        name: "UltimoSueldoMensOrd",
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
        documentation: "Atributo requerido que indica el último sueldo mensual ordinario.",
    },
    AttributeSpec {
        name: "IngresoAcumulable",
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
        documentation: "Atributo requerido para expresar los ingresos acumulables.",
    },
    AttributeSpec {
        name: "IngresoNoAcumulable",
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
        documentation: "Atributo requerido que indica los ingresos no acumulables.",
    },
];

static SEPARACION_INDEMNIZACION_SPEC: ElementSpec = ElementSpec {
    name: "nomina12:SeparacionIndemnizacion",
    namespace: NAMESPACE,
    rust_type: "SeparacionIndemnizacion",
    documentation: "Nodo condicional para expresar la información detallada de otros pagos por separación.",
    attributes: &SEPARACION_INDEMNIZACION_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<SeparacionIndemnizacion>,
};

define_element! {
    /// Nodo `nomina12:Deduccion` (Nómina 1.2).
    ///
    /// Nodo requerido para expresar la información detallada de una deducción.
    ///
    /// Se usa dentro de: [`Deducciones`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TipoDeduccion` | requerido | `catNomina:c_TipoDeduccion` (catálogo) | Atributo requerido para registrar la clave agrupadora que clasifica la deducción. |
    /// | `Clave` | requerido | `xs:string`; longitud de 3 a 15; patrón `[^\|]{3,15}` | Atributo requerido para la clave de deducción de nómina propia de la contabilidad de cada patrón, puede conformarse desde 3 hasta 15 caracteres. |
    /// | `Concepto` | requerido | `xs:string`; longitud de 1 a 100; patrón `[^\|]{1,100}` | Atributo requerido para la descripción del concepto de deducción. |
    /// | `Importe` | requerido | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo requerido para registrar el importe del concepto de deducción. |
    pub struct Deduccion = "nomina12:Deduccion";
    spec = DEDUCCION_SPEC, attributes = &DEDUCCION_ATTRIBUTES, children = &[];
}

static DEDUCCION_ATTRIBUTES: [AttributeSpec; 4] = [
    AttributeSpec {
        name: "TipoDeduccion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catNomina:c_TipoDeduccion"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la clave agrupadora que clasifica la deducción.",
    },
    AttributeSpec {
        name: "Clave",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{3,15}"],
            min_length: Some(3),
            max_length: Some(15),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la clave de deducción de nómina propia de la contabilidad de cada patrón, puede conformarse desde 3 hasta 15 caracteres.",
    },
    AttributeSpec {
        name: "Concepto",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,100}"],
            min_length: Some(1),
            max_length: Some(100),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la descripción del concepto de deducción.",
    },
    AttributeSpec {
        name: "Importe",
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
        documentation: "Atributo requerido para registrar el importe del concepto de deducción.",
    },
];

static DEDUCCION_SPEC: ElementSpec = ElementSpec {
    name: "nomina12:Deduccion",
    namespace: NAMESPACE,
    rust_type: "Deduccion",
    documentation: "Nodo requerido para expresar la información detallada de una deducción.",
    attributes: &DEDUCCION_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Deduccion>,
};

define_element! {
    /// Nodo `nomina12:OtroPago` (Nómina 1.2).
    ///
    /// Nodo requerido para expresar la información detallada del otro pago.
    ///
    /// Se usa dentro de: [`OtrosPagos`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TipoOtroPago` | requerido | `catNomina:c_TipoOtroPago` (catálogo) | Atributo requerido para expresar la clave agrupadora bajo la cual se clasifica el otro pago. |
    /// | `Clave` | requerido | `xs:string`; longitud de 3 a 15; patrón `[^\|]{3,15}` | Atributo requerido, representa la clave de otro pago de nómina propia de la contabilidad de cada patrón, puede conformarse desde 3 hasta 15 caracteres. |
    /// | `Concepto` | requerido | `xs:string`; longitud de 1 a 100; patrón `[^\|]{1,100}` | Atributo requerido para la descripción del concepto de otro pago. |
    /// | `Importe` | requerido | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo requerido para expresar el importe del concepto de otro pago. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `nomina12:SubsidioAlEmpleo` | opcional | [`SubsidioAlEmpleo`] |
    /// | `nomina12:CompensacionSaldosAFavor` | opcional | [`CompensacionSaldosAFavor`] |
    pub struct OtroPago = "nomina12:OtroPago";
    order = [
        "nomina12:SubsidioAlEmpleo",
        "nomina12:CompensacionSaldosAFavor",
    ];
    spec = OTRO_PAGO_SPEC, attributes = &OTRO_PAGO_ATTRIBUTES, children = &OTRO_PAGO_CHILDREN;
}

impl OtroPago {
    /// Nodo hijo `nomina12:SubsidioAlEmpleo` (opcional), si existe.
    ///
    /// Nodo condicional para expresar la información referente al subsidio al empleo del trabajador.
    pub fn subsidio_al_empleo(&self) -> Option<&SubsidioAlEmpleo> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `nomina12:SubsidioAlEmpleo`, creándolo si no existe.
    pub fn subsidio_al_empleo_mut(&mut self) -> &mut SubsidioAlEmpleo {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `nomina12:SubsidioAlEmpleo`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para expresar la información referente al subsidio al empleo del trabajador.
    pub fn add_subsidio_al_empleo(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut SubsidioAlEmpleo {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `nomina12:CompensacionSaldosAFavor` (opcional), si existe.
    ///
    /// Nodo condicional para expresar la información referente a la compensación de saldos a favor de un trabajador.
    pub fn compensacion_saldos_a_favor(&self) -> Option<&CompensacionSaldosAFavor> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `nomina12:CompensacionSaldosAFavor`, creándolo si no existe.
    pub fn compensacion_saldos_a_favor_mut(&mut self) -> &mut CompensacionSaldosAFavor {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `nomina12:CompensacionSaldosAFavor`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para expresar la información referente a la compensación de saldos a favor de un trabajador.
    pub fn add_compensacion_saldos_a_favor(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut CompensacionSaldosAFavor {
        ElementChildren::single_child_with(self, attributes)
    }
}

static OTRO_PAGO_ATTRIBUTES: [AttributeSpec; 4] = [
    AttributeSpec {
        name: "TipoOtroPago",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catNomina:c_TipoOtroPago"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave agrupadora bajo la cual se clasifica el otro pago.",
    },
    AttributeSpec {
        name: "Clave",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{3,15}"],
            min_length: Some(3),
            max_length: Some(15),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido, representa la clave de otro pago de nómina propia de la contabilidad de cada patrón, puede conformarse desde 3 hasta 15 caracteres.",
    },
    AttributeSpec {
        name: "Concepto",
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
        documentation: "Atributo requerido para la descripción del concepto de otro pago.",
    },
    AttributeSpec {
        name: "Importe",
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
        documentation: "Atributo requerido para expresar el importe del concepto de otro pago.",
    },
];

static OTRO_PAGO_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "nomina12:SubsidioAlEmpleo",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &SUBSIDIO_AL_EMPLEO_SPEC,
    },
    ChildSpec {
        name: "nomina12:CompensacionSaldosAFavor",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &COMPENSACION_SALDOS_A_FAVOR_SPEC,
    },
];

static OTRO_PAGO_SPEC: ElementSpec = ElementSpec {
    name: "nomina12:OtroPago",
    namespace: NAMESPACE,
    rust_type: "OtroPago",
    documentation: "Nodo requerido para expresar la información detallada del otro pago.",
    attributes: &OTRO_PAGO_ATTRIBUTES,
    children: &OTRO_PAGO_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<OtroPago>,
};

define_element! {
    /// Nodo `nomina12:Incapacidad` (Nómina 1.2).
    ///
    /// Nodo requerido para expresar información de las incapacidades.
    ///
    /// Se usa dentro de: [`Incapacidades`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `DiasIncapacidad` | requerido | `xs:int`; mínimo `1` | Atributo requerido para expresar el número de días enteros que el trabajador se incapacitó en el periodo. |
    /// | `TipoIncapacidad` | requerido | `catNomina:c_TipoIncapacidad` (catálogo) | Atributo requerido para expresar la razón de la incapacidad. |
    /// | `ImporteMonetario` | opcional | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo condicional para expresar el monto del importe monetario de la incapacidad. |
    pub struct Incapacidad = "nomina12:Incapacidad";
    spec = INCAPACIDAD_SPEC, attributes = &INCAPACIDAD_ATTRIBUTES, children = &[];
}

static INCAPACIDAD_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "DiasIncapacidad",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:int",
            min_inclusive: Some("1"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el número de días enteros que el trabajador se incapacitó en el periodo.",
    },
    AttributeSpec {
        name: "TipoIncapacidad",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catNomina:c_TipoIncapacidad"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la razón de la incapacidad.",
    },
    AttributeSpec {
        name: "ImporteMonetario",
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
        documentation: "Atributo condicional para expresar el monto del importe monetario de la incapacidad.",
    },
];

static INCAPACIDAD_SPEC: ElementSpec = ElementSpec {
    name: "nomina12:Incapacidad",
    namespace: NAMESPACE,
    rust_type: "Incapacidad",
    documentation: "Nodo requerido para expresar información de las incapacidades.",
    attributes: &INCAPACIDAD_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Incapacidad>,
};

define_element! {
    /// Nodo `nomina12:AccionesOTitulos` (Nómina 1.2).
    ///
    /// Nodo condicional para expresar ingresos por acciones o títulos valor que representan bienes. Se vuelve requerido cuando existan ingresos por sueldos derivados de adquisición de acciones o títulos (Art. 94, fracción VII LISR).
    ///
    /// Se usa dentro de: [`Percepcion`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `ValorMercado` | requerido | `xs:decimal`; hasta 6 decimales; mínimo `0.000001` | Atributo requerido para expresar el valor de mercado de las Acciones o Títulos valor al ejercer la opción. |
    /// | `PrecioAlOtorgarse` | requerido | `xs:decimal`; hasta 6 decimales; mínimo `0.000001` | Atributo requerido para expresar el precio establecido al otorgarse la opción de ingresos en acciones o títulos valor. |
    pub struct AccionesOTitulos = "nomina12:AccionesOTitulos";
    spec = ACCIONES_O_TITULOS_SPEC, attributes = &ACCIONES_O_TITULOS_ATTRIBUTES, children = &[];
}

static ACCIONES_O_TITULOS_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "ValorMercado",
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
        documentation: "Atributo requerido para expresar el valor de mercado de las Acciones o Títulos valor al ejercer la opción.",
    },
    AttributeSpec {
        name: "PrecioAlOtorgarse",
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
        documentation: "Atributo requerido para expresar el precio establecido al otorgarse la opción de ingresos en acciones o títulos valor.",
    },
];

static ACCIONES_O_TITULOS_SPEC: ElementSpec = ElementSpec {
    name: "nomina12:AccionesOTitulos",
    namespace: NAMESPACE,
    rust_type: "AccionesOTitulos",
    documentation: "Nodo condicional para expresar ingresos por acciones o títulos valor que representan bienes. Se vuelve requerido cuando existan ingresos por sueldos derivados de adquisición de acciones o títulos (Art. 94, fracción VII LISR).",
    attributes: &ACCIONES_O_TITULOS_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<AccionesOTitulos>,
};

define_element! {
    /// Nodo `nomina12:HorasExtra` (Nómina 1.2).
    ///
    /// Nodo condicional para expresar las horas extra aplicables.
    ///
    /// Se usa dentro de: [`Percepcion`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Dias` | requerido | `xs:int`; mínimo `1` | Atributo requerido para expresar el número de días en que el trabajador realizó horas extra en el periodo. |
    /// | `TipoHoras` | requerido | `catNomina:c_TipoHoras` (catálogo) | Atributo requerido para expresar el tipo de pago de las horas extra. |
    /// | `HorasExtra` | requerido | `xs:int`; mínimo `1` | Atributo requerido para expresar el número de horas extra trabajadas en el periodo. |
    /// | `ImportePagado` | requerido | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo requerido para expresar el importe pagado por las horas extra. |
    pub struct HorasExtra = "nomina12:HorasExtra";
    spec = HORAS_EXTRA_SPEC, attributes = &HORAS_EXTRA_ATTRIBUTES, children = &[];
}

static HORAS_EXTRA_ATTRIBUTES: [AttributeSpec; 4] = [
    AttributeSpec {
        name: "Dias",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:int",
            min_inclusive: Some("1"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el número de días en que el trabajador realizó horas extra en el periodo.",
    },
    AttributeSpec {
        name: "TipoHoras",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catNomina:c_TipoHoras"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el tipo de pago de las horas extra.",
    },
    AttributeSpec {
        name: "HorasExtra",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:int",
            min_inclusive: Some("1"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el número de horas extra trabajadas en el periodo.",
    },
    AttributeSpec {
        name: "ImportePagado",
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
        documentation: "Atributo requerido para expresar el importe pagado por las horas extra.",
    },
];

static HORAS_EXTRA_SPEC: ElementSpec = ElementSpec {
    name: "nomina12:HorasExtra",
    namespace: NAMESPACE,
    rust_type: "HorasExtra",
    documentation: "Nodo condicional para expresar las horas extra aplicables.",
    attributes: &HORAS_EXTRA_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<HorasExtra>,
};

define_element! {
    /// Nodo `nomina12:SubsidioAlEmpleo` (Nómina 1.2).
    ///
    /// Nodo condicional para expresar la información referente al subsidio al empleo del trabajador.
    ///
    /// Se usa dentro de: [`OtroPago`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `SubsidioCausado` | requerido | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo requerido para expresar el subsidio causado conforme a la tabla del subsidio para el empleo publicada en el Anexo 8 de la RMF vigente. |
    pub struct SubsidioAlEmpleo = "nomina12:SubsidioAlEmpleo";
    spec = SUBSIDIO_AL_EMPLEO_SPEC, attributes = &SUBSIDIO_AL_EMPLEO_ATTRIBUTES, children = &[];
}

static SUBSIDIO_AL_EMPLEO_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "SubsidioCausado",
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
    documentation: "Atributo requerido para expresar el subsidio causado conforme a la tabla del subsidio para el empleo publicada en el Anexo 8 de la RMF vigente.",
}];

static SUBSIDIO_AL_EMPLEO_SPEC: ElementSpec = ElementSpec {
    name: "nomina12:SubsidioAlEmpleo",
    namespace: NAMESPACE,
    rust_type: "SubsidioAlEmpleo",
    documentation: "Nodo condicional para expresar la información referente al subsidio al empleo del trabajador.",
    attributes: &SUBSIDIO_AL_EMPLEO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<SubsidioAlEmpleo>,
};

define_element! {
    /// Nodo `nomina12:CompensacionSaldosAFavor` (Nómina 1.2).
    ///
    /// Nodo condicional para expresar la información referente a la compensación de saldos a favor de un trabajador.
    ///
    /// Se usa dentro de: [`OtroPago`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `SaldoAFavor` | requerido | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo requerido para expresar el saldo a favor determinado por el patrón al trabajador en periodos o ejercicios anteriores. |
    /// | `Año` | requerido | `xs:short`; mínimo `2016` | Atributo requerido para expresar el año en que se determinó el saldo a favor del trabajador por el patrón que se incluye en el campo “RemanenteSalFav”. |
    /// | `RemanenteSalFav` | requerido | `tdCFDI:t_ImporteMXN` (`xs:decimal`); hasta 2 decimales; mínimo `0.00`; patrón `[0-9]{1,18}(.[0-9]{1,2})?` | Atributo requerido para expresar el remanente del saldo a favor del trabajador. |
    pub struct CompensacionSaldosAFavor = "nomina12:CompensacionSaldosAFavor";
    spec = COMPENSACION_SALDOS_A_FAVOR_SPEC, attributes = &COMPENSACION_SALDOS_A_FAVOR_ATTRIBUTES, children = &[];
}

static COMPENSACION_SALDOS_A_FAVOR_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "SaldoAFavor",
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
        documentation: "Atributo requerido para expresar el saldo a favor determinado por el patrón al trabajador en periodos o ejercicios anteriores.",
    },
    AttributeSpec {
        name: "Año",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:short",
            min_inclusive: Some("2016"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el año en que se determinó el saldo a favor del trabajador por el patrón que se incluye en el campo “RemanenteSalFav”.",
    },
    AttributeSpec {
        name: "RemanenteSalFav",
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
        documentation: "Atributo requerido para expresar el remanente del saldo a favor del trabajador.",
    },
];

static COMPENSACION_SALDOS_A_FAVOR_SPEC: ElementSpec = ElementSpec {
    name: "nomina12:CompensacionSaldosAFavor",
    namespace: NAMESPACE,
    rust_type: "CompensacionSaldosAFavor",
    documentation: "Nodo condicional para expresar la información referente a la compensación de saldos a favor de un trabajador.",
    attributes: &COMPENSACION_SALDOS_A_FAVOR_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<CompensacionSaldosAFavor>,
};
