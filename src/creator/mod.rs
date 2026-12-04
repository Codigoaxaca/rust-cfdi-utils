//! Creación y sellado de comprobantes.
//!
//! - [`CfdiCreator40`]: CFDI 4.0 (ingreso, egreso, traslado, nómina, pagos...).
//! - [`RetencionesCreator20`]: CFDI de retenciones e información de pagos 2.0.
//!
//! El flujo es el mismo para ambos:
//!
//! 1. Crear el *creator* con los atributos del nodo raíz y el certificado.
//! 2. Agregar los nodos con los métodos de los [elementos](crate::elements).
//! 3. Calcular los totales (`add_sumas_conceptos` en CFDI 4.0).
//! 4. Mover las declaraciones de los complementos a la raíz.
//! 5. Sellar con la llave privada (`add_sello`).
//! 6. Obtener el XML (`as_xml`) o guardarlo (`save_xml`).
//!
//! La guía completa está en `docs/crear/crear-cfdi-40.md`.

mod cfdi40;
mod retenciones20;

use thiserror::Error;

use crate::certificado::Certificado;
use crate::utils::remove_regimen_capital;

pub use cfdi40::CfdiCreator40;
pub use retenciones20::RetencionesCreator20;

/// Error al crear o sellar un comprobante.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum CreatorError {
    /// La llave privada no corresponde al certificado del comprobante.
    #[error("la llave privada no corresponde al certificado {no_certificado}")]
    KeyMismatch {
        /// Número del certificado del comprobante.
        no_certificado: String,
    },
}

/// Nombre del emisor como lo requieren CFDI 4.0 y Retenciones 2.0: el nombre del
/// certificado, sin el régimen de capital si es persona moral (RFC de 12 caracteres).
fn nombre_emisor(certificado: &Certificado) -> String {
    let nombre = certificado.nombre().trim();
    if certificado.rfc().chars().count() == 12 {
        remove_regimen_capital(nombre).to_owned()
    } else {
        nombre.to_owned()
    }
}
