use std::path::Path;
use std::sync::Arc;

use crate::cadena_origen::{CadenaOrigenBuilder, CfdiDefaultLocations};
use crate::certificado::{Certificado, PrivateKey, SignatureAlgorithm};
use crate::elements::NodeWrapper;
use crate::elements::retenciones20::Retenciones;
use crate::nodes::{IntoAttributes, Node, NsDefinitionsMover, XmlError, XmlWriterOptions};

use super::{CreatorError, nombre_emisor};

/// Crea y sella un CFDI de retenciones e información de pagos 2.0.
///
/// ```
/// use cfdiutils::attrs;
/// use cfdiutils::certificado::Credential;
/// use cfdiutils::creator::RetencionesCreator20;
///
/// let csd = Credential::open_files(
///     "tests/assets/certs/EKU9003173C9.cer",
///     "tests/assets/certs/EKU9003173C9.key",
///     "12345678a",
/// )?;
///
/// let mut creator = RetencionesCreator20::new(attrs! {
///     "FechaExp" => "2024-01-13T14:15:16",
///     "CveRetenc" => "14",
///     "LugarExpRetenc" => "45079",
/// });
/// creator.put_certificado(csd.certificado());
///
/// let retenciones = creator.retenciones_mut();
/// retenciones.add_emisor(attrs! {"RegimenFiscalE" => "601"});
/// retenciones.add_receptor(attrs! {"NacionalidadR" => "Nacional"}).add_nacional(attrs! {
///     "RfcR" => "COSC8001137NA",
///     "NomDenRazSocR" => "CARLOS CORTES SOTO",
///     "DomicilioFiscalR" => "01000",
/// });
/// retenciones.add_periodo(attrs! {"MesIni" => "05", "MesFin" => "05", "Ejercicio" => "2023"});
/// retenciones.add_totales(attrs! {
///     "MontoTotOperacion" => "55578643",
///     "MontoTotGrav" => "0",
///     "MontoTotExent" => "55578643",
///     "MontoTotRet" => "0",
/// });
///
/// creator.move_sat_definitions_to_retenciones();
/// creator.add_sello(&csd)?;
/// assert!(creator.as_xml().contains("Sello="));
/// # Ok::<(), cfdiutils::Error>(())
/// ```
#[derive(Clone)]
pub struct RetencionesCreator20 {
    retenciones: Retenciones,
    certificado: Option<Certificado>,
    cadena_origen: Arc<CadenaOrigenBuilder>,
}

impl std::fmt::Debug for RetencionesCreator20 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RetencionesCreator20")
            .field("retenciones", &self.retenciones)
            .field(
                "certificado",
                &self.certificado.as_ref().map(Certificado::no_certificado),
            )
            .finish_non_exhaustive()
    }
}

impl Default for RetencionesCreator20 {
    fn default() -> Self {
        Self::from_retenciones(Retenciones::default())
    }
}

impl RetencionesCreator20 {
    /// Crea el documento con los atributos indicados.
    ///
    /// El nodo raíz ya incluye `xmlns:retenciones`, `xmlns:xsi`, `xsi:schemaLocation` y
    /// `Version="2.0"`.
    pub fn new(attributes: impl IntoAttributes) -> Self {
        Self::from_retenciones(Retenciones::new(attributes))
    }

    /// Crea el documento con los atributos indicados y le asigna el certificado.
    pub fn with_certificado(attributes: impl IntoAttributes, certificado: &Certificado) -> Self {
        let mut creator = Self::new(attributes);
        creator.put_certificado(certificado);
        creator
    }

    /// Continúa trabajando con un documento existente.
    pub fn from_retenciones(retenciones: Retenciones) -> Self {
        Self {
            retenciones,
            certificado: None,
            cadena_origen: CadenaOrigenBuilder::shared(),
        }
    }

