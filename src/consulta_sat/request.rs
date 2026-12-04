//! Parámetros de consulta y expresión impresa (texto del código QR).

use std::fmt;
use std::str::FromStr;

use rust_decimal::{Decimal, RoundingStrategy};

use super::ConsultaSatError;

/// URL base de la expresión impresa de CFDI 3.3 y 4.0.
pub const URL_VERIFICACION_CFDI: &str =
    "https://verificacfdi.facturaelectronica.sat.gob.mx/default.aspx";

const NS_CFDI_3: &str = "http://www.sat.gob.mx/cfd/3";
const NS_CFDI_4: &str = "http://www.sat.gob.mx/cfd/4";
const NS_TFD: &str = "http://www.sat.gob.mx/TimbreFiscalDigital";

/// Máximo de dígitos enteros que admite el total según el Anexo 20.
const MAX_DIGITOS_ENTEROS: usize = 18;

/// Versión de un CFDI para efectos de la expresión impresa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VersionCfdi {
    /// CFDI 3.2.
    V32,
    /// CFDI 3.3.
    V33,
    /// CFDI 4.0.
    V40,
}

impl VersionCfdi {
    /// Texto de la versión, como aparece en el XML: `"3.2"`, `"3.3"` o `"4.0"`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V32 => "3.2",
            Self::V33 => "3.3",
            Self::V40 => "4.0",
        }
    }
}

impl fmt::Display for VersionCfdi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for VersionCfdi {
    type Err = ConsultaSatError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "3.2" => Ok(Self::V32),
            "3.3" => Ok(Self::V33),
            "4.0" => Ok(Self::V40),
            other => Err(ConsultaSatError::VersionNoSoportada(other.to_owned())),
        }
    }
}

/// Datos de un CFDI que se requieren para consultar su estado en el SAT.
///
/// Son los mismos datos que contiene el código QR de la representación impresa,
/// el cual se obtiene con [`RequestParameters::expression`].
///
/// ```
/// use cfdiutils::consulta_sat::{RequestParameters, VersionCfdi};
///
/// let parametros = RequestParameters::new(
///     VersionCfdi::V40,
///     "EKU9003173C9",
///     "COSC8001137NA",
///     "1,234.5678",
///     "CEE4BE01-ADFA-4DEB-8421-ADD60F0BEDAC",
///     "0123456789",
/// )?;
///
/// assert_eq!(
///     parametros.expression(),
///     "https://verificacfdi.facturaelectronica.sat.gob.mx/default.aspx\
///      ?id=CEE4BE01-ADFA-4DEB-8421-ADD60F0BEDAC\
///      &re=EKU9003173C9&rr=COSC8001137NA&tt=1234.5678&fe=23456789"
/// );
/// # Ok::<(), cfdiutils::consulta_sat::ConsultaSatError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RequestParameters {
    version: VersionCfdi,
    rfc_emisor: String,
    rfc_receptor: String,
    total: String,
    total_decimal: Decimal,
    uuid: String,
    sello: String,
}

impl RequestParameters {
    /// Crea los parámetros a partir de datos conocidos.
    ///
    /// - Los RFC se entregan sin escapar (`"A&B010101AAA"`, no `"A&amp;B010101AAA"`).
    /// - `total` puede contener comas como separador de millares.
    /// - `sello` es el sello completo del comprobante (o al menos sus últimos 8
    ///   caracteres). En CFDI 3.2 no se usa y puede ser una cadena vacía.
    ///
    /// # Errores
    ///
    /// [`ConsultaSatError::TotalInvalido`] si el total no es un número no negativo.
    pub fn new(
        version: VersionCfdi,
        rfc_emisor: impl Into<String>,
        rfc_receptor: impl Into<String>,
        total: impl Into<String>,
        uuid: impl Into<String>,
        sello: impl Into<String>,
    ) -> Result<Self, ConsultaSatError> {
        let total = total.into();
        let total_decimal = parse_total(&total)?;
        Ok(Self {
            version,
            rfc_emisor: rfc_emisor.into(),
            rfc_receptor: rfc_receptor.into(),
            total,
            total_decimal,
            uuid: uuid.into(),
            sello: sello.into(),
        })
    }

