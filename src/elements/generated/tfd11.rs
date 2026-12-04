// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Timbre Fiscal Digital 1.1.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/TimbreFiscalDigital/TimbreFiscalDigitalv11.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/TimbreFiscalDigital` |
//! | Prefijo | `tfd` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/TimbreFiscalDigital/TimbreFiscalDigitalv11.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`), lo agrega el PAC al timbrar |
//! | Elemento raíz | [`TimbreFiscalDigital`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::define_element;
use crate::elements::spec::{AttributeSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec};

/// Espacio de nombres XML de Timbre Fiscal Digital 1.1.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/TimbreFiscalDigital";
/// Prefijo canónico del SAT para Timbre Fiscal Digital 1.1.
pub const PREFIX: &str = "tfd";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/sitio_internet/cfd/TimbreFiscalDigital/TimbreFiscalDigitalv11.xsd";

/// Metadatos del esquema de Timbre Fiscal Digital 1.1.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "tfd11",
    title: "Timbre Fiscal Digital 1.1",
    kind: SchemaKind::Timbre,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&TIMBRE_FISCAL_DIGITAL_SPEC],
};

define_element! {
    /// Nodo `tfd:TimbreFiscalDigital` (Timbre Fiscal Digital 1.1).
    ///
    /// Complemento requerido para el Timbrado Fiscal Digital que da validez al Comprobante fiscal digital por Internet.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:tfd="http://www.sat.gob.mx/TimbreFiscalDigital"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/TimbreFiscalDigital http://www.sat.gob.mx/sitio_internet/cfd/TimbreFiscalDigital/TimbreFiscalDigitalv11.xsd"`
    /// - `Version="1.1"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.1` | `xs:anySimpleType` | Atributo requerido para la expresión de la versión del estándar del Timbre Fiscal Digital |
    /// | `UUID` | requerido | `xs:string`; longitud 36; patrón `[a-f0-9A-F]{8}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{12}` | Atributo requerido para expresar los 36 caracteres del folio fiscal (UUID) de la transacción de timbrado conforme al estándar RFC 4122 |
    /// | `FechaTimbrado` | requerido | `tdCFDI:t_FechaH` (`xs:dateTime`); patrón `(20[1-9][0-9])-(0[1-9]\|1[0-2])-(0[1-9]\|[12][0-9]\|3[01])T(([01][0-9]\|2[0-3]):[0-5][0-9]:[0-5][0-9])` | Atributo requerido para expresar la fecha y hora, de la generación del timbre por la certificación digital del SAT. Se expresa en la forma AAAA-MM-DDThh:mm:ss y debe corresponder con la hora de la Zona Centro del Sistema de Horario en México. |
    /// | `RfcProvCertif` | requerido | `tdCFDI:t_RFC_PM` (`xs:string`); longitud mínima 12; patrón `[A-Z&Ñ]{3}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[A-Z0-9]{2}[0-9A]` | Atributo requerido para expresar el RFC del proveedor de certificación de comprobantes fiscales digitales que genera el timbre fiscal digital. |
    /// | `Leyenda` | opcional | `xs:string`; longitud de 12 a 150; patrón `` ([A-Z]\|[a-z]\|[0-9]\| \|Ñ\|ñ\|!\|"\|%\|&\|'\|´\|-\|:\|;\|>\|=\|<\|@\|_\|,\|\{\|\}\|`\|~\|á\|é\|í\|ó\|ú\|Á\|É\|Í\|Ó\|Ú\|ü\|Ü){1,150} `` | Atributo opcional para registrar información que el SAT comunique a los usuarios del CFDI. |
    /// | `SelloCFD` | requerido | `xs:string` | Atributo requerido para contener el sello digital del comprobante fiscal o del comprobante de retenciones, que se ha timbrado. El sello debe ser expresado como una cadena de texto en formato Base 64. |
    /// | `NoCertificadoSAT` | requerido | `xs:string`; longitud 20; patrón `[0-9]{20}` | Atributo requerido para expresar el número de serie del certificado del SAT usado para generar el sello digital del Timbre Fiscal Digital. |
    /// | `SelloSAT` | requerido | `xs:string` | Atributo requerido para contener el sello digital del Timbre Fiscal Digital, al que hacen referencia las reglas de la Resolución Miscelánea vigente. El sello debe ser expresado como una cadena de texto en formato Base 64. |
    pub struct TimbreFiscalDigital = "tfd:TimbreFiscalDigital";
    fixed = [
        ("xmlns:tfd", "http://www.sat.gob.mx/TimbreFiscalDigital"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/TimbreFiscalDigital http://www.sat.gob.mx/sitio_internet/cfd/TimbreFiscalDigital/TimbreFiscalDigitalv11.xsd"),
        ("Version", "1.1"),
    ];
    spec = TIMBRE_FISCAL_DIGITAL_SPEC, attributes = &TIMBRE_FISCAL_DIGITAL_ATTRIBUTES, children = &[];
}

static TIMBRE_FISCAL_DIGITAL_ATTRIBUTES: [AttributeSpec; 8] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("1.1"),
        default: None,
        value: ValueSpec {
            base: "xs:anySimpleType",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la expresión de la versión del estándar del Timbre Fiscal Digital",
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
        documentation: "Atributo requerido para expresar los 36 caracteres del folio fiscal (UUID) de la transacción de timbrado conforme al estándar RFC 4122",
    },
    AttributeSpec {
        name: "FechaTimbrado",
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
        documentation: "Atributo requerido para expresar la fecha y hora, de la generación del timbre por la certificación digital del SAT. Se expresa en la forma AAAA-MM-DDThh:mm:ss y debe corresponder con la hora de la Zona Centro del Sistema de Horario en México.",
    },
    AttributeSpec {
        name: "RfcProvCertif",
        required: true,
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
        documentation: "Atributo requerido para expresar el RFC del proveedor de certificación de comprobantes fiscales digitales que genera el timbre fiscal digital.",
    },
    AttributeSpec {
        name: "Leyenda",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &[
                "([A-Z]|[a-z]|[0-9]| |Ñ|ñ|!|\"|%|&|'|´|-|:|;|>|=|<|@|_|,|\\{|\\}|`|~|á|é|í|ó|ú|Á|É|Í|Ó|Ú|ü|Ü){1,150}",
            ],
            min_length: Some(12),
            max_length: Some(150),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar información que el SAT comunique a los usuarios del CFDI.",
    },
    AttributeSpec {
        name: "SelloCFD",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para contener el sello digital del comprobante fiscal o del comprobante de retenciones, que se ha timbrado. El sello debe ser expresado como una cadena de texto en formato Base 64.",
    },
    AttributeSpec {
        name: "NoCertificadoSAT",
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
        documentation: "Atributo requerido para expresar el número de serie del certificado del SAT usado para generar el sello digital del Timbre Fiscal Digital.",
    },
    AttributeSpec {
        name: "SelloSAT",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para contener el sello digital del Timbre Fiscal Digital, al que hacen referencia las reglas de la Resolución Miscelánea vigente. El sello debe ser expresado como una cadena de texto en formato Base 64.",
    },
];

static TIMBRE_FISCAL_DIGITAL_SPEC: ElementSpec = ElementSpec {
    name: "tfd:TimbreFiscalDigital",
    namespace: NAMESPACE,
    rust_type: "TimbreFiscalDigital",
    documentation: "Complemento requerido para el Timbrado Fiscal Digital que da validez al Comprobante fiscal digital por Internet.",
    attributes: &TIMBRE_FISCAL_DIGITAL_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<TimbreFiscalDigital>,
};
