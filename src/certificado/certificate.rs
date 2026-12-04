use std::path::Path;

use base64::prelude::{BASE64_STANDARD, Engine as _};
use jiff::Timestamp;
use pkcs8::der::{Decode, Encode, Tag, Tagged, asn1::BmpString, pem, referenced::OwnedToRef};
use pkcs8::{EncodePublicKey, LineEnding};
use rsa::sha2::{Sha256, Sha384, Sha512};
use sha1::Sha1;
use x509_cert::{
    Certificate,
    ext::pkix::{KeyUsage, KeyUsages},
    name::Name,
};

use super::{
    CertificadoError, PrivateKey, Result, SatCertificateNumber, SerialNumber, SignatureAlgorithm,
    decode_base64, read_file,
};

/// Tipo de credencial del contribuyente.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TipoCertificado {
    /// Certificado de sello digital.
    Csd,
    /// Firma electrónica avanzada (e.firma).
    Fiel,
}

/// Certificado RSA del SAT, incluidos los datos originales para el atributo Certificado.
#[derive(Debug, Clone)]
pub struct Certificado {
    der: Vec<u8>,
    pub(super) public_key: rsa::PublicKey,
    serial: SerialNumber,
    key_usage: Option<KeyUsage>,
    subject: Vec<(String, String)>,
    issuer: Vec<(String, String)>,
    valid_from: Timestamp,
    valid_to: Timestamp,
}

impl Certificado {
    /// Lee un certificado X.509 DER con número de serie del SAT.
    pub fn from_der(bytes: &[u8]) -> Result<Self> {
        let cert = Certificate::from_der(bytes)?;
        let tbs = cert.tbs_certificate();
        let serial = SerialNumber::from_bytes(tbs.serial_number().as_bytes());
        if !serial
            .as_ascii()
            .is_some_and(SatCertificateNumber::is_valid)
        {
            return Err(CertificadoError::SatCertificateNumber);
        }
        let spki = tbs.subject_public_key_info();
        if spki.algorithm.oid != rsa::pkcs1::ALGORITHM_OID {
            return Err(CertificadoError::PublicKey);
        }
        let public_key = rsa::PublicKey::try_from(spki.owned_to_ref())
            .map_err(|_| CertificadoError::PublicKey)?;
        Ok(Self {
            der: bytes.to_owned(),
            public_key,
            serial,
            key_usage: tbs.get_extension::<KeyUsage>()?.map(|(_, usage)| usage),
            subject: attributes(tbs.subject())?,
            issuer: attributes(tbs.issuer())?,
            valid_from: timestamp(tbs.validity().not_before.to_system_time())?,
            valid_to: timestamp(tbs.validity().not_after.to_system_time())?,
        })
    }

    /// Lee el primer bloque CERTIFICATE de un PEM que puede incluir la llave pública.
    pub fn from_pem(text: &str) -> Result<Self> {
        let mut lines = text.lines().map(str::trim);
        lines
            .find(|line| *line == "-----BEGIN CERTIFICATE-----")
            .ok_or(CertificadoError::Pem)?;
        let mut body = String::new();
        for line in lines {
            if line == "-----END CERTIFICATE-----" {
                return Self::from_der(&decode_base64(&body)?);
            }
            body.push_str(line);
        }
        Err(CertificadoError::Pem)
    }