    /// Obtiene los parámetros a partir del XML de un CFDI timbrado (3.2, 3.3 o 4.0).
    ///
    /// # Errores
    ///
    /// Si el XML no es válido, no es un CFDI de una versión soportada o le falta
    /// alguno de los datos requeridos (por ejemplo, el timbre fiscal digital).
    pub fn from_xml(xml: &str) -> Result<Self, ConsultaSatError> {
        let xml = xml.strip_prefix('\u{feff}').unwrap_or(xml);
        let document = roxmltree::Document::parse(xml)?;
        let root = document.root_element();
        let namespace = root.tag_name().namespace().unwrap_or_default();

        let no_es_cfdi = || ConsultaSatError::NoEsCfdi {
            raiz: root.tag_name().name().to_owned(),
            espacio: namespace.to_owned(),
        };
        if root.tag_name().name() != "Comprobante" {
            return Err(no_es_cfdi());
        }

        let version = match namespace {
            NS_CFDI_4 => match root.attribute("Version") {
                Some("4.0") => VersionCfdi::V40,
                other => return Err(version_no_soportada(other)),
            },
            NS_CFDI_3 => match (root.attribute("Version"), root.attribute("version")) {
                (Some("3.3"), _) => VersionCfdi::V33,
                (None, Some("3.2")) => VersionCfdi::V32,
                (mayuscula, minuscula) => {
                    return Err(version_no_soportada(mayuscula.or(minuscula)));
                }
            },
            _ => return Err(no_es_cfdi()),
        };

        // En CFDI 3.2 los atributos inician con minúscula.
        let es_32 = version == VersionCfdi::V32;
        let (nombre_rfc, nombre_total, nombre_sello) = if es_32 {
            ("rfc", "total", "sello")
        } else {
            ("Rfc", "Total", "Sello")
        };

        let rfc_de = |elemento: &str| {
            root.children()
                .find(|n| n.has_tag_name((namespace, elemento)))
                .and_then(|n| n.attribute(nombre_rfc))
        };
        let rfc_emisor =
            rfc_de("Emisor").ok_or(ConsultaSatError::DatoFaltante("RFC del emisor"))?;
        let rfc_receptor =
            rfc_de("Receptor").ok_or(ConsultaSatError::DatoFaltante("RFC del receptor"))?;
        let total = root
            .attribute(nombre_total)
            .ok_or(ConsultaSatError::DatoFaltante("total del comprobante"))?;
        let uuid = root
            .children()
            .filter(|n| n.has_tag_name((namespace, "Complemento")))
            .flat_map(|n| n.children())
            .find(|n| n.has_tag_name((NS_TFD, "TimbreFiscalDigital")))
            .and_then(|n| n.attribute("UUID"))
            .ok_or(ConsultaSatError::DatoFaltante(
                "UUID del timbre fiscal digital",
            ))?;
        let sello = match root.attribute(nombre_sello) {
            Some(sello) => sello,
            None if es_32 => "",
            None => return Err(ConsultaSatError::DatoFaltante("sello del comprobante")),
        };

        Self::new(version, rfc_emisor, rfc_receptor, total, uuid, sello)
    }

