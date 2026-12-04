use std::{fmt, path::Path};

use base64::prelude::{BASE64_STANDARD, Engine as _};
use cbc::cipher::{BlockModeDecrypt, KeyIvInit, block_padding::Pkcs7};
use md5::{Digest, Md5};
use pkcs8::{
    EncodePrivateKey, EncodePublicKey, EncryptedPrivateKeyInfoRef, LineEnding, PrivateKeyInfoRef,
};
use rsa::{
    pkcs1::DecodeRsaPrivateKey,
    sha2::{Sha256, Sha384, Sha512},
};
use sha1::Sha1;
use zeroize::Zeroizing;

use super::{Certificado, CertificadoError, Result, SignatureAlgorithm, read_file};

/// Llave privada RSA lista para firmar. Su representación de depuración omite el secreto.
pub struct PrivateKey(rsa::PrivateKey);

impl fmt::Debug for PrivateKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PrivateKey").finish_non_exhaustive()
    }
}

impl PrivateKey {
    /// Abre el .key cifrado del SAT o una llave DER PKCS#8 o PKCS#1 sin cifrar.
    pub fn from_der(bytes: &[u8], password: impl AsRef<[u8]>) -> Result<Self> {
        if let Ok(encrypted) = EncryptedPrivateKeyInfoRef::try_from(bytes) {
            return Self::decrypt(&encrypted, password.as_ref());
        }
        Self::pkcs8(bytes).or_else(|_| Self::pkcs1(bytes))
    }

    fn pkcs8(bytes: &[u8]) -> Result<Self> {
        let info = PrivateKeyInfoRef::try_from(bytes).map_err(|_| CertificadoError::PrivateKey)?;
        if info.algorithm.oid != rsa::pkcs1::ALGORITHM_OID {
            return Err(CertificadoError::PrivateKey);
        }
        rsa::PrivateKey::try_from(info)
            .map(Self)
            .map_err(|_| CertificadoError::PrivateKey)
    }

    fn pkcs1(bytes: &[u8]) -> Result<Self> {
        rsa::PrivateKey::from_pkcs1_der(bytes)
            .map(Self)
            .map_err(|_| CertificadoError::PrivateKey)
    }

    fn decrypt(encrypted: &EncryptedPrivateKeyInfoRef<'_>, password: &[u8]) -> Result<Self> {
        let doc = encrypted
            .decrypt(password)
            .map_err(|_| CertificadoError::EncryptedKey)?;
        Self::pkcs8(doc.as_bytes())
    }

    /// Abre PEM PKCS#8, PKCS#1 o un PEM tradicional protegido con DES-EDE3-CBC.
    pub fn from_pem(text: &str, password: impl AsRef<[u8]>) -> Result<Self> {
        let text = text.trim();
        let mut lines = text.lines();
        if lines.next() == Some("-----BEGIN RSA PRIVATE KEY-----")
            && lines.next() == Some("Proc-Type: 4,ENCRYPTED")
        {
            return legacy_pem(lines, password.as_ref()).map(Self);
        }
        let (label, doc) =
            pkcs8::SecretDocument::from_pem(text).map_err(|_| CertificadoError::Pem)?;
        match label {
            "PRIVATE KEY" => Self::pkcs8(doc.as_bytes()),
            "RSA PRIVATE KEY" => Self::pkcs1(doc.as_bytes()),
            "ENCRYPTED PRIVATE KEY" => {
                let encrypted = EncryptedPrivateKeyInfoRef::try_from(doc.as_bytes())
                    .map_err(|_| CertificadoError::EncryptedKey)?;
                Self::decrypt(&encrypted, password.as_ref())
            }
            _ => Err(CertificadoError::Pem),
        }
    }

    /// Detecta el formato por el contenido. Para llaves sin cifrar puede usar una contraseña vacía.
    pub fn from_bytes(bytes: &[u8], password: impl AsRef<[u8]>) -> Result<Self> {
        if bytes.trim_ascii_start().starts_with(b"-----BEGIN ") {
            Self::from_pem(
                std::str::from_utf8(bytes).map_err(|_| CertificadoError::Pem)?,
                password,
            )
        } else {
            Self::from_der(bytes, password)
        }
    }

