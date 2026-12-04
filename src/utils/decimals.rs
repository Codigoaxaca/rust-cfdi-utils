//! Formato y redondeo de importes.

use rust_decimal::{Decimal, RoundingStrategy};

/// Redondea un importe a `decimals` decimales (mitad lejos de cero, como `round()` de PHP).
pub fn round(value: Decimal, decimals: u32) -> Decimal {
    value.round_dp_with_strategy(decimals, RoundingStrategy::MidpointAwayFromZero)
}

/// Redondea y formatea un importe con exactamente `decimals` decimales.
///
/// ```
/// use cfdiutils::utils::format_decimal;
/// use rust_decimal::Decimal;
///
/// assert_eq!(format_decimal(Decimal::new(1005, 3), 2), "1.01");
/// assert_eq!(format_decimal(Decimal::new(16, 0), 2), "16.00");
/// assert_eq!(format_decimal(Decimal::new(-25, 1), 0), "-3");
/// ```
pub fn format_decimal(value: Decimal, decimals: u32) -> String {
    let mut rounded = round(value, decimals);
    rounded.rescale(decimals);
    if rounded.is_zero() {
        rounded.set_sign_positive(true);
    }
    rounded.to_string()
}

/// Interpreta un importe de un atributo del CFDI; los valores vacíos o inválidos son cero.
///
/// ```
/// use cfdiutils::utils::parse_decimal;
/// use rust_decimal::Decimal;
///
/// assert_eq!(parse_decimal("116.00"), Decimal::new(11600, 2));
/// assert_eq!(parse_decimal(""), Decimal::ZERO);
/// ```
pub fn parse_decimal(value: &str) -> Decimal {
    let value = value.trim();
    value
        .parse::<Decimal>()
        .or_else(|_| Decimal::from_scientific(value))
        .unwrap_or(Decimal::ZERO)
}

/// Cantidad de decimales escritos en un texto numérico (`"1.230"` → 3).
pub fn decimals_count(value: &str) -> usize {
    value
        .split_once('.')
        .map_or(0, |(_, decimals)| decimals.len())
}

/// Decimales que permite una moneda del catálogo `c_Moneda`.
///
/// ```
/// use cfdiutils::utils::CurrencyDecimals;
///
/// let mxn = CurrencyDecimals::for_currency("MXN").unwrap();
/// assert_eq!(mxn.decimals(), 2);
/// assert!(mxn.does_not_exceed_decimals("10.50"));
/// assert!(!mxn.does_not_exceed_decimals("10.505"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurrencyDecimals {
    currency: String,
    decimals: u32,
}

impl CurrencyDecimals {
    /// Crea la definición para una moneda (código ISO 4217 de 3 letras mayúsculas).
    pub fn new(currency: &str, decimals: u32) -> Option<Self> {
        let valid = currency.len() == 3 && currency.chars().all(|c| c.is_ascii_uppercase());
        valid.then(|| Self {
            currency: currency.to_owned(),
            decimals,
        })
    }

    /// Definición para una moneda conocida (MXN, USD, EUR, XXX).
    pub fn for_currency(currency: &str) -> Option<Self> {
        Self::known_decimals(currency).and_then(|decimals| Self::new(currency, decimals))
    }

    /// Definición para una moneda conocida o con los decimales por defecto indicados.
    pub fn for_currency_or(currency: &str, default: u32) -> Option<Self> {
        Self::new(currency, Self::known_decimals(currency).unwrap_or(default))
    }

    /// Decimales de las monedas conocidas.
    pub fn known_decimals(currency: &str) -> Option<u32> {
        match currency {
            "MXN" | "USD" | "EUR" => Some(2),
            "XXX" => Some(0),
            _ => None,
        }
    }

    /// Código de la moneda.
    pub fn currency(&self) -> &str {
        &self.currency
    }

    /// Decimales de la moneda.
    pub fn decimals(&self) -> u32 {
        self.decimals
    }

    /// Redondea a los decimales de la moneda.
    pub fn round(&self, value: Decimal) -> Decimal {
        round(value, self.decimals)
    }

    /// Indica si el texto no excede los decimales de la moneda.
    pub fn does_not_exceed_decimals(&self, value: &str) -> bool {
        decimals_count(value) <= self.decimals as usize
    }
}
