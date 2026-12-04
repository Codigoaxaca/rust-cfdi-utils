//! Genera cadenas de origen de CFDI, Retenciones y Timbres Fiscales Digitales.
//!
//! Las hojas incluidas se ejecutan localmente con un intérprete XSLT de salida de texto.
//!
//! ```
//! use cfdiutils::cadena_origen::CadenaOrigenBuilder;
//!
//! let xml = r#"<t:TimbreFiscalDigital xmlns:t="http://www.sat.gob.mx/TimbreFiscalDigital"
//!     Version="1.1" UUID="UUID-DE-EJEMPLO" FechaTimbrado="2025-05-10T12:30:00"
//!     RfcProvCertif="AAA010101AAA" SelloCFD="sello" NoCertificadoSAT="00001"/>"#;
//! let cadena = CadenaOrigenBuilder::new().build_for_document(xml)?;
//! assert_eq!(cadena, "||1.1|UUID-DE-EJEMPLO|2025-05-10T12:30:00|AAA010101AAA|sello|00001||");
//! # Ok::<(), cfdiutils::cadena_origen::CadenaOrigenError>(())
//! ```

mod bundled;
mod source;
mod stylesheet;
mod xpath;

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use quick_xml::{Reader, Writer, events::Event};
use roxmltree::{Document, Node};
use thiserror::Error;

use source::normalize;
use stylesheet::Cache;

pub use self::source::{BundledXsltSource, DirectoryXsltSource, XsltSource};

const CFDI_3: &str = "http://www.sat.gob.mx/cfd/3";
const CFDI_4: &str = "http://www.sat.gob.mx/cfd/4";
const RETENCIONES_1: &str = "http://www.sat.gob.mx/esquemas/retencionpago/1";
const RETENCIONES_2: &str = "http://www.sat.gob.mx/esquemas/retencionpago/2";
const TFD: &str = "http://www.sat.gob.mx/TimbreFiscalDigital";

