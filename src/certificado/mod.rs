//! Lectura de certificados y llaves del SAT, firma y verificación de sellos RSA.
//!
//! ```no_run
//! use cfdiutils::certificado::{Credential, SignatureAlgorithm};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let password = std::env::var("CSD_PASSWORD")?;
//! let cred = Credential::open_files("sello.cer", "sello.key", password)?;
//! let cadena = std::fs::read("cadena-original.txt")?;
//! let sello = cred.sign_base64(&cadena, SignatureAlgorithm::Sha256)?;
//! assert!(cred.verify_base64(&cadena, &sello, SignatureAlgorithm::Sha256)?);
//! # Ok(())
//! # }
//! ```

mod certificate;
mod credential;
mod private_key;
mod serial;

pub use certificate::{Certificado, TipoCertificado};
pub use credential::Credential;
pub use private_key::PrivateKey;
pub use serial::{SatCertificateNumber, SerialNumber};

use std::path::{Path, PathBuf};

use base64::prelude::{BASE64_STANDARD, Engine as _};
use thiserror::Error;

/// Algoritmo de resumen para sellos RSA PKCS#1 v1.5.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum SignatureAlgorithm {
    /// SHA-256, utilizado en CFDI 3.3 y 4.0.
    #[default]
    Sha256,
    /// SHA-1, para comprobantes históricos como CFDI 3.2.
    Sha1,
    /// SHA-384.
    Sha384,
    /// SHA-512.
    Sha512,
}

/// Fallo al leer una credencial o procesar un sello.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum CertificadoError {
    /// No se pudo abrir o leer el archivo indicado.
    #[error("No se pudo leer {path}: {source}")]
    File {
        /// Ruta que se intentó leer.
        path: PathBuf,
        /// Error del sistema de archivos.
        source: std::io::Error,
    },
    /// Estructura X.509 o atributo inválido.
    #[error("Certificado X.509 inválido: {0}")]
    Certificate(#[from] pkcs8::der::Error),
    /// Bloque PEM ausente o mal formado.
    #[error("El contenido PEM no contiene un bloque válido del tipo esperado")]
    Pem,
    /// Contenido Base64 inválido.
    #[error("Codificación Base64 inválida: {0}")]
    Base64(#[from] base64::DecodeError),
    /// Número de serie mal formado.
    #[error("Representación inválida del número de serie")]
    SerialNumber,
    /// El número de certificado del SAT debe constar de veinte dígitos ASCII.
    #[error("El número de certificado del SAT debe contener veinte dígitos ASCII")]
    SatCertificateNumber,
    /// La llave pública del certificado no es RSA válida para sellos PKCS#1.
    #[error("El certificado debe contener una llave pública RSA para sellos PKCS#1")]
    PublicKey,
    /// Formato o contenido de llave privada RSA inválido.
    #[error("Formato o contenido de llave privada RSA inválido")]
    PrivateKey,
    /// Fallo al abrir la llave protegida.
    #[error("No se pudo abrir la llave cifrada. Compruebe la contraseña y el formato")]
    EncryptedKey,
    /// Llave privada y certificado de pares distintos.
    #[error("La llave privada no corresponde al certificado")]
    KeyMismatch,
    /// Falló una operación de firma o verificación.
    #[error("Falló la operación RSA: {0}")]
    Rsa(#[from] rsa::Error),
}

type Result<T> = std::result::Result<T, CertificadoError>;

fn read_file(path: &Path) -> Result<Vec<u8>> {
    std::fs::read(path).map_err(|source| CertificadoError::File {
        path: path.to_owned(),
        source,
    })
}

fn decode_base64(text: &str) -> Result<Vec<u8>> {
    let compact: Vec<_> = text.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    Ok(BASE64_STANDARD.decode(compact)?)
}
