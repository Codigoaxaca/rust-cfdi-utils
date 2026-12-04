//! Atajos de CFDI 4.0.

use crate::elements::cfdi40::{
    Comprobante, Concepto, ConceptoRetencion, ConceptoTraslado, Retencion, Traslado,
};
use crate::nodes::IntoAttributes;

impl Comprobante {
    /// Agrega un concepto dentro de `cfdi:Conceptos` (creándolo si no existe) y lo devuelve.
    ///
    /// ```
    /// use cfdiutils::attrs;
    /// use cfdiutils::elements::cfdi40::Comprobante;
    ///
    /// let mut comprobante = Comprobante::default();
    /// comprobante
    ///     .add_concepto(attrs! {"ClaveProdServ" => "01010101", "Importe" => "100.00"})
    ///     .add_traslado(attrs! {"Impuesto" => "002", "TipoFactor" => "Tasa"});
    /// assert_eq!(comprobante.conceptos().unwrap().iter_concepto().count(), 1);
    /// ```
    pub fn add_concepto(&mut self, attributes: impl IntoAttributes) -> &mut Concepto {
        self.conceptos_mut().add_concepto(attributes)
    }

    /// Agrega varios conceptos dentro de `cfdi:Conceptos`, uno por cada conjunto de atributos.
    pub fn multi_concepto<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        self.conceptos_mut().multi_concepto(items);
        self
    }

    /// Agrega un traslado en `cfdi:Impuestos/cfdi:Traslados` del comprobante
    /// (creando los nodos intermedios) y lo devuelve.
    pub fn add_traslado(&mut self, attributes: impl IntoAttributes) -> &mut Traslado {
        self.impuestos_mut()
            .traslados_mut()
            .add_traslado(attributes)
    }

    /// Agrega varios traslados en `cfdi:Impuestos/cfdi:Traslados` del comprobante.
    pub fn multi_traslado<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        self.impuestos_mut().traslados_mut().multi_traslado(items);
        self
    }

    /// Agrega una retención en `cfdi:Impuestos/cfdi:Retenciones` del comprobante
    /// (creando los nodos intermedios) y la devuelve.
    pub fn add_retencion(&mut self, attributes: impl IntoAttributes) -> &mut Retencion {
        self.impuestos_mut()
            .retenciones_mut()
            .add_retencion(attributes)
    }

    /// Agrega varias retenciones en `cfdi:Impuestos/cfdi:Retenciones` del comprobante.
    pub fn multi_retencion<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        self.impuestos_mut()
            .retenciones_mut()
            .multi_retencion(items);
        self
    }
}

impl Concepto {
    /// Agrega un traslado en `cfdi:Impuestos/cfdi:Traslados` del concepto
    /// (creando los nodos intermedios) y lo devuelve.
    pub fn add_traslado(&mut self, attributes: impl IntoAttributes) -> &mut ConceptoTraslado {
        self.impuestos_mut()
            .traslados_mut()
            .add_traslado(attributes)
    }

    /// Agrega varios traslados en `cfdi:Impuestos/cfdi:Traslados` del concepto.
    pub fn multi_traslado<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        self.impuestos_mut().traslados_mut().multi_traslado(items);
        self
    }

    /// Agrega una retención en `cfdi:Impuestos/cfdi:Retenciones` del concepto
    /// (creando los nodos intermedios) y la devuelve.
    pub fn add_retencion(&mut self, attributes: impl IntoAttributes) -> &mut ConceptoRetencion {
        self.impuestos_mut()
            .retenciones_mut()
            .add_retencion(attributes)
    }

    /// Agrega varias retenciones en `cfdi:Impuestos/cfdi:Retenciones` del concepto.
    pub fn multi_retencion<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        self.impuestos_mut()
            .retenciones_mut()
            .multi_retencion(items);
        self
    }
}
