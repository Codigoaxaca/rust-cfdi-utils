//! Interoperabilidad con certificados del SAT y sellos conocidos de OpenSSL.

use base64::prelude::{BASE64_STANDARD, Engine as _};
use cfdiutils::certificado::{
    Certificado, CertificadoError, Credential, PrivateKey, SatCertificateNumber,
    SignatureAlgorithm, TipoCertificado,
};
use chrono::{DateTime, TimeDelta};
use std::path::{Path, PathBuf};

const CERT: &[u8] = include_bytes!("assets/certs/EKU9003173C9.cer");
const KEY: &[u8] = include_bytes!("assets/certs/EKU9003173C9.key");
const PASSWORD: &str = "12345678a";
const DATA: &[u8] = include_bytes!("assets/certs/data-to-sign.txt");
const SIGNATURE: &[u8] = include_bytes!("assets/certs/data-sha256.bin");
const SIGNATURE_TEXT: &str = include_str!("assets/certs/data-sha256.txt");

fn asset(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/assets/certs")
        .join(name)
}

#[test]
fn los_siete_certificados_coinciden_con_openssl() {
    let sat = "SERVICIO DE ADMINISTRACION TRIBUTARIA";
    // Valores de openssl x509 -noout -serial -subject -dates, en UTC.
    let cases = [
        (
            "00001000000301246267.cer",
            "SOMG790807J57",
            "GIOVANI SOLIS MUÑOZ",
            "00001000000301246267",
            "2013-11-07T15:45:01Z",
            "2017-11-07T15:45:01Z",
        ),
        (
            "00001000000403258748.cer",
            "SAT970701NN3",
            sat,
            "00001000000403258748",
            "2016-08-01T17:30:49Z",
            "2020-08-01T17:30:49Z",
        ),
        (
            "00001000000708361114.cer",
            "SAT970701NN3",
            sat,
            "00001000000708361114",
            "2024-07-02T00:35:57Z",
            "2028-07-02T00:35:57Z",
        ),
        (
            "20001000000300022779.cer",
            "SUL010720JN8",
            "INDUSTRIAS CON CLASE SA DE CV",
            "20001000000300022779",
            "2016-10-21T22:26:00Z",
            "2020-10-21T22:26:00Z",
        ),
        (
            "30001000000500003456.cer",
            "SPR190613I52",
            "SAT PRUEBAS",
            "30001000000500003456",
            "2023-05-18T16:23:14Z",
            "2027-05-18T16:23:14Z",
        ),
        (
            "CSD09_AAA010101AAA.cer",
            "AAA010101AAA",
            "ACCEM SERVICIOS EMPRESARIALES SC",
            "30001000000300023705",
            "2017-05-18T03:54:54Z",
            "2021-05-18T03:54:54Z",
        ),
        (
            "EKU9003173C9.cer",
            "EKU9003173C9",
            "ESCUELA KEMPER URGATE SA DE CV",
            "30001000000500003416",
            "2023-05-18T11:43:51Z",
            "2027-05-18T11:43:51Z",
        ),
    ];
    for (file, rfc, name, number, start, end) in cases {
        let cert = Certificado::from_file(asset(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
        assert_eq!(cert.rfc(), rfc);
        assert_eq!(cert.nombre(), name);
        assert_eq!(cert.no_certificado(), number);
        assert_eq!(cert.serial_number().hexadecimal(), hex::encode(number));
        assert_eq!(
            cert.valid_from(),
            start.parse::<DateTime<chrono::Utc>>().unwrap()
        );
        assert_eq!(
            cert.valid_to(),
            end.parse::<DateTime<chrono::Utc>>().unwrap()
        );
        assert!(cert.is_valid_at(cert.valid_from()));
        assert!(cert.is_valid_at(cert.valid_to()));
        assert!(!cert.is_valid_at(cert.valid_from() - TimeDelta::seconds(1)));
        assert!(!cert.is_valid_at(cert.valid_to() + TimeDelta::seconds(1)));
        assert_eq!(cert.tipo(), TipoCertificado::Csd);
    }
}

#[test]
fn datos_del_titular_y_del_representante() {
    let moral = Certificado::from_der(CERT).unwrap();
    assert_eq!(moral.rfc_representante_legal(), Some("VADA800927DJ3"));
    assert_eq!(moral.curp(), Some("VADA800927HSRSRL05"));
    assert_eq!(moral.sucursal(), Some("Sucursal 1"));
    assert!(
        moral
            .subject()
            .contains(&("OU".into(), "Sucursal 1".into()))
    );
    let fisica = Certificado::from_file(asset("00001000000301246267.cer")).unwrap();
    assert_eq!(fisica.rfc_representante_legal(), None);
    assert_eq!(fisica.curp(), Some("SOMG790807HASLXV08"));
    assert!(fisica.issuer().contains(&("L".into(), "Cuauhtémoc".into())));
}

#[test]
fn certificados_en_pem_y_atributo_base64() {
    let cert = Certificado::from_pem(include_str!("assets/certs/EKU9003173C9.cer.pem")).unwrap();
    assert_eq!(cert.der(), CERT);
    assert_eq!(
        Certificado::from_bytes(cert.pem().unwrap().as_bytes())
            .unwrap()
            .der(),
        CERT
    );
    let b64 = cert.to_base64();
    assert!(!b64.contains('\n'));
    let spaced = format!(" {}\r\n\t{} ", &b64[..21], &b64[21..]);
    assert_eq!(Certificado::from_base64(&spaced).unwrap().der(), CERT);
    assert!(Certificado::from_base64("@@@@").is_err());
    assert!(Certificado::from_file(asset("certificate-with-error.pem")).is_err());
    assert!(Certificado::from_der(&CERT[..CERT.len() - 1]).is_err());
    assert!(Certificado::from_file(asset("inexistente")).is_err());
}

#[test]
fn el_sello_sha256_es_identico_byte_por_byte() {
    let credential = Credential::open_files(
        asset("EKU9003173C9.cer"),
        asset("EKU9003173C9.key"),
        PASSWORD,
    )
    .unwrap();
    let alg = SignatureAlgorithm::default();
    assert_eq!(alg, SignatureAlgorithm::Sha256);
    assert_eq!(credential.sign(DATA, alg).unwrap(), SIGNATURE);
    assert_eq!(
        credential.sign_base64(DATA, alg).unwrap(),
        SIGNATURE_TEXT.split_whitespace().collect::<String>()
    );
    assert!(credential.verify(DATA, SIGNATURE, alg).unwrap());
    assert!(credential.verify_base64(DATA, SIGNATURE_TEXT, alg).unwrap());
    assert!(!credential.verify(b"otros datos", SIGNATURE, alg).unwrap());
    assert!(!credential.verify(DATA, &SIGNATURE[..255], alg).unwrap());
    assert!(
        !credential
            .verify(DATA, SIGNATURE, SignatureAlgorithm::Sha1)
            .unwrap()
    );
    assert!(credential.verify_base64(DATA, "!?", alg).is_err());
    assert_eq!(credential.rfc(), "EKU9003173C9");
    for alg in [
        SignatureAlgorithm::Sha1,
        SignatureAlgorithm::Sha384,
        SignatureAlgorithm::Sha512,
    ] {
        assert!(
            credential
                .verify(DATA, &credential.sign(DATA, alg).unwrap(), alg)
                .unwrap()
        );
    }
}

#[test]
fn importacion_de_llaves_y_correspondencia() {
    let cert = Certificado::from_der(CERT).unwrap();
    let other = Certificado::from_file(asset("CSD09_AAA010101AAA.cer")).unwrap();
    let rsa_pem = include_str!("assets/certs/EKU9003173C9.key.pem");
    let encrypted_pem = include_str!("assets/certs/EKU9003173C9_password.key.pem");
    let (_, der) = pkcs8::SecretDocument::from_pem(rsa_pem).unwrap();
    for key in [
        PrivateKey::from_der(KEY, PASSWORD),
        PrivateKey::from_pem(rsa_pem, ""),
        PrivateKey::from_bytes(encrypted_pem.as_bytes(), PASSWORD),
        PrivateKey::from_der(der.as_bytes(), ""),
    ] {
        let key = key.unwrap();
        assert!(key.belongs_to(&cert));
        assert!(cert.belongs_to(&key));
        assert!(!other.belongs_to(&key));
        assert_eq!(
            cert.public_key_pem().unwrap(),
            key.public_key_pem().unwrap()
        );
        assert!(
            PrivateKey::from_pem(&key.to_pem().unwrap(), "")
                .unwrap()
                .belongs_to(&cert)
        );
        assert_eq!(format!("{key:?}"), "PrivateKey { .. }");
    }
    assert!(matches!(
        PrivateKey::from_der(KEY, "equivocada"),
        Err(CertificadoError::EncryptedKey)
    ));
    assert!(matches!(
        PrivateKey::from_pem(encrypted_pem, "equivocada"),
        Err(CertificadoError::EncryptedKey)
    ));
    assert!(matches!(
        Credential::from_bytes(other.der(), KEY, PASSWORD),
        Err(CertificadoError::KeyMismatch)
    ));
    assert!(PrivateKey::from_der(CERT, "").is_err());
}

#[test]
fn pkcs1_y_pem_tradicional_openssl() {
    use cbc::cipher::{BlockModeEncrypt, KeyIvInit, block_padding::Pkcs7};
    use pkcs8::{DecodePrivateKey, LineEnding};
    use rsa::pkcs1::EncodeRsaPrivateKey;
    let test_key_pem = include_str!("assets/certs/EKU9003173C9.key.pem");
    let rsa = rsa::PrivateKey::from_pkcs8_pem(test_key_pem).unwrap();
    let der = rsa.to_pkcs1_der().unwrap();
    let cert = Certificado::from_der(CERT).unwrap();
    assert!(
        PrivateKey::from_der(der.as_bytes(), "")
            .unwrap()
            .belongs_to(&cert)
    );
    let pem = der.to_pem("RSA PRIVATE KEY", LineEnding::LF).unwrap();
    assert!(PrivateKey::from_pem(&pem, "").unwrap().belongs_to(&cert));

    // Clave simétrica para el vector de pruebas, obtenida con
    // openssl enc -des-ede3-cbc -P -md md5 -pass pass:12345678a -S 1234567890abcdef
    let key = hex::decode("FC4090F8B4950F42A88F735FE0DA53E99E469CB136CAB06E").unwrap();
    let iv = hex::decode("1234567890abcdef").unwrap();
    let cipher = cbc::Encryptor::<des::TdesEde3>::new_from_slices(&key, &iv).unwrap();
    let mut buf = vec![0; der.as_bytes().len() + 8];
    let ciphertext = cipher
        .encrypt_padded_b2b::<Pkcs7>(der.as_bytes(), &mut buf)
        .unwrap();
    let body = BASE64_STANDARD.encode(ciphertext);
    let legacy = format!(
        "-----BEGIN RSA PRIVATE KEY-----\r\nProc-Type: 4,ENCRYPTED\r\nDEK-Info: DES-EDE3-CBC,1234567890abcdef\r\n\r\n{body}\r\n-----END RSA PRIVATE KEY-----\r\n"
    );
    assert!(
        PrivateKey::from_pem(&legacy, PASSWORD)
            .unwrap()
            .belongs_to(&cert)
    );
    assert!(PrivateKey::from_pem(&legacy, "equivocada").is_err());
}

#[test]
fn numero_y_url_exacta_del_sat() {
    let number = SatCertificateNumber::new("00001000000708361114").unwrap();
    assert_eq!(number.number(), "00001000000708361114");
    assert_eq!(
        number.remote_url(),
        "https://rdc.sat.gob.mx/rccf/000010/000007/08/36/11/00001000000708361114.cer"
    );
    for bad in [
        "",
        "0000100000070836111",
        "0000100000070836111A",
        "0000100000070836111１",
        "00001000000708361114\n",
    ] {
        assert!(SatCertificateNumber::new(bad).is_err());
    }
}

#[test]
fn key_usage_tiene_prioridad_sobre_la_sucursal() {
    // Perfil sintético FIEL sobre el DER de pruebas. Se prueba la lectura de
    // extensiones, independiente de la autenticación de la firma del emisor.
    let mut der = CERT.to_vec();
    let key_usage = [0x06, 3, 0x55, 0x1d, 0x0f, 4, 4, 3, 2, 6, 0xc0];
    let offset = der
        .windows(key_usage.len())
        .position(|ext| ext == key_usage)
        .unwrap();
    der[offset + 9..offset + 11].copy_from_slice(&[3, 0xd8]);
    let cert = Certificado::from_der(&der).unwrap();
    assert!(cert.sucursal().is_some());
    assert_eq!(cert.tipo(), TipoCertificado::Fiel);
}

#[test]
fn exportacion_pkcs8_cifrada() {
    let cred = Credential::from_bytes(CERT, KEY, PASSWORD).unwrap();
    let pem = cred
        .private_key()
        .to_encrypted_pem("nueva contraseña")
        .unwrap();
    assert!(pem.starts_with("-----BEGIN ENCRYPTED PRIVATE KEY-----"));
    assert!(
        PrivateKey::from_pem(&pem, "nueva contraseña")
            .unwrap()
            .belongs_to(cred.certificado())
    );
}
