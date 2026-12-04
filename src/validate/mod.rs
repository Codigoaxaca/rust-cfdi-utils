//! Validación de CFDI 4.0 creados y recibidos.
//!
//! ```no_run
//! use cfdiutils::validate::CfdiValidator40;
//!
//! let xml = std::fs::read_to_string("comprobante.xml")?;
//! let resultados = CfdiValidator40::new().validate_xml(&xml)?;
//! for error in resultados.errors() {
//!     eprintln!("{error}");
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod asserts;
mod documental;
mod estandar;
pub mod pagos20;
mod sumas;

use std::sync::Arc;
#[cfg(feature = "xsd")]
use std::sync::Mutex;

use jiff::tz::{Offset, TimeZone};
use jiff::{SignedDuration, Timestamp};

use crate::cadena_origen::CadenaOrigenBuilder;
use crate::nodes::Node;
use crate::resolver::XmlResolver;
use crate::utils::CurrencyDecimals;
#[cfg(feature = "xsd")]
use crate::xsd::SchemaValidator;
use crate::{Cfdi, CfdiVersion, Result};

pub use asserts::{Assert, Asserts, Status};
pub use documental::{
    SelloDigitalCertificado, TimbreFiscalDigitalSello, TimbreFiscalDigitalVersion, XmlDefinition,
    XmlFollowSchema,
};
pub use estandar::{
    ComprobanteDecimalesMoneda, ComprobanteDescuento, ComprobanteExportacion, ComprobanteFormaPago,
    ComprobanteImpuestos, ComprobanteTipoCambio, ComprobanteTipoDeComprobante, ComprobanteTotal,
    ConceptoDescuento, ConceptoImpuestos, EmisorRegimenFiscal, FechaComprobante, InformacionGlobal,
    ReceptorGenerico, ReceptorResidenciaFiscal,
};
pub use sumas::SumasConceptosComprobanteImpuestos;

/// Parámetros para las comprobaciones de un CFDI.
#[derive(Debug, Clone)]
pub struct ValidationOptions {
    /// Instante de referencia para FECHA02. Si se omite, usa el momento de la validación.
    pub reference_time: Option<Timestamp>,
    /// Margen de tiempo para aceptar una fecha futura. Por defecto, cinco minutos.
    pub date_tolerance: SignedDuration,
    /// Zona horaria del lugar de expedición, para interpretar el atributo `Fecha` (hora local
    /// sin zona). Por defecto `America/Mexico_City`, con sus reglas históricas de horario de
    /// verano; si el sistema no tiene la base de datos de zonas horarias, UTC−06:00 fija.
    ///
    /// Para emisores de otras zonas usa, por ejemplo,
    /// `TimeZone::get("America/Cancun")` o `TimeZone::get("America/Tijuana")`.
    pub issuance_time_zone: TimeZone,
    /// Habilita la comprobación de esquemas cuando hay feature xsd y resolvedor.
    pub check_schema: bool,
    /// Decimales de una moneda adicional que podrá usarse en las validaciones.
    pub additional_currency: Option<CurrencyDecimals>,
}

impl Default for ValidationOptions {
    fn default() -> Self {
        Self {
            reference_time: None,
            date_tolerance: SignedDuration::from_mins(5),
            issuance_time_zone: TimeZone::get("America/Mexico_City")
                .unwrap_or_else(|_| TimeZone::fixed(Offset::constant(-6))),
            check_schema: true,
            additional_currency: None,
        }
    }
}

/// XML original y recursos disponibles durante una validación.
pub struct ValidationContext<'a> {
    /// Contenido XML original del comprobante.
    pub xml: &'a str,
    /// Constructor de cadenas de origen del comprobante y el timbre.
    pub cadena_origen: &'a CadenaOrigenBuilder,
    /// Resolvedor opcional de esquemas y certificados del SAT.
    pub resolver: Option<Arc<XmlResolver>>,
    /// Parámetros de la validación.
    pub options: &'a ValidationOptions,
    #[cfg(feature = "xsd")]
    schema: Option<&'a Mutex<SchemaValidator>>,
}

impl<'a> ValidationContext<'a> {
    /// Prepara el contexto sin resolvedor para validar un documento.
    pub fn new(
        xml: &'a str,
        cadena_origen: &'a CadenaOrigenBuilder,
        options: &'a ValidationOptions,
    ) -> Self {
        Self {
            xml,
            cadena_origen,
            resolver: None,
            options,
            #[cfg(feature = "xsd")]
            schema: None,
        }
    }

