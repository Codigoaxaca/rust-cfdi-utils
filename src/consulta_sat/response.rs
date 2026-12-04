//! Respuesta del servicio de consulta y sus estados.
//!
//! El SAT devuelve textos libres. Los enumerados de este módulo los interpretan sin
//! distinguir mayúsculas, acentos ni espacios repetidos, y cualquier valor no
//! previsto se conserva en la variante `Desconocido`.
//!
//! Los enumerados son `#[non_exhaustive]`: si el SAT publica un estado nuevo se
//! podrá agregar su variante sin romper la compatibilidad, así que un `match`
//! sobre ellos necesita un brazo comodín (`_`).

use std::fmt;

/// Reduce un texto del SAT a una forma comparable: minúsculas, sin acentos,
/// sin espacios sobrantes y sin punto final.
fn normalizar(texto: &str) -> String {
    let sin_acentos: String = texto
        .to_lowercase()
        .chars()
        // Marcas diacríticas combinantes (texto en forma descompuesta).
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            otro => otro,
        })
        .collect();
    sin_acentos
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_end_matches('.')
        .to_owned()
}

macro_rules! display_como_str {
    ($tipo:ty) => {
        impl fmt::Display for $tipo {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

/// `CodigoEstatus`: resultado de la solicitud de información (no del CFDI).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CodigoEstatus {
    /// `S - Comprobante obtenido satisfactoriamente`.
    Satisfactorio,
    /// `N - 601: La expresión impresa proporcionada no es válida`.
    ExpresionNoValida,
    /// `N - 602: Comprobante no encontrado`.
    ComprobanteNoEncontrado,
    /// Cualquier otro valor.
    Desconocido(String),
}

impl CodigoEstatus {
    /// Indica si el SAT encontró el comprobante (el código inicia con `S`).
    pub fn is_satisfactorio(&self) -> bool {
        matches!(self, Self::Satisfactorio)
    }

    /// Texto con el que el SAT describe el estado.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Satisfactorio => "S - Comprobante obtenido satisfactoriamente",
            Self::ExpresionNoValida => "N - 601: La expresión impresa proporcionada no es válida",
            Self::ComprobanteNoEncontrado => "N - 602: Comprobante no encontrado",
            Self::Desconocido(valor) => valor,
        }
    }
}

impl From<&str> for CodigoEstatus {
    fn from(valor: &str) -> Self {
        let normal = normalizar(valor);
        let mut partes = normal
            .split(|c: char| !c.is_alphanumeric())
            .filter(|p| !p.is_empty());
        match (partes.next(), partes.next()) {
            (Some("s"), _) => Self::Satisfactorio,
            (Some("n"), Some("601")) => Self::ExpresionNoValida,
            (Some("n"), Some("602")) => Self::ComprobanteNoEncontrado,
            _ => Self::Desconocido(valor.to_owned()),
        }
    }
}

display_como_str!(CodigoEstatus);

/// `Estado`: estado del CFDI al momento de la consulta.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum EstadoCfdi {
    /// El comprobante está vigente.
    Vigente,
    /// El comprobante está cancelado.
    Cancelado,
    /// El comprobante no está en la base de datos del SAT.
    NoEncontrado,
    /// Cualquier otro valor.
    Desconocido(String),
}

impl EstadoCfdi {
    /// Indica si el CFDI está vigente.
    pub fn is_vigente(&self) -> bool {
        matches!(self, Self::Vigente)
    }

    /// Indica si el CFDI está cancelado.
    pub fn is_cancelado(&self) -> bool {
        matches!(self, Self::Cancelado)
    }

    /// Indica si el SAT no encontró el CFDI.
    pub fn is_no_encontrado(&self) -> bool {
        matches!(self, Self::NoEncontrado)
    }

    /// Texto con el que el SAT describe el estado.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Vigente => "Vigente",
            Self::Cancelado => "Cancelado",
            Self::NoEncontrado => "No Encontrado",
            Self::Desconocido(valor) => valor,
        }
    }
}

impl From<&str> for EstadoCfdi {
    fn from(valor: &str) -> Self {
        match normalizar(valor).as_str() {
            "vigente" => Self::Vigente,
            "cancelado" => Self::Cancelado,
            "no encontrado" => Self::NoEncontrado,
            _ => Self::Desconocido(valor.to_owned()),
        }
    }
}

display_como_str!(EstadoCfdi);

/// `EsCancelable`: si el CFDI se puede cancelar al momento de la consulta.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum EsCancelable {
    /// El SAT no entregó el dato (por ejemplo, si no encontró el CFDI).
    SinInformacion,
    /// No se puede cancelar, por ejemplo porque tiene documentos relacionados.
    NoCancelable,
    /// Se puede cancelar de inmediato.
    CancelableSinAceptacion,
    /// Se puede cancelar, pero el receptor tiene que aceptar.
    CancelableConAceptacion,
    /// Cualquier otro valor.
    Desconocido(String),
}

