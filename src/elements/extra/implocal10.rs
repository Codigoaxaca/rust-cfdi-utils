//! Atajos del complemento de impuestos locales 1.0.

use crate::elements::implocal10::{ImpuestosLocales, RetencionesLocales, TrasladosLocales};
use crate::nodes::IntoAttributes;

impl ImpuestosLocales {
    /// Agrega una retención local (`implocal:RetencionesLocales`); igual que
    /// [`ImpuestosLocales::add_retenciones_locales`].
    pub fn add_retencion_local(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut RetencionesLocales {
        self.add_retenciones_locales(attributes)
    }

    /// Agrega un traslado local (`implocal:TrasladosLocales`); igual que
    /// [`ImpuestosLocales::add_traslados_locales`].
    pub fn add_traslado_local(&mut self, attributes: impl IntoAttributes) -> &mut TrasladosLocales {
        self.add_traslados_locales(attributes)
    }
}
