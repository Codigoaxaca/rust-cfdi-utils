//! Pruebas de SumasConceptos.

use cfdiutils::nodes::Node;
use cfdiutils::sumas::SumasConceptos;
use pretty_assertions::assert_eq;
use rust_decimal_macros::dec;

fn comprobante_40() -> Node {
    Node::from_xml(
        r#"<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4" Version="4.0">
  <cfdi:Conceptos>
    <cfdi:Concepto Importe="1000.00" Descuento="100.00">
      <cfdi:Impuestos>
        <cfdi:Traslados>
          <cfdi:Traslado Base="900.00" Impuesto="002" TipoFactor="Tasa" TasaOCuota="0.160000" Importe="144.00"/>
        </cfdi:Traslados>
        <cfdi:Retenciones>
          <cfdi:Retencion Base="900.00" Impuesto="001" TipoFactor="Tasa" TasaOCuota="0.100000" Importe="90.00"/>
          <cfdi:Retencion Base="900.00" Impuesto="002" TipoFactor="Tasa" TasaOCuota="0.106667" Importe="96.00"/>
        </cfdi:Retenciones>
      </cfdi:Impuestos>
    </cfdi:Concepto>
    <cfdi:Concepto Importe="500.555">
      <cfdi:Impuestos>
        <cfdi:Traslados>
          <cfdi:Traslado Base="500.555" Impuesto="002" TipoFactor="Tasa" TasaOCuota="0.160000" Importe="80.0888"/>
          <cfdi:Traslado Base="10" Impuesto="002" TipoFactor="Exento"/>
        </cfdi:Traslados>
      </cfdi:Impuestos>
    </cfdi:Concepto>
  </cfdi:Conceptos>
  <cfdi:Complemento>
    <implocal:ImpuestosLocales xmlns:implocal="http://www.sat.gob.mx/implocal" version="1.0" TotaldeRetenciones="0" TotaldeTraslados="0">
      <implocal:TrasladosLocales ImpLocTrasladado="ISH" TasadeTraslado="3.00" Importe="30.00"/>
    </implocal:ImpuestosLocales>
  </cfdi:Complemento>
</cfdi:Comprobante>"#,
    )
    .unwrap()
}

#[test]
fn calcula_sumas() {
    let sumas = SumasConceptos::new(&comprobante_40(), 2);
    assert_eq!(sumas.subtotal(), dec!(1500.56));
    assert_eq!(sumas.descuento(), dec!(100.00));
    assert_eq!(sumas.impuestos_trasladados(), dec!(224.09));
    assert_eq!(sumas.impuestos_retenidos(), dec!(186.00));
    assert_eq!(sumas.locales_impuestos_trasladados(), dec!(30.00));
    // 1500.56 - 100 + 224.09 - 186 + 30
    assert_eq!(sumas.total(), dec!(1468.65));
    assert_eq!(sumas.traslados().len(), 1);
    assert_eq!(sumas.traslados()[0].base, dec!(1400.56));
    assert_eq!(sumas.exentos().len(), 1);
    assert_eq!(sumas.retenciones().len(), 2);
    assert!(sumas.found_any_concept_with_discount());
}

#[test]
fn escribe_sumas_en_comprobante() {
    let mut comprobante = comprobante_40();
    SumasConceptos::new(&comprobante, 2).write_to(&mut comprobante);
    assert_eq!(comprobante.attr("SubTotal"), "1500.56");
    assert_eq!(comprobante.attr("Descuento"), "100.00");
    assert_eq!(comprobante.attr("Total"), "1468.65");
    let impuestos = comprobante.search_node(&["cfdi:Impuestos"]).unwrap();
    assert_eq!(impuestos.attr("TotalImpuestosTrasladados"), "224.09");
    assert_eq!(impuestos.attr("TotalImpuestosRetenidos"), "186.00");
    let names: Vec<&str> = impuestos.children().iter().map(Node::name).collect();
    assert_eq!(names, ["cfdi:Retenciones", "cfdi:Traslados"]);
    let traslados =
        comprobante.search_nodes(&["cfdi:Impuestos", "cfdi:Traslados", "cfdi:Traslado"]);
    assert_eq!(traslados.len(), 2);
    assert_eq!(traslados[0].attr("Base"), "1400.56");
    assert_eq!(traslados[0].attr("Importe"), "224.09");
    assert_eq!(traslados[1].attr("TipoFactor"), "Exento");
    assert!(!traslados[1].has_attribute("Importe"));
    let implocal = comprobante
        .search_node(&["cfdi:Complemento", "implocal:ImpuestosLocales"])
        .unwrap();
    assert_eq!(implocal.attr("TotaldeTraslados"), "30.00");
    assert_eq!(implocal.attr("TotaldeRetenciones"), "0.00");
}

#[test]
fn sin_impuestos_ni_descuentos() {
    let mut comprobante = Node::from_xml(
        r#"<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4" Version="4.0" Descuento="5">
  <cfdi:Conceptos><cfdi:Concepto Importe="10"/></cfdi:Conceptos>
  <cfdi:Impuestos TotalImpuestosTrasladados="1"/>
</cfdi:Comprobante>"#,
    )
    .unwrap();
    SumasConceptos::new(&comprobante, 2).write_to(&mut comprobante);
    assert!(!comprobante.has_attribute("Descuento"));
    assert_eq!(comprobante.attr("Total"), "10.00");
    assert!(comprobante.search_node(&["cfdi:Impuestos"]).is_none());
}