impl EsCancelable {
    /// Indica si el CFDI se puede cancelar, con o sin aceptación del receptor.
    pub fn is_cancelable(&self) -> bool {
        matches!(
            self,
            Self::CancelableSinAceptacion | Self::CancelableConAceptacion
        )
    }

    /// Indica si para cancelar se necesita la aceptación del receptor.
    pub fn requiere_aceptacion(&self) -> bool {
        matches!(self, Self::CancelableConAceptacion)
    }

    /// Texto con el que el SAT describe el estado.
    pub fn as_str(&self) -> &str {
        match self {
            Self::SinInformacion => "",
            Self::NoCancelable => "No cancelable",
            Self::CancelableSinAceptacion => "Cancelable sin aceptación",
            Self::CancelableConAceptacion => "Cancelable con aceptación",
            Self::Desconocido(valor) => valor,
        }
    }
}

impl From<&str> for EsCancelable {
    fn from(valor: &str) -> Self {
        match normalizar(valor).as_str() {
            "" => Self::SinInformacion,
            "no cancelable" => Self::NoCancelable,
            "cancelable sin aceptacion" => Self::CancelableSinAceptacion,
            "cancelable con aceptacion" => Self::CancelableConAceptacion,
            _ => Self::Desconocido(valor.to_owned()),
        }
    }
}

display_como_str!(EsCancelable);

/// `EstatusCancelacion`: estado de una solicitud de cancelación.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum EstatusCancelacion {
    /// Valor vacío: no se ha solicitado la cancelación.
    Ninguno,
    /// Se canceló sin que fuera necesaria la aceptación del receptor.
    CanceladoSinAceptacion,
    /// En espera de que el receptor la autorice.
    EnProceso,
    /// Cancelado porque venció el plazo en que el receptor podía rechazarla.
    PlazoVencido,
    /// Cancelado con el consentimiento del receptor.
    CanceladoConAceptacion,
    /// El receptor rechazó la solicitud; el CFDI no se canceló.
    SolicitudRechazada,
    /// Cualquier otro valor.
    Desconocido(String),
}

impl EstatusCancelacion {
    /// Indica si la solicitud de cancelación está en espera de respuesta.
    pub fn is_en_proceso(&self) -> bool {
        matches!(self, Self::EnProceso)
    }

    /// Indica si la solicitud de cancelación fue rechazada.
    pub fn is_rechazada(&self) -> bool {
        matches!(self, Self::SolicitudRechazada)
    }

    /// Indica si la cancelación se concretó (sin aceptación, con aceptación o
    /// por plazo vencido).
    pub fn is_cancelado(&self) -> bool {
        matches!(
            self,
            Self::CanceladoSinAceptacion | Self::CanceladoConAceptacion | Self::PlazoVencido
        )
    }

    /// Texto con el que el SAT describe el estado.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ninguno => "",
            Self::CanceladoSinAceptacion => "Cancelado sin aceptación",
            Self::EnProceso => "En proceso",
            Self::PlazoVencido => "Plazo vencido",
            Self::CanceladoConAceptacion => "Cancelado con aceptación",
            Self::SolicitudRechazada => "Solicitud rechazada",
            Self::Desconocido(valor) => valor,
        }
    }
}

impl From<&str> for EstatusCancelacion {
    fn from(valor: &str) -> Self {
        match normalizar(valor).as_str() {
            "" => Self::Ninguno,
            "cancelado sin aceptacion" => Self::CanceladoSinAceptacion,
            "en proceso" => Self::EnProceso,
            "plazo vencido" => Self::PlazoVencido,
            "cancelado con aceptacion" => Self::CanceladoConAceptacion,
            "solicitud rechazada" => Self::SolicitudRechazada,
            _ => Self::Desconocido(valor.to_owned()),
        }
    }
}

display_como_str!(EstatusCancelacion);

/// `ValidacionEFOS`: situación respecto al listado de EFOS (Empresas que Facturan
/// Operaciones Simuladas).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ValidacionEfos {
    /// El SAT no entregó el dato.
    SinInformacion,
    /// Código `100`: el emisor está en el listado de EFOS.
    Listado,
    /// Código `200` (emisor no listado) o `201` (ni el emisor ni el RFC a cuenta
    /// de terceros están listados).
    NoListado,
    /// Cualquier otro código.
    Desconocido(String),
}

impl ValidacionEfos {
    /// Indica si el SAT reporta al emisor en el listado de EFOS (código `100`).
    pub fn is_listado(&self) -> bool {
        matches!(self, Self::Listado)
    }

    /// Indica si el SAT confirma que no hay registro en el listado de EFOS.
    ///
    /// No es la negación de [`ValidacionEfos::is_listado`]: con un código
    /// desconocido o sin información ambos métodos devuelven `false`.
    pub fn is_no_listado(&self) -> bool {
        matches!(self, Self::NoListado)
    }

