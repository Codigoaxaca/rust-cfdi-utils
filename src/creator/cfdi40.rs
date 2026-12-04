use std::path::Path;
use std::sync::Arc;

use crate::cadena_origen::{CadenaOrigenBuilder, CfdiDefaultLocations};
use crate::certificado::{Certificado, PrivateKey, SignatureAlgorithm};
use crate::cfdi::{Cfdi, CfdiVersion};
use crate::elements::NodeWrapper;
use crate::elements::cfdi40::Comprobante;
use crate::nodes::{IntoAttributes, NsDefinitionsMover, XmlError, XmlWriterOptions};
use crate::sumas::SumasConceptos;
use crate::validate::{Asserts, CfdiValidator40, Status};

use super::{CreatorError, nombre_emisor};

/// Crea y sella un CFDI 4.0.
///
/// ```
/// use cfdiutils::attrs;
/// use cfdiutils::certificado::Credential;
/// use cfdiutils::creator::CfdiCreator40;
///
/// let csd = Credential::open_files(
///     "tests/assets/certs/EKU9003173C9.cer",
///     "tests/assets/certs/EKU9003173C9.key",
///     "12345678a",
/// )?;
///
/// let mut creator = CfdiCreator40::new(attrs! {
///     "Serie" => "XXX",
///     "Folio" => "0000123456",
///     "Fecha" => "2024-01-13T14:15:16",
///     "FormaPago" => "01",
///     "Moneda" => "MXN",
///     "TipoDeComprobante" => "I",
///     "Exportacion" => "01",
///     "MetodoPago" => "PUE",
///     "LugarExpedicion" => "52000",
/// });
/// creator.put_certificado(csd.certificado());
///
/// let comprobante = creator.comprobante_mut();
/// comprobante.add_emisor(attrs! {"RegimenFiscal" => "601"});
/// comprobante.add_receptor(attrs! {
///     "Rfc" => "COSC8001137NA",
///     "Nombre" => "CARLOS CORTES SOTO",
///     "DomicilioFiscalReceptor" => "01000",
///     "RegimenFiscalReceptor" => "605",
///     "UsoCFDI" => "S01",
/// });
/// comprobante
///     .add_concepto(attrs! {
///         "ClaveProdServ" => "52161557",
///         "Cantidad" => "2",
///         "ClaveUnidad" => "H87",
///         "Descripcion" => "Consola de videojuegos",
///         "ValorUnitario" => "5000.00",
///         "Importe" => "10000.00",
///         "ObjetoImp" => "02",
///     })
///     .add_traslado(attrs! {
///         "Base" => "10000.00",
///         "Impuesto" => "002",
///         "TipoFactor" => "Tasa",
///         "TasaOCuota" => "0.160000",
///         "Importe" => "1600.00",
///     });
///
/// creator.add_sumas_conceptos(2);
/// creator.move_sat_definitions_to_comprobante();
/// creator.add_sello(&csd)?;
///
/// let xml = creator.as_xml();
/// assert!(xml.contains(r#"Total="11600.00""#));
/// # Ok::<(), cfdiutils::Error>(())
/// ```
#[derive(Clone)]
pub struct CfdiCreator40 {
    comprobante: Comprobante,
    certificado: Option<Certificado>,
    cadena_origen: Arc<CadenaOrigenBuilder>,
}

impl std::fmt::Debug for CfdiCreator40 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CfdiCreator40")
            .field("comprobante", &self.comprobante)
            .field(
                "certificado",
                &self.certificado.as_ref().map(Certificado::no_certificado),
            )
            .finish_non_exhaustive()
    }
}

impl Default for CfdiCreator40 {
    fn default() -> Self {
        Self::from_comprobante(Comprobante::default())
    }
}

impl CfdiCreator40 {
    /// Crea el comprobante con los atributos indicados.
    ///
    /// El nodo raíz ya incluye `xmlns:cfdi`, `xmlns:xsi`, `xsi:schemaLocation` y `Version="4.0"`.
    pub fn new(attributes: impl IntoAttributes) -> Self {
        Self::from_comprobante(Comprobante::new(attributes))
    }

    /// Crea el comprobante con los atributos indicados y le asigna el certificado
    /// (ver [`put_certificado`](Self::put_certificado)).
    pub fn with_certificado(attributes: impl IntoAttributes, certificado: &Certificado) -> Self {
        let mut creator = Self::new(attributes);
        creator.put_certificado(certificado);
        creator
    }

    /// Continúa trabajando con un comprobante existente.
    pub fn from_comprobante(comprobante: Comprobante) -> Self {
        Self {
            comprobante,
            certificado: None,
            cadena_origen: CadenaOrigenBuilder::shared(),
        }
    }

    /// Continúa trabajando con un CFDI 4.0 existente (por ejemplo, para volver a sellarlo).
    pub fn from_xml(xml: &str) -> crate::Result<Self> {
        let cfdi = Cfdi::from_xml(xml)?;
        if cfdi.version() != CfdiVersion::V40 {
            return Err(XmlError::Structure(format!(
                "se esperaba un CFDI 4.0 y se recibió la versión {}",
                cfdi.version()
            ))
            .into());
        }
        Ok(Self::from_comprobante(Comprobante::from_node(
            cfdi.into_node(),
        )))
    }

    /// Usa otro constructor de cadenas de origen (por ejemplo, con hojas XSLT locales).
    pub fn with_cadena_origen_builder(
        mut self,
        builder: impl Into<Arc<CadenaOrigenBuilder>>,
    ) -> Self {
        self.cadena_origen = builder.into();
        self
    }

    /// Nodo `cfdi:Comprobante`.
    pub fn comprobante(&self) -> &Comprobante {
        &self.comprobante
    }

