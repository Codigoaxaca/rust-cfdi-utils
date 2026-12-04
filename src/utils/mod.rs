//! Utilerías: RFC, régimen de capital, importes y monedas.

mod decimals;
mod regimen_capital;
mod rfc;

pub use decimals::{CurrencyDecimals, decimals_count, format_decimal, parse_decimal, round};
pub use regimen_capital::{REGIMEN_CAPITAL_SUFFIXES, remove_regimen_capital};
pub use rfc::{RFC_EXTRANJERO, RFC_GENERICO, Rfc, RfcError, RfcOptions};