    /// Código representativo del estado.
    pub fn as_str(&self) -> &str {
        match self {
            Self::SinInformacion => "",
            Self::Listado => "100",
            Self::NoListado => "200",
            Self::Desconocido(valor) => valor,
        }
    }
}

impl From<&str> for ValidacionEfos {
    fn from(valor: &str) -> Self {
        match valor.trim() {
            "" => Self::SinInformacion,
            "100" => Self::Listado,
            "200" | "201" => Self::NoListado,
            _ => Self::Desconocido(valor.to_owned()),
        }
    }
}

display_como_str!(ValidacionEfos);

/// Respuesta del servicio de consulta de estado.
///
/// Conserva los textos originales (métodos `*_raw`) y los interpreta como
/// enumerados.
///
/// ```
/// use cfdiutils::consulta_sat::{EsCancelable, StatusResponse};
///
/// let respuesta = StatusResponse::new(
///     "S - Comprobante obtenido satisfactoriamente.",
///     "Vigente",
///     "Cancelable con aceptación",
///     "En proceso",
///     "200",
/// );
/// assert!(respuesta.is_vigente());
/// assert_eq!(respuesta.es_cancelable(), EsCancelable::CancelableConAceptacion);
/// assert!(respuesta.estatus_cancelacion().is_en_proceso());
/// assert!(!respuesta.is_efos_listado());
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct StatusResponse {
    codigo_estatus: String,
    estado: String,
    es_cancelable: String,
    estatus_cancelacion: String,
    validacion_efos: String,
}

impl StatusResponse {
    /// Crea la respuesta a partir de los textos que entrega el servicio.
    pub fn new(
        codigo_estatus: impl Into<String>,
        estado: impl Into<String>,
        es_cancelable: impl Into<String>,
        estatus_cancelacion: impl Into<String>,
        validacion_efos: impl Into<String>,
    ) -> Self {
        Self {
            codigo_estatus: codigo_estatus.into(),
            estado: estado.into(),
            es_cancelable: es_cancelable.into(),
            estatus_cancelacion: estatus_cancelacion.into(),
            validacion_efos: validacion_efos.into(),
        }
    }

    /// `CodigoEstatus` interpretado.
    pub fn codigo_estatus(&self) -> CodigoEstatus {
        CodigoEstatus::from(self.codigo_estatus.as_str())
    }

    /// Texto original de `CodigoEstatus`.
    pub fn codigo_estatus_raw(&self) -> &str {
        &self.codigo_estatus
    }

    /// `Estado` del CFDI interpretado.
    pub fn estado(&self) -> EstadoCfdi {
        EstadoCfdi::from(self.estado.as_str())
    }

    /// Texto original de `Estado`.
    pub fn estado_raw(&self) -> &str {
        &self.estado
    }

    /// `EsCancelable` interpretado.
    pub fn es_cancelable(&self) -> EsCancelable {
        EsCancelable::from(self.es_cancelable.as_str())
    }

    /// Texto original de `EsCancelable`.
    pub fn es_cancelable_raw(&self) -> &str {
        &self.es_cancelable
    }

    /// `EstatusCancelacion` interpretado.
    pub fn estatus_cancelacion(&self) -> EstatusCancelacion {
        EstatusCancelacion::from(self.estatus_cancelacion.as_str())
    }

    /// Texto original de `EstatusCancelacion`.
    pub fn estatus_cancelacion_raw(&self) -> &str {
        &self.estatus_cancelacion
    }

    /// `ValidacionEFOS` interpretado.
    pub fn validacion_efos(&self) -> ValidacionEfos {
        ValidacionEfos::from(self.validacion_efos.as_str())
    }

    /// Texto original de `ValidacionEFOS`.
    pub fn validacion_efos_raw(&self) -> &str {
        &self.validacion_efos
    }

    /// Indica si la consulta fue satisfactoria (el SAT conoce el comprobante).
    pub fn is_satisfactorio(&self) -> bool {
        self.codigo_estatus().is_satisfactorio()
    }

    /// Indica si el CFDI está vigente.
    pub fn is_vigente(&self) -> bool {
        self.estado().is_vigente()
    }

    /// Indica si el CFDI está cancelado.
    pub fn is_cancelado(&self) -> bool {
        self.estado().is_cancelado()
    }

    /// Indica si el SAT no encontró el CFDI.
    pub fn is_no_encontrado(&self) -> bool {
        self.estado().is_no_encontrado()
    }

    /// Indica si el SAT reporta al emisor en el listado de EFOS.
    pub fn is_efos_listado(&self) -> bool {
        self.validacion_efos().is_listado()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizar_tolera_variaciones() {
        assert_eq!(
            normalizar("  Cancelable   con ACEPTACIÓN. "),
            "cancelable con aceptacion"
        );
        // Acento en forma descompuesta (o + U+0301).
        assert_eq!(normalizar("Aceptacio\u{301}n"), "aceptacion");
    }
}
