//! Atajos del complemento de recepción de pagos 2.0.

use crate::elements::pagos20::{
    DoctoRelacionado, Pago, RetencionDR, RetencionP, TrasladoDR, TrasladoP,
};
use crate::nodes::IntoAttributes;

impl Pago {
    /// Agrega un traslado en `pago20:ImpuestosP/pago20:TrasladosP` (creando los nodos
    /// intermedios) y lo devuelve.
    pub fn add_traslado_p(&mut self, attributes: impl IntoAttributes) -> &mut TrasladoP {
        self.impuestos_p_mut()
            .traslados_p_mut()
            .add_traslado_p(attributes)
    }

    /// Agrega una retención en `pago20:ImpuestosP/pago20:RetencionesP` (creando los nodos
    /// intermedios) y la devuelve.
    pub fn add_retencion_p(&mut self, attributes: impl IntoAttributes) -> &mut RetencionP {
        self.impuestos_p_mut()
            .retenciones_p_mut()
            .add_retencion_p(attributes)
    }
}

impl DoctoRelacionado {
    /// Agrega un traslado en `pago20:ImpuestosDR/pago20:TrasladosDR` (creando los nodos
    /// intermedios) y lo devuelve.
    pub fn add_traslado_dr(&mut self, attributes: impl IntoAttributes) -> &mut TrasladoDR {
        self.impuestos_dr_mut()
            .traslados_dr_mut()
            .add_traslado_dr(attributes)
    }

    /// Agrega una retención en `pago20:ImpuestosDR/pago20:RetencionesDR` (creando los nodos
    /// intermedios) y la devuelve.
    pub fn add_retencion_dr(&mut self, attributes: impl IntoAttributes) -> &mut RetencionDR {
        self.impuestos_dr_mut()
            .retenciones_dr_mut()
            .add_retencion_dr(attributes)
    }
}