    /// Interpreta una expresión impresa (el texto de un código QR de CFDI).
    ///
    /// Las expresiones de CFDI 3.3 y 4.0 son idénticas, por lo que en ese caso la
    /// versión asignada es [`VersionCfdi::V40`]. En esas versiones la expresión sólo
    /// contiene los últimos 8 caracteres del sello, que es lo que devuelve
    /// [`RequestParameters::sello`].
    ///
    /// # Errores
    ///
    /// Si el texto no tiene la forma de una expresión impresa de CFDI.
    pub fn from_expression(expression: &str) -> Result<Self, ConsultaSatError> {
        let expression = expression.trim();
        let invalida = |razon: &str| ConsultaSatError::ExpresionInvalida(razon.to_owned());

        let (version, query) = if let Some(resto) = expression.strip_prefix(URL_VERIFICACION_CFDI) {
            let query = resto
                .strip_prefix('?')
                .ok_or_else(|| invalida("falta el signo `?` después de la URL"))?;
            (VersionCfdi::V40, query)
        } else if let Some(query) = expression.strip_prefix('?') {
            (VersionCfdi::V32, query)
        } else {
            return Err(invalida("no inicia con la URL de verificación ni con `?`"));
        };

        let claves: &[&str] = match version {
            VersionCfdi::V32 => &["re", "rr", "tt", "id"],
            VersionCfdi::V33 | VersionCfdi::V40 => &["id", "re", "rr", "tt", "fe"],
        };
        let mut valores: Vec<Option<String>> = vec![None; claves.len()];
        for par in split_query(query, claves) {
            let (clave, valor) = par
                .split_once('=')
                .ok_or_else(|| invalida("hay un componente sin signo `=`"))?;
            let posicion = claves
                .iter()
                .position(|c| *c == clave)
                .ok_or_else(|| invalida(&format!("componente desconocido `{clave}`")))?;
            if valores[posicion].replace(unescape_xml(valor)).is_some() {
                return Err(invalida(&format!("componente repetido `{clave}`")));
            }
        }
        let mut valor = |clave: &str| {
            claves
                .iter()
                .position(|c| *c == clave)
                .and_then(|i| valores[i].take())
                .ok_or_else(|| invalida(&format!("falta el componente `{clave}`")))
        };

        let sello = match version {
            VersionCfdi::V32 => String::new(),
            VersionCfdi::V33 | VersionCfdi::V40 => valor("fe")?,
        };
        Self::new(
            version,
            valor("re")?,
            valor("rr")?,
            valor("tt")?,
            valor("id")?,
            sello,
        )
    }

    /// Devuelve una copia de los parámetros con otra versión de CFDI.
    #[must_use]
    pub fn with_version(mut self, version: VersionCfdi) -> Self {
        self.version = version;
        self
    }

    /// Versión del CFDI.
    pub fn version(&self) -> VersionCfdi {
        self.version
    }

    /// RFC del emisor.
    pub fn rfc_emisor(&self) -> &str {
        &self.rfc_emisor
    }

    /// RFC del receptor.
    pub fn rfc_receptor(&self) -> &str {
        &self.rfc_receptor
    }

    /// Total del comprobante, tal como se entregó.
    pub fn total(&self) -> &str {
        &self.total
    }

    /// Total del comprobante como número decimal.
    pub fn total_decimal(&self) -> Decimal {
        self.total_decimal
    }

    /// UUID (folio fiscal) del timbre fiscal digital.
    pub fn uuid(&self) -> &str {
        &self.uuid
    }

    /// Sello del comprobante (puede estar vacío en CFDI 3.2).
    pub fn sello(&self) -> &str {
        &self.sello
    }

    /// Expresión impresa del CFDI: el texto que va en el código QR de la
    /// representación impresa y que recibe el web service de consulta.
    ///
    /// El formato depende de la versión:
    ///
    /// - **3.2**: `?re=…&rr=…&tt=…&id=…`, con el total a 17 posiciones
    ///   (10 enteros, punto y 6 decimales, rellenado con ceros).
    /// - **3.3 y 4.0**: URL de verificación con `id`, `re`, `rr`, `tt` (sin ceros
    ///   no significativos, conservando al menos un entero y un decimal) y `fe`
    ///   (últimos 8 caracteres del sello).
    ///
    /// En los RFC se usan escapes de XML (`&` se escribe `&amp;`), no de URL:
    /// así lo requiere el SAT.
    pub fn expression(&self) -> String {
        let re = escape_xml(&self.rfc_emisor);
        let rr = escape_xml(&self.rfc_receptor);
        let uuid = &self.uuid;
        match self.version {
            VersionCfdi::V32 => {
                let total = format!("{:0>17}", six_decimals(self.total_decimal));
                format!("?re={re}&rr={rr}&tt={total}&id={uuid}")
            }
            VersionCfdi::V33 | VersionCfdi::V40 => {
                let total = significant_total(self.total_decimal);
                let fe = last_chars(&self.sello, 8);
                format!("{URL_VERIFICACION_CFDI}?id={uuid}&re={re}&rr={rr}&tt={total}&fe={fe}")
            }
        }
    }
}