/// Error al obtener, compilar o ejecutar una hoja XSLT de cadena de origen.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum CadenaOrigenError {
    /// El comprobante o timbre contiene XML inválido.
    #[error("XML de entrada inválido: {0}")]
    DocumentXml(#[source] roxmltree::Error),
    /// La hoja indicada contiene XML inválido.
    #[error("XML inválido en la hoja XSLT {0}: {1}")]
    StylesheetXml(String, #[source] roxmltree::Error),
    /// La ubicación solicitada no es una clave reconocida.
    #[error("ubicación XSLT no válida: {0}")]
    InvalidLocation(String),
    /// La fuente no contiene la hoja solicitada.
    #[error("hoja XSLT no encontrada: {0}")]
    MissingStylesheet(String),
    /// No se pudo leer una hoja de la fuente local.
    #[error("no se pudo leer la hoja XSLT {path}: {1}", path = .0.display())]
    ReadStylesheet(PathBuf, #[source] std::io::Error),
    /// La hoja contiene una instrucción, expresión u opción fuera del subconjunto.
    #[error("hoja XSLT {0} no admitida: {1}")]
    UnsupportedStylesheet(String, String),
    /// Una hoja se incluyó a sí misma, directamente o por medio de otra hoja.
    #[error("inclusión circular de la hoja XSLT {0}")]
    IncludeCycle(String),
    /// La evaluación falló con el documento suministrado.
    #[error("error al evaluar la hoja XSLT: {0}")]
    Evaluation(String),
    /// La raíz o su versión no tiene una hoja predeterminada.
    #[error("documento o versión sin hoja XSLT predeterminada: {0}")]
    UnsupportedDocument(String),
    /// El CFDI no contiene un Timbre Fiscal Digital en `Complemento`.
    #[error("no se encontró el Timbre Fiscal Digital")]
    MissingTfd,
    /// El CFDI contiene más de un Timbre Fiscal Digital en `Complemento`.
    #[error("el CFDI contiene más de un Timbre Fiscal Digital")]
    MultipleTfd,
    /// No se pudo obtener el timbre como XML independiente.
    #[error("no se pudo extraer el Timbre Fiscal Digital: {0}")]
    ExtractTfd(String),
}

/// Ubicaciones de las hojas XSLT oficiales de cadena de origen.
pub struct CfdiDefaultLocations;

impl CfdiDefaultLocations {
    /// Hoja de CFDI 3.2.
    pub const XSLT_32: &'static str =
        "http://www.sat.gob.mx/sitio_internet/cfd/3/cadenaoriginal_3_2/cadenaoriginal_3_2.xslt";
    /// Hoja de CFDI 3.3.
    pub const XSLT_33: &'static str =
        "http://www.sat.gob.mx/sitio_internet/cfd/3/cadenaoriginal_3_3/cadenaoriginal_3_3.xslt";
    /// Hoja de CFDI 4.0.
    pub const XSLT_40: &'static str =
        "http://www.sat.gob.mx/sitio_internet/cfd/4/cadenaoriginal_4_0/cadenaoriginal_4_0.xslt";
    /// Hoja de Retenciones 1.0.
    pub const RETENCIONES_10: &'static str =
        "http://www.sat.gob.mx/esquemas/retencionpago/1/retenciones.xslt";
    /// Hoja de Retenciones 2.0.
    pub const RETENCIONES_20: &'static str =
        "http://www.sat.gob.mx/esquemas/retencionpago/2/retenciones.xslt";
    /// Hoja del Timbre Fiscal Digital 1.0.
    pub const TFD_10: &'static str =
        "http://www.sat.gob.mx/sitio_internet/timbrefiscaldigital/cadenaoriginal_TFD_1_0.xslt";
    /// Hoja del Timbre Fiscal Digital 1.1.
    pub const TFD_11: &'static str =
        "http://www.sat.gob.mx/sitio_internet/cfd/TimbreFiscalDigital/cadenaoriginal_TFD_1_1.xslt";

    /// Devuelve la ubicación predeterminada para un CFDI 3.2, 3.3 o 4.0.
    pub fn location(version: &str) -> Result<&'static str, CadenaOrigenError> {
        match version {
            "3.2" => Ok(Self::XSLT_32),
            "3.3" => Ok(Self::XSLT_33),
            "4.0" => Ok(Self::XSLT_40),
            _ => Err(CadenaOrigenError::UnsupportedDocument(format!(
                "CFDI {version}"
            ))),
        }
    }
}

/// Constructor de cadenas de origen con caché de hojas compiladas.
///
/// Puede compartirse entre hilos. Reutilice la instancia para transformar varios
/// XML con las mismas hojas. Las hojas leídas por la instancia se conservan en
/// memoria durante su vida útil.
pub struct CadenaOrigenBuilder {
    source: Box<dyn XsltSource>,
    cache: Mutex<Cache>,
}

impl Default for CadenaOrigenBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl CadenaOrigenBuilder {
    /// Usa las hojas del SAT empaquetadas en el crate.
    pub fn new() -> Self {
        Self::with_source(BundledXsltSource)
    }

    /// Constructor con las hojas incluidas en el crate, compartido por todo el proceso.
    ///
    /// Cada hoja se compila una sola vez para todos los que usan esta instancia (por
    /// ejemplo, los *creators* y los validadores).
    pub fn shared() -> std::sync::Arc<Self> {
        static SHARED: std::sync::OnceLock<std::sync::Arc<CadenaOrigenBuilder>> =
            std::sync::OnceLock::new();
        SHARED
            .get_or_init(|| std::sync::Arc::new(Self::new()))
            .clone()
    }

    /// Usa la fuente indicada para la hoja principal y sus inclusiones.
    pub fn with_source(source: impl XsltSource + 'static) -> Self {
        Self {
            source: Box::new(source),
            cache: Mutex::new(Cache::default()),
        }
    }

    /// Transforma el XML con la hoja indicada y devuelve el texto exacto.
    pub fn build(&self, xml: &str, xslt_location: &str) -> Result<String, CadenaOrigenError> {
        let document = Document::parse(xml).map_err(CadenaOrigenError::DocumentXml)?;
        self.build_parsed(&document, xslt_location)
    }

    /// Elige la hoja por la raíz y la versión del CFDI, las Retenciones o el timbre.
    pub fn build_for_document(&self, xml: &str) -> Result<String, CadenaOrigenError> {
        let document = Document::parse(xml).map_err(CadenaOrigenError::DocumentXml)?;
        self.build_parsed(&document, document_location(document.root_element())?)
    }

    /// Genera la cadena de un timbre independiente o del timbre de un CFDI.
    pub fn build_tfd(&self, xml: &str) -> Result<String, CadenaOrigenError> {
        let document = Document::parse(xml).map_err(CadenaOrigenError::DocumentXml)?;
        let root = document.root_element();
        if root.has_tag_name((TFD, "TimbreFiscalDigital")) {
            return self.build_parsed(&document, document_location(root)?);
        }
        let Some(ns @ (CFDI_3 | CFDI_4)) = root.tag_name().namespace() else {
            return Err(CadenaOrigenError::MissingTfd);
        };
        if root.tag_name().name() != "Comprobante" {
            return Err(CadenaOrigenError::MissingTfd);
        }
        let mut stamps = root
            .children()
            .filter(|node| node.has_tag_name((ns, "Complemento")))
            .flat_map(|node| node.children())
            .filter(|node| node.has_tag_name((TFD, "TimbreFiscalDigital")));
        let stamp = stamps.next().ok_or(CadenaOrigenError::MissingTfd)?;
        if stamps.next().is_some() {
            return Err(CadenaOrigenError::MultipleTfd);
        }
        self.build(&standalone(xml, stamp)?, document_location(stamp)?)
    }

    fn build_parsed(
        &self,
        document: &Document<'_>,
        location: &str,
    ) -> Result<String, CadenaOrigenError> {
        let location = normalize(location)?;
        let stylesheet = self
            .cache
            .lock()
            .map_err(|_| {
                CadenaOrigenError::Evaluation("caché de hojas XSLT no disponible".to_owned())
            })?
            .get(self.source.as_ref(), &location)?;
        stylesheet.transform(document)
    }
}

/// Genera la cadena de un timbre independiente o del timbre de un CFDI con las hojas incluidas.
pub fn build_tfd(xml: &str) -> Result<String, CadenaOrigenError> {
    static BUILDER: OnceLock<CadenaOrigenBuilder> = OnceLock::new();
    BUILDER.get_or_init(CadenaOrigenBuilder::new).build_tfd(xml)
}

fn document_location(root: Node<'_, '_>) -> Result<&'static str, CadenaOrigenError> {
    use CfdiDefaultLocations as Locations;

    let tag = root.tag_name();
    let legacy = root.attribute("version");
    let version = root.attribute("Version");
    let location = match (tag.namespace(), tag.name(), version, legacy) {
        (Some(CFDI_3), "Comprobante", Some("3.3"), _) => Locations::XSLT_33,
        (Some(CFDI_3), "Comprobante", _, Some("3.2")) => Locations::XSLT_32,
        (Some(CFDI_4), "Comprobante", Some("4.0"), _) => Locations::XSLT_40,
        (Some(RETENCIONES_1), "Retenciones", Some("1.0"), _) => Locations::RETENCIONES_10,
        (Some(RETENCIONES_2), "Retenciones", Some("2.0"), _) => Locations::RETENCIONES_20,
        (Some(TFD), "TimbreFiscalDigital", Some("1.1"), _) => Locations::TFD_11,
        (Some(TFD), "TimbreFiscalDigital", _, Some("1.0")) => Locations::TFD_10,
        _ => {
            let version = version.or(legacy).unwrap_or("sin versión");
            return Err(CadenaOrigenError::UnsupportedDocument(format!(
                "{} ({version})",
                tag.name()
            )));
        }
    };
    Ok(location)
}

