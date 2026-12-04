# Utilerías

El módulo `cfdiutils::utils` contiene funciones pequeñas que se usan en toda la librería y que
también te pueden servir en tu aplicación.

## RFC

`Rfc` verifica el formato de un RFC: 3 letras (persona moral) o 4 (persona física), una fecha
válida y la homoclave. También calcula el dígito verificador, pero **no lo exige**, porque el
SAT ha emitido RFC válidos cuyo dígito no coincide.

```rust
use cfdiutils::utils::{Rfc, RfcOptions, RFC_GENERICO};

let rfc = Rfc::parse("EKU9003173C9")?;
assert!(rfc.is_moral());
assert!(rfc.checksum_match());

let rfc = Rfc::parse("COSC8001137NA")?;
assert!(rfc.is_fisica());
assert_eq!(rfc.checksum(), 'A');

assert!(Rfc::parse(RFC_GENERICO)?.is_generico());
assert!(!Rfc::is_valid("ABC"));

// rechazar los RFC genéricos
let opciones = RfcOptions { disallow_generico: true, disallow_extranjero: true };
assert!(Rfc::parse_with(RFC_GENERICO, opciones).is_err());
# Ok::<(), cfdiutils::utils::RfcError>(())
```

## Régimen de capital

En CFDI 4.0 el nombre del emisor y del receptor debe escribirse **sin** el régimen de capital
(`SA DE CV`, `S DE RL`...). `remove_regimen_capital` lo quita usando la lista de sufijos
(`REGIMEN_CAPITAL_SUFFIXES`):

```rust
use cfdiutils::utils::remove_regimen_capital;

assert_eq!(remove_regimen_capital("ESCUELA KEMPER URGATE SA DE CV"), "ESCUELA KEMPER URGATE");
assert_eq!(remove_regimen_capital("ACME SAPI de CV"), "ACME");
assert_eq!(remove_regimen_capital("JUAN PEREZ"), "JUAN PEREZ");
```

## Importes

Los importes se manejan con `rust_decimal::Decimal` para evitar errores de punto flotante.

```rust
use cfdiutils::utils::{decimals_count, format_decimal, parse_decimal, round};
use rust_decimal_macros::dec;

assert_eq!(round(dec!(2.675), 2), dec!(2.68));          // mitad alejándose de cero
assert_eq!(format_decimal(dec!(1.5), 2), "1.50");
assert_eq!(format_decimal(dec!(0.16), 6), "0.160000");
assert_eq!(parse_decimal("123.45"), dec!(123.45));
assert_eq!(parse_decimal("no es número"), dec!(0));
assert_eq!(decimals_count("1.500"), 3);
```

## Decimales por moneda

`CurrencyDecimals` conoce los decimales de MXN, USD, EUR y XXX; para otras monedas indica los
decimales con `CurrencyDecimals::new` o `for_currency_or`:

```rust
use cfdiutils::utils::CurrencyDecimals;
use rust_decimal_macros::dec;

let mxn = CurrencyDecimals::for_currency("MXN").unwrap();
assert_eq!(mxn.decimals(), 2);
assert_eq!(mxn.round(dec!(10.555)), dec!(10.56));
assert!(mxn.does_not_exceed_decimals("10.55"));
assert!(!mxn.does_not_exceed_decimals("10.555"));

// moneda desconocida con un valor predeterminado
let otra = CurrencyDecimals::for_currency_or("XYZ", 2).unwrap();
assert_eq!(otra.decimals(), 2);
```