fn version_no_soportada(version: Option<&str>) -> ConsultaSatError {
    ConsultaSatError::VersionNoSoportada(version.unwrap_or_default().to_owned())
}

fn parse_total(total: &str) -> Result<Decimal, ConsultaSatError> {
    let invalido = || ConsultaSatError::TotalInvalido(total.to_owned());
    let limpio = total.replace(',', "");
    let limpio = limpio.trim();
    // `Decimal` admite signos y guiones bajos, que aquí no son válidos.
    if !limpio.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return Err(invalido());
    }
    let valor = Decimal::from_str(limpio).map_err(|_| invalido())?;
    if valor.trunc().to_string().len() > MAX_DIGITOS_ENTEROS {
        return Err(invalido());
    }
    Ok(valor)
}

/// Total redondeado y escrito siempre con 6 decimales.
fn six_decimals(total: Decimal) -> String {
    let redondeado = total.round_dp_with_strategy(6, RoundingStrategy::MidpointAwayFromZero);
    format!("{redondeado:.6}")
}

/// Total sin ceros no significativos, con al menos un decimal.
fn significant_total(total: Decimal) -> String {
    let mut texto = six_decimals(total);
    texto.truncate(texto.trim_end_matches('0').len());
    if texto.ends_with('.') {
        texto.push('0');
    }
    texto
}

fn last_chars(text: &str, count: usize) -> &str {
    match text.char_indices().rev().nth(count - 1) {
        Some((start, _)) => &text[start..],
        None => text,
    }
}

pub(super) fn escape_xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn unescape_xml(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

/// Separa la consulta sólo en los `&` que van seguidos de una clave conocida,
/// porque los RFC pueden contener `&` (normalmente escrito como `&amp;`).
fn split_query<'a>(query: &'a str, claves: &[&str]) -> Vec<&'a str> {
    let mut partes = Vec::new();
    let mut inicio = 0;
    for (posicion, _) in query.match_indices('&') {
        let resto = &query[posicion + 1..];
        let es_separador = claves.iter().any(|clave| {
            resto
                .strip_prefix(clave)
                .is_some_and(|r| r.starts_with('='))
        });
        if es_separador {
            partes.push(&query[inicio..posicion]);
            inicio = posicion + 1;
        }
    }
    partes.push(&query[inicio..]);
    partes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_chars_toma_el_final() {
        assert_eq!(last_chars("0123456789", 8), "23456789");
        assert_eq!(last_chars("abc", 8), "abc");
        assert_eq!(last_chars("", 8), "");
        assert_eq!(last_chars("ñÑ0123456", 8), "Ñ0123456");
    }

    #[test]
    fn total_rechaza_valores_no_numericos() {
        for total in [
            "",
            " ",
            ".",
            "abc",
            "-1",
            "+1",
            "1_000",
            "1e3",
            "1.2.3",
            "1234567890123456789",
        ] {
            assert!(parse_total(total).is_err(), "debió rechazar {total:?}");
        }
    }

    #[test]
    fn total_admite_comas_y_espacios() {
        assert_eq!(
            parse_total(" 1,234,567.5 ").unwrap().to_string(),
            "1234567.5"
        );
        assert!(parse_total("123456789012345678.123456").is_ok());
    }
}
