//! Atajos del CFDI de retenciones e información de pagos 2.0.

use crate::elements::retenciones20::{ImpRetenidos, Retenciones};
use crate::nodes::IntoAttributes;

impl Retenciones {
    /// Agrega un impuesto retenido dentro de `retenciones:Totales` (creándolo si no existe)
    /// y lo devuelve.
    pub fn add_imp_retenidos(&mut self, attributes: impl IntoAttributes) -> &mut ImpRetenidos {
        self.totales_mut().add_imp_retenidos(attributes)
    }

    /// Agrega varios impuestos retenidos dentro de `retenciones:Totales`.
    pub fn multi_imp_retenidos<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        self.totales_mut().multi_imp_retenidos(items);
        self
    }
}
