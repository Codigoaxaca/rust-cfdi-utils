# Certificados, llaves y sellos del SAT

`Credential::open_files` abre el certificado `.cer` y la llave privada `.key` con su contraseña. Comprueba que ambos correspondan al mismo par RSA. Puede abrir certificados vencidos para verificar comprobantes históricos.

## Firmar una cadena original

```rust,no_run
use cfdiutils::certificado::{Credential, SignatureAlgorithm};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let password = std::env::var("CSD_PASSWORD")?;
    let cred = Credential::open_files("sello.cer", "sello.key", password)?;
    let cadena = std::fs::read("cadena-original.txt")?;

    let sello = cred.sign_base64(&cadena, SignatureAlgorithm::Sha256)?;
    let certificado = cred.certificado().to_base64();
    let numero = cred.certificado().no_certificado();
    println!("RFC {} · NoCertificado {numero}", cred.rfc());
    assert!(cred.verify_base64(&cadena, &sello, SignatureAlgorithm::Sha256)?);

    println!("Certificado: {certificado}");
    println!("Sello: {sello}");
    Ok(())
}
```

Pasa los bytes exactos de la cadena original. Un salto de línea adicional cambia el sello. CFDI 3.3 y 4.0 usan SHA-256, que es el valor de `SignatureAlgorithm::default()`. Para CFDI 3.2 usa `Sha1`. También están disponibles `Sha384` y `Sha512`. Los cuatro algoritmos emplean firmas RSA PKCS#1 v1.5.

Para ejecutar el ejemplo con los archivos públicos incluidos en este repositorio:

```sh
cargo run --example certificado
```

## Verificar un sello recibido

Para verificar basta con el atributo `Certificado`, el atributo `Sello` y la cadena original. Los lectores de Base64 admiten espacios y saltos de línea.

```rust
use cfdiutils::certificado::{Certificado, CertificadoError, SignatureAlgorithm};

fn verificar(atributo_certificado: &str, sello: &str, cadena: &[u8])
    -> Result<bool, CertificadoError>
{
    let cert = Certificado::from_base64(atributo_certificado)?;
    cert.verify_base64(cadena, sello, SignatureAlgorithm::Sha256)
}
```

Una firma diferente produce `Ok(false)`. Un error de formato en Base64 produce `Err`. La verificación comprueba la firma con la llave pública del certificado. La confianza en el emisor y la revocación requieren comprobaciones independientes.

## Datos del certificado

| Método | Valor |
| --- | --- |
| `rfc()`, `rfc_representante_legal()` | RFC del titular y RFC opcional del representante en `x500UniqueIdentifier`. |
| `curp()` | Primera CURP presente en el atributo de sujeto `serialNumber`. Para personas morales puede ser la del representante. |
| `nombre()`, `sucursal()` | Nombre o razón social y unidad organizacional opcional (`OU`). |
| `no_certificado()` | Texto de veinte dígitos para el CFDI, incluidos sus ceros iniciales. |
| `serial_number()` | Serie X.509. Ofrece `as_bytes()`, `as_ascii()`, `hexadecimal()` y `decimal()`. |
| `valid_from()`, `valid_to()`, `is_valid_at(instante)` | Instantes `jiff::Timestamp` (UTC) y consulta del intervalo de vigencia, incluidos ambos extremos. Usa `in_tz("America/Mexico_City")` para mostrarlos en hora local. |
| `tipo()` | `TipoCertificado::Csd` o `TipoCertificado::Fiel`. |
| `issuer()`, `subject()` | Pares de nombre corto y valor, en orden de aparición. Los atributos desconocidos conservan su OID. |
| `der()`, `pem()`, `to_base64()`, `public_key_pem()` | Certificado binario, PEM, Base64 de una línea y llave pública PEM. |

`tipo()` reconoce los perfiles de la extensión `keyUsage`. El CSD declara firma digital y no repudio. La FIEL agrega cifrado de datos y acuerdo de claves. Si falta la extensión o tiene otro perfil, una OU con valor se interpreta como CSD y su ausencia como FIEL. [Perfiles del SAT](https://developers.sw.com.mx/knowledge-base/como-diferenciar-entre-fiel-y-csd/) · [Criterio de OU de phpcfdi/credentials](https://github.com/phpcfdi/credentials/blob/master/src/Certificate.php)

Para reconstruir una serie se pueden usar `SerialNumber::from_bytes`, `from_hexadecimal` y `from_decimal`. La serie numérica se codifica en los octetos del entero X.509. En los certificados del SAT esos octetos son los caracteres ASCII de `NoCertificado`, por lo que `decimal()` y `no_certificado()` tienen resultados distintos.

```rust
use cfdiutils::certificado::{CertificadoError, SatCertificateNumber};

fn url_descarga(numero: &str) -> Result<String, CertificadoError> {
    Ok(SatCertificateNumber::new(numero)?.remote_url())
}
```

Por ejemplo, `00001000000708361114` corresponde a `https://rdc.sat.gob.mx/rccf/000010/000007/08/36/11/00001000000708361114.cer`.

## Importar y exportar llaves

`Certificado` y `PrivateKey` ofrecen `from_file`, `from_bytes`, `from_der` y `from_pem`. El certificado también admite `from_base64`. Los métodos de llave aceptan la contraseña como texto o bytes. Para llaves sin cifrar se puede pasar `""`.

| Entrada de llave | Compatibilidad |
| --- | --- |
| `.key` del SAT | DER PKCS#8 cifrado con PBES2, PBKDF2-HMAC-SHA1 y 3DES-CBC. |
| PKCS#8 DER y PEM | Llaves RSA sin cifrar y esquemas PBES2 admitidos por RustCrypto. |
| PKCS#1 DER y PEM | Llaves RSA de dos primos. |
| PEM tradicional de OpenSSL | `RSA PRIVATE KEY` con `Proc-Type: 4,ENCRYPTED` y `DEK-Info: DES-EDE3-CBC`. |

`Credential::from_bytes` carga un par desde memoria. `Credential::new` reúne un certificado y una llave ya abiertos. Ambos devuelven `CertificadoError::KeyMismatch` si la llave pertenece a otro certificado. Para comprobar la correspondencia por separado usa `certificado.belongs_to(&llave)`.

`PrivateKey::to_pem()` exporta PKCS#8 **sin cifrar**. `to_encrypted_pem(password)` exporta PKCS#8 protegido con una contraseña. El texto exportado se devuelve en `Zeroizing<String>`, que borra el búfer al liberarse. La representación `Debug` de `PrivateKey` omite los componentes secretos.

El módulo usa RustCrypto en Rust puro con `rsa` 0.10 y requiere Rust 1.87 o posterior. RustSec identifica la serie 0.10 como corregida para el aviso sobre canales laterales de tiempo. [RUSTSEC-2023-0071](https://rustsec.org/advisories/RUSTSEC-2023-0071.html)