    /// Nodo `cfdi:Comprobante` para agregar o modificar nodos.
    pub fn comprobante_mut(&mut self) -> &mut Comprobante {
        &mut self.comprobante
    }

    /// Consume el *creator* y devuelve el comprobante.
    pub fn into_comprobante(self) -> Comprobante {
        self.comprobante
    }

    /// Certificado asignado con [`put_certificado`](Self::put_certificado).
    pub fn certificado(&self) -> Option<&Certificado> {
        self.certificado.as_ref()
    }

    /// Asigna el certificado: escribe `NoCertificado` y `Certificado`, y en el nodo
    /// `cfdi:Emisor` el `Rfc` y el `Nombre` del certificado (sin régimen de capital si es
    /// persona moral, como lo pide CFDI 4.0).
    ///
    /// Si necesitas un nombre distinto, modifícalo después en el emisor.
    pub fn put_certificado(&mut self, certificado: &Certificado) {
        self.put_certificado_with(certificado, true);
    }

    /// Igual que [`put_certificado`](Self::put_certificado), pero solo escribe el `Rfc` y el
    /// `Nombre` del emisor si `put_emisor_rfc_nombre` es verdadero.
    pub fn put_certificado_with(&mut self, certificado: &Certificado, put_emisor_rfc_nombre: bool) {
        self.comprobante
            .set_attribute("NoCertificado", certificado.no_certificado());
        self.comprobante
            .set_attribute("Certificado", certificado.to_base64());
        if put_emisor_rfc_nombre {
            self.comprobante.add_emisor([
                ("Rfc", certificado.rfc().to_owned()),
                ("Nombre", nombre_emisor(certificado)),
            ]);
        }
        self.certificado = Some(certificado.clone());
    }

    /// Calcula las sumas de los conceptos sin modificar el comprobante.
    pub fn build_sumas_conceptos(&self, precision: u32) -> SumasConceptos {
        SumasConceptos::new(&self.comprobante, precision)
    }

    /// Calcula y escribe `SubTotal`, `Descuento`, `Total` y el nodo `cfdi:Impuestos` a partir
    /// de los conceptos, con `precision` decimales (normalmente 2). Devuelve las sumas.
    pub fn add_sumas_conceptos(&mut self, precision: u32) -> SumasConceptos {
        let sumas = self.build_sumas_conceptos(precision);
        sumas.write_to(&mut self.comprobante);
        sumas
    }

    /// Mueve las declaraciones `xmlns:*` y `xsi:schemaLocation` de los complementos del SAT
    /// al nodo `cfdi:Comprobante`, como lo recomienda el Anexo 20.
    pub fn move_sat_definitions_to_comprobante(&mut self) {
        NsDefinitionsMover::sat().process(&mut self.comprobante);
    }

    /// Genera la cadena de origen del comprobante tal como está.
    pub fn build_cadena_de_origen(&self) -> crate::Result<String> {
        Ok(self
            .cadena_origen
            .build(&self.as_xml(), CfdiDefaultLocations::XSLT_40)?)
    }

    /// Sella el comprobante: genera la cadena de origen, la firma con SHA-256 y escribe el
    /// atributo `Sello`.
    ///
    /// Acepta una [`PrivateKey`] o una
    /// [`Credential`](crate::certificado::Credential). Si el comprobante tiene certificado,
    /// verifica que la llave le corresponda.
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
        self.comprobante.set_attribute("Sello", "");
        let cadena = self.build_cadena_de_origen()?;
        let sello = key.sign_base64(cadena.as_bytes(), SignatureAlgorithm::Sha256)?;
        self.comprobante.set_attribute("Sello", sello);
        Ok(())
    }

    /// Valida el comprobante como CFDI 4.0 sellado pendiente de timbrar: estructura, reglas del
    /// Anexo 20, sumas, sello y certificado.
    ///
    /// No usa la red. Para validar también contra los esquemas XSD (feature `xsd`) configura
    /// un resolvedor y usa [`validate_with`](Self::validate_with):
    ///
    /// ```no_run
    /// # let creator = cfdiutils::creator::CfdiCreator40::default();
    /// use cfdiutils::resolver::XmlResolver;
    /// use cfdiutils::validate::CfdiValidator40;
    ///
    /// let validator = CfdiValidator40::created().with_resolver(XmlResolver::default());
    /// let asserts = creator.validate_with(&validator);
    /// ```
    pub fn validate(&self) -> Asserts {
        self.validate_with(
            &CfdiValidator40::created().with_cadena_origen(Arc::clone(&self.cadena_origen)),
        )
    }

    /// Valida el comprobante con el validador indicado.
    pub fn validate_with(&self, validator: &CfdiValidator40) -> Asserts {
        let xml = self.as_xml();
        validator.validate_xml(&xml).unwrap_or_else(|error| {
            let mut asserts = Asserts::new();
            asserts.put(
                "XML",
                Some("El comprobante es un documento XML válido"),
                Some(Status::Error),
                Some(&error.to_string()),
            );
            asserts.set_must_stop(true);
            asserts
        })
    }

    /// XML del comprobante con declaración e indentación.
    pub fn as_xml(&self) -> String {
        self.comprobante.to_xml()
    }

    /// XML del comprobante con opciones de escritura personalizadas.
    pub fn as_xml_with(&self, options: &XmlWriterOptions) -> String {
        self.comprobante.to_xml_with(options)
    }

    /// Guarda el XML del comprobante en un archivo.
    pub fn save_xml(&self, path: impl AsRef<Path>) -> std::io::Result<()> {
        std::fs::write(path, self.as_xml())
    }
}
