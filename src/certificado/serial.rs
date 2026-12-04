use super::{CertificadoError, Result};
use rsa::BoxedUint;

/// Número de serie X.509 con sus octetos en orden de mayor a menor peso.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SerialNumber(Vec<u8>);

impl SerialNumber {
    /// Conserva los octetos originales, incluidos los ceros iniciales.
    pub fn from_bytes(bytes: &[u8]) -> Self {
        Self(bytes.to_owned())
    }

    /// Lee un entero hexadecimal sin prefijo, en mayúsculas o minúsculas.
    pub fn from_hexadecimal(text: &str) -> Result<Self> {
        if text.is_empty() {
            return Err(CertificadoError::SerialNumber);
        }
        let padded;
        let text = if text.len() % 2 == 1 {
            padded = format!("0{text}");
            &padded
        } else {
            text
        };
        hex::decode(text)
            .map(Self)
            .map_err(|_| CertificadoError::SerialNumber)
    }

    /// Lee un entero decimal no negativo en el mínimo número de octetos.
    pub fn from_decimal(text: &str) -> Result<Self> {
        if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
            return Err(CertificadoError::SerialNumber);
        }
        let value = BoxedUint::from_str_radix_vartime(text, 10)
            .map_err(|_| CertificadoError::SerialNumber)?;
        let bytes = value.to_be_bytes_trimmed_vartime();
        Ok(Self(if bytes.is_empty() {
            vec![0]
        } else {
            bytes.into_vec()
        }))
    }

    /// Octetos originales del número.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// Interpreta los octetos como texto cuando todos son ASCII.
    pub fn as_ascii(&self) -> Option<&str> {
        std::str::from_utf8(&self.0).ok().filter(|s| s.is_ascii())
    }

    /// Dos dígitos hexadecimales en minúsculas por octeto.
    pub fn hexadecimal(&self) -> String {
        hex::encode(&self.0)
    }

    /// Representación numérica en base diez, incluso para series mayores que u128.
    pub fn decimal(&self) -> String {
        BoxedUint::from_be_slice_vartime(&self.0).to_string_radix_vartime(10)
    }
}

/// Identificador de veinte dígitos del repositorio de certificados del SAT.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SatCertificateNumber(String);

impl SatCertificateNumber {
    /// Valida el número completo y conserva los ceros iniciales.
    pub fn new(number: &str) -> Result<Self> {
        if Self::is_valid(number) {
            Ok(Self(number.to_owned()))
        } else {
            Err(CertificadoError::SatCertificateNumber)
        }
    }

    /// Indica si el texto consta exactamente de veinte dígitos ASCII.
    pub fn is_valid(number: &str) -> bool {
        number.len() == 20 && number.bytes().all(|b| b.is_ascii_digit())
    }

    /// Texto del atributo NoCertificado.
    pub fn number(&self) -> &str {
        &self.0
    }

    /// URL del .cer en el repositorio público del SAT.
    pub fn remote_url(&self) -> String {
        let n = self.number();
        format!(
            "https://rdc.sat.gob.mx/rccf/{}/{}/{}/{}/{}/{n}.cer",
            &n[..6],
            &n[6..12],
            &n[12..14],
            &n[14..16],
            &n[16..18]
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversiones_grandes_y_ceros() {
        assert_eq!(SerialNumber::from_bytes(&[]).decimal(), "0");
        let serial = SerialNumber::from_bytes(b"30001000000300023708");
        let decimal = "292233162870206001759766198425879490508935868472";
        assert_eq!(serial.decimal(), decimal);
        assert_eq!(SerialNumber::from_decimal(decimal).unwrap(), serial);
        assert_eq!(
            SerialNumber::from_hexadecimal("00ABC")
                .unwrap()
                .hexadecimal(),
            "000abc"
        );
        assert_eq!(SerialNumber::from_decimal("000").unwrap().as_bytes(), &[0]);
        assert_eq!(SerialNumber::from_bytes(&[0xff]).as_ascii(), None);
        assert!(SerialNumber::from_hexadecimal("3g").is_err());
        assert!(SerialNumber::from_decimal("-1").is_err());
    }
}