    fn currency(&self, code: &str) -> Option<CurrencyDecimals> {
        CurrencyDecimals::for_currency(code).or_else(|| {
            self.options
                .additional_currency
                .as_ref()
                .filter(|currency| currency.currency() == code && currency.decimals() <= 6)
                .cloned()
        })
    }
}

/// Comprobación que puede ejecutarse sola o en una secuencia.
pub trait Validator: Send + Sync {
    /// Registra los resultados de la comprobación.
    fn validate(&self, comprobante: &Node, asserts: &mut Asserts, context: &ValidationContext<'_>);

    /// Indica si la comprobación admite la versión dada. Por defecto, admite 4.0.
    fn supports_version(&self, version: CfdiVersion) -> bool {
        version == CfdiVersion::V40
    }
}

/// Secuencia de comprobaciones para una versión de CFDI.
pub struct MultiValidator {
    version: CfdiVersion,
    validators: Vec<Box<dyn Validator>>,
}

impl MultiValidator {
    /// Crea una secuencia vacía para la versión indicada.
    pub fn new(version: CfdiVersion) -> Self {
        Self {
            version,
            validators: Vec::new(),
        }
    }

    /// Agrega una comprobación al final de la secuencia.
    pub fn add(&mut self, validator: impl Validator + 'static) -> &mut Self {
        self.validators.push(Box::new(validator));
        self
    }

    /// Prepara las comprobaciones para un CFDI 4.0 sellado y pendiente de timbrar.
    pub fn created_40() -> Self {
        let mut validator = Self::new(CfdiVersion::V40);
        validator
            .add(XmlDefinition)
            .add(XmlFollowSchema)
            .add(SelloDigitalCertificado)
            .add(FechaComprobante)
            .add(ComprobanteDecimalesMoneda)
            .add(ComprobanteFormaPago)
            .add(ComprobanteTipoCambio)
            .add(ComprobanteTipoDeComprobante)
            .add(ComprobanteExportacion)
            .add(ComprobanteDescuento)
            .add(ComprobanteTotal)
            .add(ComprobanteImpuestos)
            .add(ConceptoDescuento)
            .add(ConceptoImpuestos)
            .add(EmisorRegimenFiscal)
            .add(InformacionGlobal)
            .add(ReceptorGenerico)
            .add(ReceptorResidenciaFiscal)
            .add(SumasConceptosComprobanteImpuestos)
            .add(pagos20::Pagos20);
        validator
    }

    /// Prepara las comprobaciones de un CFDI 4.0 recibido, incluidos los controles del timbre.
    pub fn received_40() -> Self {
        let mut validator = Self::created_40();
        validator
            .add(TimbreFiscalDigitalVersion)
            .add(TimbreFiscalDigitalSello);
        validator
    }
}

impl Validator for MultiValidator {
    fn validate(&self, comprobante: &Node, asserts: &mut Asserts, context: &ValidationContext<'_>) {
        for validator in &self.validators {
            if asserts.must_stop() {
                break;
            }
            if validator.supports_version(self.version) {
                let mut local = Asserts::new();
                validator.validate(comprobante, &mut local, context);
                asserts.merge(local);
            }
        }
    }

    fn supports_version(&self, version: CfdiVersion) -> bool {
        self.version == version
    }
}

/// Valida CFDI 4.0 recibidos o sellados pendientes de timbrar.
pub struct CfdiValidator40 {
    validators: MultiValidator,
    cadena_origen: Arc<CadenaOrigenBuilder>,
    resolver: Option<Arc<XmlResolver>>,
    options: ValidationOptions,
    #[cfg(feature = "xsd")]
    schema: Option<Mutex<SchemaValidator>>,
}

impl Default for CfdiValidator40 {
    fn default() -> Self {
        Self::new()
    }
}

impl CfdiValidator40 {
    /// Prepara validaciones para CFDI recibidos, sin acceso a la red.
    pub fn new() -> Self {
        Self::with_validators(MultiValidator::received_40())
    }

    /// Prepara validaciones para CFDI sellados, antes de solicitar el timbre.
    pub fn created() -> Self {
        Self::with_validators(MultiValidator::created_40())
    }

