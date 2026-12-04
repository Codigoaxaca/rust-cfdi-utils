use std::path::Path;

use super::{Certificado, CertificadoError, PrivateKey, Result, SignatureAlgorithm};

/// Certificado y llave privada cuya correspondencia se comprobó al construirlos.
#[derive(Debug)]
pub struct Credential {
    certificado: Certificado,
    key: PrivateKey,
}

impl Credential {
    /// Construye el par a partir de objetos abiertos y comprueba su correspondencia.
    pub fn new(certificado: Certificado, key: PrivateKey) -> Result<Self> {
        if !key.belongs_to(&certificado) {
            return Err(CertificadoError::KeyMismatch);
        }
        Ok(Self { certificado, key })
    }

    /// Abre un .cer y su .key directamente del disco.
    pub fn open_files(
        cert: impl AsRef<Path>,
        key: impl AsRef<Path>,
        password: impl AsRef<[u8]>,
    ) -> Result<Self> {
        Self::new(
            Certificado::from_file(cert)?,
            PrivateKey::from_file(key, password)?,
        )
    }

    /// Abre certificado y llave en memoria. Detecta cada formato independientemente.
    pub fn from_bytes(cert: &[u8], key: &[u8], password: impl AsRef<[u8]>) -> Result<Self> {
        Self::new(
            Certificado::from_bytes(cert)?,
            PrivateKey::from_bytes(key, password)?,
        )
    }

    /// Certificado del par.
    pub fn certificado(&self) -> &Certificado {
        &self.certificado
    }

    /// Llave privada del par.
    pub fn private_key(&self) -> &PrivateKey {
        &self.key
    }

    /// RFC del titular del certificado.
    pub fn rfc(&self) -> &str {
        self.certificado.rfc()
    }

    /// Firma los datos originales y devuelve el sello binario.
    pub fn sign(&self, data: &[u8], algorithm: SignatureAlgorithm) -> Result<Vec<u8>> {
        self.key.sign(data, algorithm)
    }

    /// Sello en Base64 para el atributo Sello de un CFDI.
    pub fn sign_base64(&self, data: &[u8], algorithm: SignatureAlgorithm) -> Result<String> {
        self.key.sign_base64(data, algorithm)
    }

    /// Verifica un sello binario.
    pub fn verify(
        &self,
        data: &[u8],
        signature: &[u8],
        algorithm: SignatureAlgorithm,
    ) -> Result<bool> {
        self.certificado.verify(data, signature, algorithm)
    }

    /// Verifica un sello Base64.
    pub fn verify_base64(
        &self,
        data: &[u8],
        signature: &str,
        algorithm: SignatureAlgorithm,
    ) -> Result<bool> {
        self.certificado.verify_base64(data, signature, algorithm)
    }
}

impl AsRef<PrivateKey> for Credential {
    fn as_ref(&self) -> &PrivateKey {
        self.private_key()
    }
}

impl AsRef<Certificado> for Credential {
    fn as_ref(&self) -> &Certificado {
        self.certificado()
    }
}
