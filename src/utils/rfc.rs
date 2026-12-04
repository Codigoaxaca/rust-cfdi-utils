//! Validación de RFC (Registro Federal de Contribuyentes).

use std::fmt;

use thiserror::Error;

/// RFC genérico para operaciones con el público en general.
pub const RFC_GENERICO: &str = "XAXX010101000";

/// RFC genérico para operaciones con extranjeros.
pub const RFC_EXTRANJERO: &str = "XEXX010101000";

/// Error al interpretar un RFC.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum RfcError {
    /// El texto no tiene el formato de un RFC.
    #[error("el texto {0:?} no coincide con el formato de un RFC")]
    Formato(String),
    /// La fecha contenida en el RFC no es válida.
    #[error("la fecha contenida en el RFC {0:?} no es válida")]
    Fecha(String),
    /// No se permite el RFC genérico.
    #[error("no se permite el RFC genérico para público en general")]
    GenericoNoPermitido,
    /// No se permite el RFC de extranjeros.
    #[error("no se permite el RFC genérico para operaciones con extranjeros")]
    ExtranjeroNoPermitido,
}

/// Opciones de validación de un [`Rfc`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RfcOptions {
    /// Rechazar el RFC genérico `XAXX010101000`.
    pub disallow_generico: bool,
    /// Rechazar el RFC de extranjeros `XEXX010101000`.
    pub disallow_extranjero: bool,
}

/// Un RFC con formato válido.
///
/// Verifica el formato (3 letras para personas morales, 4 para físicas, fecha válida y
/// homoclave) y calcula el dígito verificador. El dígito verificador **no** se exige
/// porque el SAT ha emitido RFC válidos cuyo dígito no coincide; consúltalo con
/// [`Rfc::checksum_match`].
///
/// ```
/// use cfdiutils::utils::Rfc;
///
/// let rfc = Rfc::parse("EKU9003173C9").unwrap();
/// assert!(rfc.is_moral());
/// assert!(rfc.checksum_match());
/// assert!(Rfc::parse("COSC8001137NA").unwrap().is_fisica());
/// assert!(!Rfc::is_valid("ABC"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Rfc {
    rfc: String,
}

impl Rfc {
    /// Interpreta un RFC con las opciones por defecto.
    pub fn parse(value: &str) -> Result<Self, RfcError> {
        Self::parse_with(value, RfcOptions::default())
    }

    /// Interpreta un RFC con opciones.
    pub fn parse_with(value: &str, options: RfcOptions) -> Result<Self, RfcError> {
        if options.disallow_generico && value == RFC_GENERICO {
            return Err(RfcError::GenericoNoPermitido);
        }
        if options.disallow_extranjero && value == RFC_EXTRANJERO {
            return Err(RfcError::ExtranjeroNoPermitido);
        }
        let chars: Vec<char> = value.chars().collect();
        let name_len = match chars.len() {
            12 => 3,
            13 => 4,
            _ => return Err(RfcError::Formato(value.to_owned())),
        };
        let (name, rest) = chars.split_at(name_len);
        let (date, homoclave) = rest.split_at(6);
        let valid_format = name
            .iter()
            .all(|c| c.is_ascii_uppercase() || *c == 'Ñ' || *c == '&')
            && date.iter().all(char::is_ascii_digit)
            && homoclave[..2]
                .iter()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
            && (homoclave[2] == 'A' || homoclave[2].is_ascii_digit());
        if !valid_format {
            return Err(RfcError::Formato(value.to_owned()));
        }
        let date: String = date.iter().collect();
        if !is_valid_date(&date) {
            return Err(RfcError::Fecha(value.to_owned()));
        }
        Ok(Self {
            rfc: value.to_owned(),
        })
    }

    /// Indica si el texto es un RFC con formato válido.
    pub fn is_valid(value: &str) -> bool {
        Self::parse(value).is_ok()
    }

    /// El RFC como texto.
    pub fn as_str(&self) -> &str {
        &self.rfc
    }

    /// Persona física (13 caracteres).
    pub fn is_fisica(&self) -> bool {
        self.rfc.chars().count() == 13
    }

