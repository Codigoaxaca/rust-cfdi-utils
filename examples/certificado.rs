//! Firma los datos de prueba con el .cer y el .key distribuidos por el SAT.

use std::path::Path;

use cfdiutils::certificado::{Credential, SignatureAlgorithm};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/assets/certs");
    let cred = Credential::open_files(
        dir.join("EKU9003173C9.cer"),
        dir.join("EKU9003173C9.key"),
        "12345678a", // Contraseña del juego de pruebas público.
    )?;
    let data = std::fs::read(dir.join("data-to-sign.txt"))?;
    let sello = cred.sign_base64(&data, SignatureAlgorithm::Sha256)?;
    assert!(cred.verify_base64(&data, &sello, SignatureAlgorithm::Sha256)?);
    println!("RFC: {}", cred.rfc());
    println!("NoCertificado: {}", cred.certificado().no_certificado());
    println!("Sello: {sello}");
    Ok(())
}