// Conserva el XML del timbre y materializa las declaraciones de espacio de
// nombres que el nodo original heredaba del comprobante.
fn standalone(xml: &str, node: Node<'_, '_>) -> Result<String, CadenaOrigenError> {
    let element = &xml[node.range()];
    let mut reader = Reader::from_str(element);
    let event = reader
        .read_event()
        .map_err(|err| CadenaOrigenError::ExtractTfd(err.to_string()))?;
    let (mut tag, empty) = match event {
        Event::Start(tag) => (tag.into_owned(), false),
        Event::Empty(tag) => (tag.into_owned(), true),
        _ => {
            return Err(CadenaOrigenError::ExtractTfd(
                "se esperaba un elemento".to_owned(),
            ));
        }
    };

    for ns in node.namespaces() {
        let name = ns
            .name()
            .map_or("xmlns".to_owned(), |prefix| format!("xmlns:{prefix}"));
        if tag
            .try_get_attribute(&name)
            .map_err(|err| CadenaOrigenError::ExtractTfd(err.to_string()))?
            .is_none()
        {
            tag.push_attribute((name.as_str(), ns.uri()));
        }
    }
    let mut writer = Writer::new(Vec::with_capacity(element.len()));
    writer
        .write_event(if empty {
            Event::Empty(tag)
        } else {
            Event::Start(tag)
        })
        .map_err(|err| CadenaOrigenError::ExtractTfd(err.to_string()))?;
    let mut standalone = String::from_utf8(writer.into_inner())
        .map_err(|err| CadenaOrigenError::ExtractTfd(err.to_string()))?;
    standalone.push_str(&element[reader.buffer_position() as usize..]);
    Ok(standalone)
}