    fn with_validators(validators: MultiValidator) -> Self {
        Self {
            validators,
            cadena_origen: CadenaOrigenBuilder::shared(),
            resolver: None,
            options: ValidationOptions::default(),
            #[cfg(feature = "xsd")]
            schema: None,
        }
    }

    /// Configura el resolvedor de certificados y, con la feature xsd, los esquemas del SAT.
    pub fn with_resolver(mut self, resolver: XmlResolver) -> Self {
        let resolver = Arc::new(resolver);
        #[cfg(feature = "xsd")]
        {
            self.schema = Some(Mutex::new(SchemaValidator::with_shared_resolver(
                Arc::clone(&resolver),
            )));
        }
        self.resolver = Some(resolver);
        self
    }

    /// Reemplaza las opciones de validación.
    pub fn with_options(mut self, options: ValidationOptions) -> Self {
        self.options = options;
        self
    }

    /// Sustituye el constructor predeterminado de cadenas de origen.
    pub fn with_cadena_origen(
        mut self,
        cadena_origen: impl Into<Arc<CadenaOrigenBuilder>>,
    ) -> Self {
        self.cadena_origen = cadena_origen.into();
        self
    }

    /// Lee y valida XML. Los incumplimientos de CFDI se devuelven como resultados.
    pub fn validate_xml(&self, xml: &str) -> Result<Asserts> {
        let comprobante = Node::from_xml(xml)?;
        Ok(self.validate_node(&comprobante, xml))
    }

    /// Valida un comprobante ya leído, usando el XML original para los sellos y el esquema.
    pub fn validate(&self, cfdi: &Cfdi) -> Asserts {
        self.validate_node(cfdi.node(), cfdi.source())
    }

    fn validate_node(&self, comprobante: &Node, xml: &str) -> Asserts {
        let mut context = ValidationContext::new(xml, &self.cadena_origen, &self.options);
        context.resolver.clone_from(&self.resolver);
        #[cfg(feature = "xsd")]
        {
            context.schema = self.schema.as_ref();
        }
        let mut asserts = Asserts::new();
        self.validators
            .validate(comprobante, &mut asserts, &context);
        asserts
    }
}

// Resuelve la declaración del prefijo en el nodo o en sus ancestros inmediatos.
fn has_namespace(node: &Node, ancestors: &[&Node], namespace: &str) -> bool {
    let declaration = node
        .prefix()
        .map_or_else(|| "xmlns".to_owned(), |prefix| format!("xmlns:{prefix}"));
    std::iter::once(node)
        .chain(ancestors.iter().copied())
        .find_map(|element| element.get_attribute(&declaration))
        == Some(namespace)
}

fn complements<'a>(
    comprobante: &'a Node,
    name: &'a str,
    namespace: &'a str,
) -> impl Iterator<Item = &'a Node> {
    comprobante
        .children_named("cfdi:Complemento")
        .flat_map(move |container| {
            container.children().iter().filter(move |node| {
                node.local_name() == name
                    && has_namespace(node, &[container, comprobante], namespace)
            })
        })
}

fn parse_fecha(value: &str) -> Option<jiff::civil::DateTime> {
    let bytes = value.as_bytes();
    if bytes.len() != 19 || !bytes.starts_with(b"20") {
        return None;
    }
    for (index, &byte) in bytes.iter().enumerate() {
        let matches = match index {
            4 | 7 => byte == b'-',
            10 => byte == b'T',
            13 | 16 => byte == b':',
            _ => byte.is_ascii_digit(),
        };
        if !matches {
            return None;
        }
    }
    let number = |range: std::ops::Range<usize>| value[range].parse::<i16>().ok();
    let part = |range| number(range).and_then(|n| i8::try_from(n).ok());
    jiff::civil::DateTime::new(
        number(0..4)?,
        part(5..7)?,
        part(8..10)?,
        part(11..13)?,
        part(14..16)?,
        part(17..19)?,
        0,
    )
    .ok()
}

/// Instante que corresponde a la `Fecha` (hora local) en la zona de expedición.
fn fecha_timestamp(
    date: jiff::civil::DateTime,
    context: &ValidationContext<'_>,
) -> Option<Timestamp> {
    context.options.issuance_time_zone.to_timestamp(date).ok()
}