    /// Detecta DER o PEM por el contenido.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.trim_ascii_start().starts_with(b"-----BEGIN ") {
            Self::from_pem(std::str::from_utf8(bytes).map_err(|_| CertificadoError::Pem)?)
        } else {
            Self::from_der(bytes)
        }
    }

    /// Abre un archivo local en cualquiera de los dos formatos.
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self> {
        Self::from_bytes(&read_file(path.as_ref())?)
    }

    /// Lee el atributo Certificado de un CFDI y admite espacios y saltos de línea.
    pub fn from_base64(text: &str) -> Result<Self> {
        Self::from_der(&decode_base64(text)?)
    }

    fn attribute(&self, name: &str) -> Option<&str> {
        self.subject
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.trim())
            .filter(|value| !value.is_empty())
    }

    /// RFC del titular en x500UniqueIdentifier, o texto vacío si está ausente.
    pub fn rfc(&self) -> &str {
        self.attribute("x500UniqueIdentifier")
            .unwrap_or_default()
            .split('/')
            .next()
            .unwrap_or_default()
            .trim()
    }

    /// RFC del representante que figura después del separador en x500UniqueIdentifier.
    pub fn rfc_representante_legal(&self) -> Option<&str> {
        self.attribute("x500UniqueIdentifier")?
            .split_once('/')
            .map(|(_, second)| second.trim())
            .filter(|s| !s.is_empty())
    }

    /// CURP en serialNumber del sujeto. En personas morales puede ser la del representante.
    pub fn curp(&self) -> Option<&str> {
        self.attribute("serialNumber")?
            .split('/')
            .map(str::trim)
            .find(|s| !s.is_empty())
    }

    /// Nombre o razón social del titular, tomado de CN, O o name.
    pub fn nombre(&self) -> &str {
        self.attribute("CN")
            .or_else(|| self.attribute("O"))
            .or_else(|| self.attribute("name"))
            .unwrap_or_default()
    }

    /// Unidad organizacional (OU) del sujeto.
    pub fn sucursal(&self) -> Option<&str> {
        self.attribute("OU")
    }

    /// Distingue los perfiles de keyUsage del SAT. En perfiles distintos o sin
    /// esa extensión usa la presencia de OU, como phpcfdi/credentials.
    pub fn tipo(&self) -> TipoCertificado {
        if let Some(KeyUsage(usage)) = self.key_usage {
            let csd = KeyUsages::DigitalSignature | KeyUsages::NonRepudiation;
            if usage == csd {
                return TipoCertificado::Csd;
            }
            if usage == csd | KeyUsages::DataEncipherment | KeyUsages::KeyAgreement {
                return TipoCertificado::Fiel;
            }
        }
        if self.sucursal().is_some() {
            TipoCertificado::Csd
        } else {
            TipoCertificado::Fiel
        }
    }

    /// Número de serie X.509.
    pub fn serial_number(&self) -> &SerialNumber {
        &self.serial
    }

    /// Veinte dígitos de NoCertificado con sus ceros iniciales.
    pub fn no_certificado(&self) -> String {
        // from_der valida los veinte octetos antes de construir el certificado.
        self.serial
            .as_bytes()
            .iter()
            .copied()
            .map(char::from)
            .collect()
    }

    /// Primer instante de vigencia.
    ///
    /// ```
    /// use cfdiutils::certificado::Certificado;
    ///
    /// let certificado = Certificado::from_file("tests/assets/certs/EKU9003173C9.cer")?;
    /// // en la zona horaria del centro de México
    /// let desde = certificado.valid_from().in_tz("America/Mexico_City")?;
    /// println!("Vigente desde {}", desde.strftime("%Y-%m-%d %H:%M:%S"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn valid_from(&self) -> Timestamp {
        self.valid_from
    }

    /// Último instante de vigencia.
    pub fn valid_to(&self) -> Timestamp {
        self.valid_to
    }

    /// Comprueba el periodo de vigencia, incluidos ambos extremos.
    ///
    /// ```
    /// use cfdiutils::certificado::Certificado;
    ///
    /// let certificado = Certificado::from_file("tests/assets/certs/EKU9003173C9.cer")?;
    /// let vigente_hoy = certificado.is_valid_at(jiff::Timestamp::now());
    /// # let _ = vigente_hoy;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn is_valid_at(&self, instant: Timestamp) -> bool {
        (self.valid_from..=self.valid_to).contains(&instant)
    }

    /// Atributos del sujeto en orden de aparición. Conserva los nombres repetidos.
    pub fn subject(&self) -> &[(String, String)] {
        &self.subject
    }

    /// Atributos del emisor en orden de aparición.
    pub fn issuer(&self) -> &[(String, String)] {
        &self.issuer
    }

    /// Octetos originales del certificado.
    pub fn der(&self) -> &[u8] {
        &self.der
    }

    /// Codifica el certificado en PEM con finales de línea LF.
    pub fn pem(&self) -> Result<String> {
        pem::encode_string("CERTIFICATE", LineEnding::LF, self.der())
            .map_err(|_| CertificadoError::Pem)
    }

    /// Codifica el certificado en Base64 en una sola línea para el CFDI.
    pub fn to_base64(&self) -> String {
        BASE64_STANDARD.encode(self.der())
    }

    /// Exporta la llave pública como SubjectPublicKeyInfo en PEM.
    pub fn public_key_pem(&self) -> Result<String> {
        self.public_key
            .to_public_key_pem(LineEnding::LF)
            .map_err(|_| CertificadoError::PublicKey)
    }

    /// Comprueba que la llave privada corresponda al certificado.
    pub fn belongs_to(&self, key: &PrivateKey) -> bool {
        key.belongs_to(self)
    }

    /// Verifica el sello sobre los bytes originales. Una firma incorrecta produce false.
    pub fn verify(
        &self,
        data: &[u8],
        signature: &[u8],
        algorithm: SignatureAlgorithm,
    ) -> Result<bool> {
        let result = match algorithm {
            SignatureAlgorithm::Sha256 => {
                self.public_key.pkcs1v15_verify::<Sha256>(data, signature)
            }
            SignatureAlgorithm::Sha1 => self.public_key.pkcs1v15_verify::<Sha1>(data, signature),
            SignatureAlgorithm::Sha384 => {
                self.public_key.pkcs1v15_verify::<Sha384>(data, signature)
            }
            SignatureAlgorithm::Sha512 => {
                self.public_key.pkcs1v15_verify::<Sha512>(data, signature)
            }
        };
        match result {
            Ok(()) => Ok(true),
            Err(rsa::Error::Verification) => Ok(false),
            Err(error) => Err(error.into()),
        }
    }

    /// Decodifica un sello Base64 con posibles espacios y verifica su firma.
    pub fn verify_base64(
        &self,
        data: &[u8],
        signature: &str,
        algorithm: SignatureAlgorithm,
    ) -> Result<bool> {
        self.verify(data, &decode_base64(signature)?, algorithm)
    }
}