    /// Continúa trabajando con un CFDI de retenciones 2.0 existente.
    pub fn from_xml(xml: &str) -> crate::Result<Self> {
        let node = Node::from_xml(xml)?;
        let is_retenciones_20 = node.name() == "retenciones:Retenciones"
            && node.attr("xmlns:retenciones") == crate::elements::retenciones20::NAMESPACE
            && node.attr("Version") == "2.0";
        if !is_retenciones_20 {
            return Err(XmlError::Structure(
                "se esperaba el nodo raíz retenciones:Retenciones versión 2.0".to_owned(),
            )
            .into());
        }
        Ok(Self::from_retenciones(Retenciones::from_node(node)))
    }

    /// Usa otro constructor de cadenas de origen (por ejemplo, con hojas XSLT locales).
    pub fn with_cadena_origen_builder(
        mut self,
        builder: impl Into<Arc<CadenaOrigenBuilder>>,
    ) -> Self {
        self.cadena_origen = builder.into();
        self
    }

    /// Nodo `retenciones:Retenciones`.
    pub fn retenciones(&self) -> &Retenciones {
        &self.retenciones
    }

    /// Nodo `retenciones:Retenciones` para agregar o modificar nodos.
    pub fn retenciones_mut(&mut self) -> &mut Retenciones {
        &mut self.retenciones
    }

    /// Consume el *creator* y devuelve el documento.
    pub fn into_retenciones(self) -> Retenciones {
        self.retenciones
    }

    /// Certificado asignado con [`put_certificado`](Self::put_certificado).
    pub fn certificado(&self) -> Option<&Certificado> {
        self.certificado.as_ref()
    }

    /// Asigna el certificado: escribe `NoCertificado` y `Certificado`, y en el nodo
    /// `retenciones:Emisor` el `RfcE` y `NomDenRazSocE` del certificado (sin régimen de
    /// capital si es persona moral).
    pub fn put_certificado(&mut self, certificado: &Certificado) {
        self.retenciones
            .set_attribute("NoCertificado", certificado.no_certificado());
        self.retenciones
            .set_attribute("Certificado", certificado.to_base64());
        self.retenciones.add_emisor([
            ("RfcE", certificado.rfc().to_owned()),
            ("NomDenRazSocE", nombre_emisor(certificado)),
        ]);
        self.certificado = Some(certificado.clone());
    }

    /// Mueve las declaraciones `xmlns:*` y `xsi:schemaLocation` de los complementos del SAT
    /// al nodo raíz.
    pub fn move_sat_definitions_to_retenciones(&mut self) {
        NsDefinitionsMover::sat().process(&mut self.retenciones);
    }

    /// Genera la cadena de origen del documento tal como está.
    pub fn build_cadena_de_origen(&self) -> crate::Result<String> {
        Ok(self
            .cadena_origen
            .build(&self.as_xml(), CfdiDefaultLocations::RETENCIONES_20)?)
    }

    /// Sella el documento con SHA-256 y escribe el atributo `Sello`.
    ///
    /// Acepta una [`PrivateKey`] o una [`Credential`](crate::certificado::Credential). Si el
    /// documento tiene certificado, verifica que la llave le corresponda.
    pub fn add_sello(&mut self, key: impl AsRef<PrivateKey>) -> crate::Result<()> {
        let key = key.as_ref();
        if let Some(certificado) = &self.certificado
            && !key.belongs_to(certificado)
        {
            return Err(CreatorError::KeyMismatch {
                no_certificado: certificado.no_certificado(),
            }
            .into());
        }
        self.retenciones.set_attribute("Sello", "");
        let cadena = self.build_cadena_de_origen()?;
        let sello = key.sign_base64(cadena.as_bytes(), SignatureAlgorithm::Sha256)?;
        self.retenciones.set_attribute("Sello", sello);
        Ok(())
    }

    /// XML del documento con declaración e indentación.
    pub fn as_xml(&self) -> String {
        self.retenciones.to_xml()
    }

    /// XML del documento con opciones de escritura personalizadas.
    pub fn as_xml_with(&self, options: &XmlWriterOptions) -> String {
        self.retenciones.to_xml_with(options)
    }

    /// Guarda el XML del documento en un archivo.
    pub fn save_xml(&self, path: impl AsRef<Path>) -> std::io::Result<()> {
        std::fs::write(path, self.as_xml())
    }
}
