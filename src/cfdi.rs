//! Lectura de CFDI existentes.

use std::fmt;
use std::path::Path;

use crate::nodes::{Node, XmlError};
use crate::quickreader::QuickReader;

/// Namespace de CFDI 4.0.
pub const NAMESPACE_CFDI_40: &str = "http://www.sat.gob.mx/cfd/4";
/// Namespace de CFDI 3.2 y 3.3.
pub const NAMESPACE_CFDI_3: &str = "http://www.sat.gob.mx/cfd/3";

/// Versión de un CFDI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum CfdiVersion {
    /// CFDI 3.2 (atributo `version` en minúsculas).
    V32,
    /// CFDI 3.3.
    V33,
    /// CFDI 4.0.
    V40,
}

impl CfdiVersion {
    /// Versión como texto (`"4.0"`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::V32 => "3.2",
            Self::V33 => "3.3",
            Self::V40 => "4.0",
        }
    }

    /// Namespace del `cfdi:Comprobante` de la versión.
    pub fn namespace(&self) -> &'static str {
        match self {
            Self::V32 | Self::V33 => NAMESPACE_CFDI_3,
            Self::V40 => NAMESPACE_CFDI_40,
        }
    }

    /// Nombre del atributo que contiene la versión (`version` en 3.2, `Version` después).
    pub fn version_attribute(&self) -> &'static str {
        match self {
            Self::V32 => "version",
            Self::V33 | Self::V40 => "Version",
        }
    }

    /// Detecta la versión a partir del nodo `cfdi:Comprobante`.
    ///
    /// Verifica que el nodo raíz se llame `cfdi:Comprobante`, que el prefijo `cfdi` esté
    /// declarado con el namespace correcto y que el atributo de versión coincida.
    pub fn from_node(comprobante: &Node) -> Option<Self> {
        if comprobante.name() != "cfdi:Comprobante" {
            return None;
        }
        let namespace = comprobante.attr("xmlns:cfdi");
        [Self::V40, Self::V33, Self::V32]
            .into_iter()
            .find(|version| {
                version.namespace() == namespace
                    && comprobante.attr(version.version_attribute()) == version.as_str()
            })
    }
}

impl fmt::Display for CfdiVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::str::FromStr for CfdiVersion {
    type Err = XmlError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "3.2" => Ok(Self::V32),
            "3.3" => Ok(Self::V33),
            "4.0" => Ok(Self::V40),
            other => Err(XmlError::Structure(format!(
                "versión de CFDI desconocida: {other:?}"
            ))),
        }
    }
}

/// Un CFDI leído de un XML: contenido original, nodo raíz y versión.
///
/// ```
/// use cfdiutils::cfdi::{Cfdi, CfdiVersion};
///
/// let xml = std::fs::read_to_string("tests/assets/cfdi40-real.xml").unwrap();
/// let cfdi = Cfdi::from_xml(&xml).unwrap();
/// assert_eq!(cfdi.version(), CfdiVersion::V40);
///
/// // acceso con nodos (nombres exactos)
/// let emisor = cfdi.node().search_node(&["cfdi:Emisor"]).unwrap();
/// assert!(!emisor.attr("Rfc").is_empty());
///
/// // acceso con el lector rápido (sin prefijos ni mayúsculas)
/// let uuid = cfdi.quick_reader().path("complemento/timbreFiscalDigital").attr("uuid");
/// assert_eq!(Some(uuid), cfdi.uuid());
/// ```
#[derive(Debug, Clone)]
pub struct Cfdi {
    source: String,
    node: Node,
    version: CfdiVersion,
}

impl Cfdi {
    /// Lee un CFDI desde su contenido XML.
    pub fn from_xml(xml: &str) -> Result<Self, XmlError> {
        let node = Node::from_xml(xml)?;
        let version = CfdiVersion::from_node(&node).ok_or_else(|| {
            XmlError::Structure(
                "el documento no es un CFDI 3.2, 3.3 o 4.0: se esperaba el nodo raíz \
                 cfdi:Comprobante con el namespace y la versión correspondientes"
                    .to_owned(),
            )
        })?;
        Ok(Self {
            source: xml.to_owned(),
            node,
            version,
        })
    }

    /// Lee un CFDI desde un archivo.
    pub fn from_file(path: impl AsRef<Path>) -> crate::Result<Self> {
        let xml = std::fs::read_to_string(path)?;
        Ok(Self::from_xml(&xml)?)
    }

    /// Versión del CFDI.
    pub fn version(&self) -> CfdiVersion {
        self.version
    }

    /// Contenido XML original.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Nodo raíz `cfdi:Comprobante`.
    pub fn node(&self) -> &Node {
        &self.node
    }

    /// Consume el CFDI y devuelve el nodo raíz.
    pub fn into_node(self) -> Node {
        self.node
    }

    /// Lector rápido sobre el comprobante.
    pub fn quick_reader(&self) -> QuickReader<'_> {
        QuickReader::new(&self.node)
    }

    /// Nodo `tfd:TimbreFiscalDigital`, si el CFDI está timbrado.
    pub fn timbre_fiscal_digital(&self) -> Option<&Node> {
        self.node
            .search_node(&["cfdi:Complemento", "tfd:TimbreFiscalDigital"])
    }

    /// UUID (folio fiscal) del Timbre Fiscal Digital, si existe.
    pub fn uuid(&self) -> Option<&str> {
        self.timbre_fiscal_digital()
            .and_then(|tfd| tfd.get_attribute("UUID"))
    }
}

impl std::str::FromStr for Cfdi {
    type Err = XmlError;

    fn from_str(xml: &str) -> Result<Self, Self::Err> {
        Self::from_xml(xml)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(name: &str) -> String {
        std::fs::read_to_string(format!(
            "{}/tests/assets/{name}",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap()
    }

    #[test]
    fn detects_versions() {
        assert_eq!(
            Cfdi::from_xml(&asset("cfdi32-real.xml")).unwrap().version(),
            CfdiVersion::V32
        );
        assert_eq!(
            Cfdi::from_xml(&asset("cfdi33-real.xml")).unwrap().version(),
            CfdiVersion::V33
        );
        let cfdi = Cfdi::from_xml(&asset("cfdi40-real.xml")).unwrap();
        assert_eq!(cfdi.version(), CfdiVersion::V40);
        assert!(cfdi.uuid().is_some());
    }

    #[test]
    fn rejects_non_cfdi() {
        assert!(Cfdi::from_xml("<x/>").is_err());
        assert!(
            Cfdi::from_xml(
                r#"<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4" Version="3.3"/>"#
            )
            .is_err()
        );
        assert!(
            Cfdi::from_xml(
                r#"<c:Comprobante xmlns:c="http://www.sat.gob.mx/cfd/4" Version="4.0"/>"#
            )
            .is_err()
        );
    }
}