    /// Persona moral (12 caracteres).
    pub fn is_moral(&self) -> bool {
        self.rfc.chars().count() == 12
    }

    /// RFC genérico para público en general (`XAXX010101000`).
    pub fn is_generico(&self) -> bool {
        self.rfc == RFC_GENERICO
    }

    /// RFC genérico para extranjeros (`XEXX010101000`).
    pub fn is_extranjero(&self) -> bool {
        self.rfc == RFC_EXTRANJERO
    }

    /// Dígito verificador calculado.
    pub fn checksum(&self) -> char {
        obtain_checksum(&self.rfc)
    }

    /// Indica si el último carácter coincide con el dígito verificador calculado.
    pub fn checksum_match(&self) -> bool {
        self.rfc.ends_with(self.checksum())
    }
}

impl fmt::Display for Rfc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.rfc)
    }
}

impl std::str::FromStr for Rfc {
    type Err = RfcError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::parse(value)
    }
}

impl AsRef<str> for Rfc {
    fn as_ref(&self) -> &str {
        &self.rfc
    }
}

fn is_valid_date(yymmdd: &str) -> bool {
    let year: i32 = 2000 + yymmdd[0..2].parse::<i32>().unwrap_or(-1);
    let month: u32 = yymmdd[2..4].parse().unwrap_or(0);
    let day: u32 = yymmdd[4..6].parse().unwrap_or(0);
    chrono::NaiveDate::from_ymd_opt(year, month, day).is_some()
}

fn obtain_checksum(rfc: &str) -> char {
    const DICTIONARY: &str = "0123456789ABCDEFGHIJKLMN&OPQRSTUVWXYZ Ñ";
    let chars: Vec<char> = rfc.chars().collect();
    let body = &chars[..chars.len().saturating_sub(1)];
    let length = body.len();
    let mut sum: usize = if length == 11 { 481 } else { 0 };
    let weight_base = length + 1;
    for (index, ch) in body.iter().enumerate() {
        let value = DICTIONARY.chars().position(|d| d == *ch).unwrap_or(0);
        sum += value * (weight_base - index);
    }
    match 11 - sum % 11 {
        11 => '0',
        10 => 'A',
        digit => char::from_digit(digit as u32, 10).unwrap_or('0'),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_rfcs() {
        for value in [
            "COSC8001137NA",
            "EKU9003173C9",
            "XAXX010101000",
            "XEXX010101000",
            "AAA010101AAA",
            "ÑÑÑ010101AAA",
        ] {
            assert!(Rfc::is_valid(value), "{value}");
        }
        let rfc = Rfc::parse("COSC8001137NA").unwrap();
        assert_eq!(rfc.checksum(), 'A');
        assert!(rfc.checksum_match());
        let rfc = Rfc::parse("COSC8001137N9").unwrap();
        assert_eq!(rfc.checksum(), 'A');
        assert!(!rfc.checksum_match());
        assert!(Rfc::parse("DIM8701081LA").unwrap().checksum_match());
        assert!(Rfc::is_valid("AÑÑ801231JK0"));
        assert!(Rfc::is_valid("XXX000229XX6"));
        assert!(!Rfc::is_valid("XXX030229XX6"));
        assert!(!Rfc::is_valid("COSC8099137NA"));
    }

    #[test]
    fn invalid_rfcs() {
        assert!(matches!(
            Rfc::parse("AAA010230AAA"),
            Err(RfcError::Fecha(_))
        ));
        assert!(matches!(
            Rfc::parse("AAA01010AAA"),
            Err(RfcError::Formato(_))
        ));
        assert!(matches!(
            Rfc::parse("aaa010101AAA"),
            Err(RfcError::Formato(_))
        ));
        assert!(matches!(
            Rfc::parse("AAA010101AAB"),
            Err(RfcError::Formato(_))
        ));
        let options = RfcOptions {
            disallow_generico: true,
            disallow_extranjero: true,
        };
        assert_eq!(
            Rfc::parse_with(RFC_GENERICO, options),
            Err(RfcError::GenericoNoPermitido)
        );
        assert_eq!(
            Rfc::parse_with(RFC_EXTRANJERO, options),
            Err(RfcError::ExtranjeroNoPermitido)
        );
    }
}