    /// Abre una llave local y borra el búfer de lectura al terminar.
    pub fn from_file(path: impl AsRef<Path>, password: impl AsRef<[u8]>) -> Result<Self> {
        Self::from_bytes(&Zeroizing::new(read_file(path.as_ref())?), password)
    }

    /// Firma los datos originales con RSA PKCS#1 v1.5 y devuelve el sello binario.
    pub fn sign(&self, data: &[u8], algorithm: SignatureAlgorithm) -> Result<Vec<u8>> {
        let signature = match algorithm {
            SignatureAlgorithm::Sha256 => self.0.pkcs1v15_sign::<Sha256>(data),
            SignatureAlgorithm::Sha1 => self.0.pkcs1v15_sign::<Sha1>(data),
            SignatureAlgorithm::Sha384 => self.0.pkcs1v15_sign::<Sha384>(data),
            SignatureAlgorithm::Sha512 => self.0.pkcs1v15_sign::<Sha512>(data),
        };
        Ok(signature?)
    }

    /// Firma y devuelve el sello Base64 sin saltos de línea.
    pub fn sign_base64(&self, data: &[u8], algorithm: SignatureAlgorithm) -> Result<String> {
        Ok(BASE64_STANDARD.encode(self.sign(data, algorithm)?))
    }

    /// Compara la parte pública de la llave con la del certificado.
    pub fn belongs_to(&self, certificado: &Certificado) -> bool {
        self.0.as_public_key() == &certificado.public_key
    }

    /// Exporta la llave pública como SubjectPublicKeyInfo en PEM.
    pub fn public_key_pem(&self) -> Result<String> {
        self.0
            .as_public_key()
            .to_public_key_pem(LineEnding::LF)
            .map_err(|_| CertificadoError::PublicKey)
    }

    /// Exporta la llave privada PKCS#8 sin cifrar. El búfer se borra al liberarlo.
    pub fn to_pem(&self) -> Result<Zeroizing<String>> {
        self.0
            .to_pkcs8_pem(LineEnding::LF)
            .map_err(|_| CertificadoError::PrivateKey)
    }

    /// Exporta la llave privada como PEM PKCS#8 cifrado con una contraseña.
    pub fn to_encrypted_pem(&self, password: impl AsRef<[u8]>) -> Result<Zeroizing<String>> {
        self.0
            .to_pkcs8_encrypted_pem(password, LineEnding::LF)
            .map_err(|_| CertificadoError::EncryptedKey)
    }
}

// El PEM tradicional de OpenSSL usa EVP_BytesToKey con MD5, una iteración
// y los ocho octetos del IV como sal. Solo se usa al importar este formato.
fn legacy_pem(mut lines: std::str::Lines<'_>, password: &[u8]) -> Result<rsa::PrivateKey> {
    let mut iv = [0u8; 8];
    let iv_hex = lines
        .next()
        .and_then(|s| s.strip_prefix("DEK-Info: DES-EDE3-CBC,"))
        .ok_or(CertificadoError::Pem)?;
    hex::decode_to_slice(iv_hex, &mut iv).map_err(|_| CertificadoError::Pem)?;
    if lines.next() != Some("") || lines.next_back() != Some("-----END RSA PRIVATE KEY-----") {
        return Err(CertificadoError::Pem);
    }
    let body = lines.collect::<String>();
    let mut buf = Zeroizing::new(BASE64_STANDARD.decode(body)?);
    let mut key = Zeroizing::new([0u8; 24]);
    let first = Zeroizing::new(<[u8; 16]>::from(
        Md5::new()
            .chain_update(password)
            .chain_update(iv)
            .finalize(),
    ));
    let second = Zeroizing::new(<[u8; 16]>::from(
        Md5::new()
            .chain_update(first.as_slice())
            .chain_update(password)
            .chain_update(iv)
            .finalize(),
    ));
    key[..16].copy_from_slice(&*first);
    key[16..].copy_from_slice(&second[..8]);
    let plain = cbc::Decryptor::<des::TdesEde3>::new((&*key).into(), (&iv).into())
        .decrypt_padded::<Pkcs7>(&mut buf)
        .map_err(|_| CertificadoError::EncryptedKey)?;
    rsa::PrivateKey::from_pkcs1_der(plain).map_err(|_| CertificadoError::EncryptedKey)
}

impl AsRef<PrivateKey> for PrivateKey {
    fn as_ref(&self) -> &PrivateKey {
        self
    }
}
