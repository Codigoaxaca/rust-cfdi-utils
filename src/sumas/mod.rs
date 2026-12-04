//! Cálculo de sumas del comprobante a partir de sus conceptos.
//!
//! - [`SumasConceptos`]: subtotal, descuento, impuestos trasladados/retenidos agrupados,
//!   impuestos locales y total; también puede escribirlos en el comprobante.

mod conceptos;

pub use conceptos::{Exento, ImpuestoLocal, Retencion, SumasConceptos, Traslado};
