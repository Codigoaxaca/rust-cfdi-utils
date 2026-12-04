//! Atajos del complemento de nómina 1.2.

use crate::elements::nomina12::{Deduccion, Incapacidad, Nomina, OtroPago, Percepcion};
use crate::nodes::IntoAttributes;

impl Nomina {
    /// Agrega una percepción dentro de `nomina12:Percepciones` (creándolo si no existe).
    pub fn add_percepcion(&mut self, attributes: impl IntoAttributes) -> &mut Percepcion {
        self.percepciones_mut().add_percepcion(attributes)
    }

    /// Agrega una deducción dentro de `nomina12:Deducciones` (creándolo si no existe).
    pub fn add_deduccion(&mut self, attributes: impl IntoAttributes) -> &mut Deduccion {
        self.deducciones_mut().add_deduccion(attributes)
    }

    /// Agrega un otro pago dentro de `nomina12:OtrosPagos` (creándolo si no existe).
    pub fn add_otro_pago(&mut self, attributes: impl IntoAttributes) -> &mut OtroPago {
        self.otros_pagos_mut().add_otro_pago(attributes)
    }

    /// Agrega una incapacidad dentro de `nomina12:Incapacidades` (creándolo si no existe).
    pub fn add_incapacidad(&mut self, attributes: impl IntoAttributes) -> &mut Incapacidad {
        self.incapacidades_mut().add_incapacidad(attributes)
    }
}