fn attributes(name: &Name) -> Result<Vec<(String, String)>> {
    name.iter()
        .map(|attribute| {
            let oid = attribute.oid.to_string();
            let key = match oid.as_str() {
                "2.5.4.3" => "CN",
                "2.5.4.5" => "serialNumber",
                "2.5.4.6" => "C",
                "2.5.4.7" => "L",
                "2.5.4.8" => "ST",
                "2.5.4.9" => "street",
                "2.5.4.10" => "O",
                "2.5.4.11" => "OU",
                "2.5.4.17" => "postalCode",
                "2.5.4.41" => "name",
                "2.5.4.45" => "x500UniqueIdentifier",
                "1.2.840.113549.1.9.1" => "emailAddress",
                "1.2.840.113549.1.9.2" => "unstructuredName",
                _ => &oid,
            };
            let value = &attribute.value;
            let bytes = value.value();
            let text = match value.tag() {
                Tag::TeletexString => bytes.iter().copied().map(char::from).collect(),
                Tag::BmpString => value.decode_as::<BmpString>()?.to_string(),
                Tag::Utf8String
                | Tag::PrintableString
                | Tag::Ia5String
                | Tag::NumericString
                | Tag::VisibleString => std::str::from_utf8(bytes)
                    .map_err(|_| pkcs8::der::Error::from(value.tag().value_error()))?
                    .to_owned(),
                _ => format!("#{}", hex::encode(value.to_der()?)),
            };
            Ok((key.to_owned(), text))
        })
        .collect()
}

impl AsRef<Certificado> for Certificado {
    fn as_ref(&self) -> &Certificado {
        self
    }
}

/// Convierte una fecha del certificado; las fechas X.509 fuera del rango de jiff
/// (años -9999 a 9999) se consideran un certificado inválido.
fn timestamp(time: std::time::SystemTime) -> Result<Timestamp> {
    Timestamp::try_from(time)
        .map_err(|_| CertificadoError::Certificate(pkcs8::der::ErrorKind::DateTime.into()))
}
