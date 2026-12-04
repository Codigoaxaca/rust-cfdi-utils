//! Pruebas de los elementos tipados (portadas en parte de `tests/CfdiUtilsTests/Elements` de PHP).

use cfdiutils::attrs;
use cfdiutils::elements::{
    Element, ElementSpec, NodeWrapper, SCHEMAS, SchemaKind, cartaporte31, cce20, cfdi40,
    find_schema, implocal10, leyendasfisc10, nomina12, pagos20, retenciones20, tfd11,
};
use cfdiutils::nodes::{Node, XmlWriterOptions};
use pretty_assertions::assert_eq;

fn compact(node: &Node) -> String {
    node.to_xml_with(&XmlWriterOptions::default())
}

fn names(node: &Node) -> Vec<&str> {
    node.children().iter().map(Node::name).collect()
}

fn assert_element<E: Element>(name: &str, order: &[&str]) {
    assert_eq!(E::NAME, name);
    assert_eq!(E::CHILDREN_ORDER, order, "orden de hijos de {name}");
    let element = E::default();
    assert_eq!(element.node().name(), name);
    let spec = E::SPEC.expect("los elementos generados tienen especificación");
    assert_eq!(spec.name, name);
    assert_eq!(E::ATTRIBUTES.len(), spec.attributes.len());
    assert_eq!(
        E::CHILDREN.iter().map(|c| c.name).collect::<Vec<_>>(),
        order,
        "especificación de hijos de {name}"
    );
}

fn assert_fixed<E: Element>(fixed: &[(&str, &str)]) {
    assert_eq!(E::FIXED_ATTRIBUTES, fixed);
    let element = E::default();
    let attributes: Vec<(&str, &str)> = element.node().attributes().iter().collect();
    assert_eq!(attributes, fixed);
}

/// Hijo único: `x()`, `x_mut()` y `add_x()` trabajan sobre el mismo nodo.
macro_rules! assert_single {
    ($parent:ty, $child:ty, $get:ident, $get_mut:ident, $add:ident) => {{
        let mut parent = <$parent>::default();
        assert!(parent.$get().is_none());
        parent.$add(attrs! {"a" => "1"});
        parent.$add(attrs! {"b" => "2"});
        parent.$get_mut().set_attribute("c", "3");
        assert_eq!(parent.children_count(), 1);
        let child: &$child = parent.$get().unwrap();
        assert_eq!(child.name(), <$child as Element>::NAME);
        assert_eq!(child.attr("a"), "1");
        assert_eq!(child.attr("b"), "2");
        assert_eq!(child.attr("c"), "3");
    }};
}

/// Hijo múltiple: `add_x()` agrega siempre uno nuevo, `multi_x()` varios e `iter_x()` itera.
macro_rules! assert_multiple {
    ($parent:ty, $child:ty, $add:ident, $multi:ident, $iter:ident) => {{
        let mut parent = <$parent>::default();
        assert_eq!(parent.$iter().count(), 0);
        let first: &mut $child = parent.$add(attrs! {"id" => "1"});
        assert_eq!(first.attr("id"), "1");
        parent.$add(attrs! {"id" => "2"});
        parent.$multi([attrs! {"id" => "3"}, attrs! {"id" => "4"}]);
        let ids: Vec<&str> = parent.$iter().map(|child| child.attr("id")).collect();
        assert_eq!(ids, ["1", "2", "3", "4"]);
        assert_eq!(parent.children_count(), 4);
    }};
}

/// Contenedor `xs:any`: `add_x(elemento)` crea el contenedor una sola vez.
macro_rules! assert_container {
    ($parent:ty, $container:ty, $get:ident, $add:ident) => {{
        let mut parent = <$parent>::default();
        assert!(parent.$get().is_none());
        let added: &mut Node = parent.$add(Node::new("x:Uno"));
        added.set_attribute("id", "1");
        parent.$add(Node::new("x:Dos"));
        assert_eq!(parent.children_count(), 1);
        let container: &$container = parent.$get().unwrap();
        assert_eq!(names(container), ["x:Uno", "x:Dos"]);
        assert_eq!(container.children()[0].attr("id"), "1");
    }};
}

// ---------------------------------------------------------------------------------------
// CFDI 4.0

#[test]
fn cfdi40_comprobante() {
    use cfdi40::*;
    assert_element::<Comprobante>(
        "cfdi:Comprobante",
        &[
            "cfdi:InformacionGlobal",
            "cfdi:CfdiRelacionados",
            "cfdi:Emisor",
            "cfdi:Receptor",
            "cfdi:Conceptos",
            "cfdi:Impuestos",
            "cfdi:Complemento",
            "cfdi:Addenda",
        ],
    );
    assert_fixed::<Comprobante>(&[
        ("xmlns:cfdi", "http://www.sat.gob.mx/cfd/4"),
        ("xmlns:xsi", "http://www.w3.org/2001/XMLSchema-instance"),
        (
            "xsi:schemaLocation",
            "http://www.sat.gob.mx/cfd/4 http://www.sat.gob.mx/sitio_internet/cfd/4/cfdv40.xsd",
        ),
        ("Version", "4.0"),
    ]);
    assert_single!(
        Comprobante,
        InformacionGlobal,
        informacion_global,
        informacion_global_mut,
        add_informacion_global
    );
    assert_multiple!(
        Comprobante,
        CfdiRelacionados,
        add_cfdi_relacionados,
        multi_cfdi_relacionados,
        iter_cfdi_relacionados
    );
    assert_single!(Comprobante, Emisor, emisor, emisor_mut, add_emisor);
    assert_single!(Comprobante, Receptor, receptor, receptor_mut, add_receptor);
    assert_single!(
        Comprobante,
        Conceptos,
        conceptos,
        conceptos_mut,
        add_conceptos
    );
    assert_single!(
        Comprobante,
        Impuestos,
        impuestos,
        impuestos_mut,
        add_impuestos
    );
    assert_container!(Comprobante, Complemento, complemento, add_complemento);
    assert_container!(Comprobante, Addenda, addenda, add_addenda);
}

#[test]
fn cfdi40_children() {
    use cfdi40::*;
    assert_element::<InformacionGlobal>("cfdi:InformacionGlobal", &[]);
    assert_element::<CfdiRelacionados>("cfdi:CfdiRelacionados", &["cfdi:CfdiRelacionado"]);
    assert_multiple!(
        CfdiRelacionados,
        CfdiRelacionado,
        add_cfdi_relacionado,
        multi_cfdi_relacionado,
        iter_cfdi_relacionado
    );
    assert_element::<CfdiRelacionado>("cfdi:CfdiRelacionado", &[]);
    assert_element::<Emisor>("cfdi:Emisor", &[]);
    assert_element::<Receptor>("cfdi:Receptor", &[]);
    assert_element::<Conceptos>("cfdi:Conceptos", &["cfdi:Concepto"]);
    assert_multiple!(
        Conceptos,
        Concepto,
        add_concepto,
        multi_concepto,
        iter_concepto
    );
    assert_element::<Concepto>(
        "cfdi:Concepto",
        &[
            "cfdi:Impuestos",
            "cfdi:ACuentaTerceros",
            "cfdi:InformacionAduanera",
            "cfdi:CuentaPredial",
            "cfdi:ComplementoConcepto",
            "cfdi:Parte",
        ],
    );
    assert_single!(
        Concepto,
        ConceptoImpuestos,
        impuestos,
        impuestos_mut,
        add_impuestos
    );
    assert_single!(
        Concepto,
        ACuentaTerceros,
        a_cuenta_terceros,
        a_cuenta_terceros_mut,
        add_a_cuenta_terceros
    );
    assert_multiple!(
        Concepto,
        InformacionAduanera,
        add_informacion_aduanera,
        multi_informacion_aduanera,
        iter_informacion_aduanera
    );
    assert_multiple!(
        Concepto,
        CuentaPredial,
        add_cuenta_predial,
        multi_cuenta_predial,
        iter_cuenta_predial
    );
    assert_container!(
        Concepto,
        ComplementoConcepto,
        complemento_concepto,
        add_complemento_concepto
    );
    assert_multiple!(Concepto, Parte, add_parte, multi_parte, iter_parte);
    assert_element::<ConceptoImpuestos>("cfdi:Impuestos", &["cfdi:Traslados", "cfdi:Retenciones"]);
    assert_single!(
        ConceptoImpuestos,
        ConceptoTraslados,
        traslados,
        traslados_mut,
        add_traslados
    );
    assert_single!(
        ConceptoImpuestos,
        ConceptoRetenciones,
        retenciones,
        retenciones_mut,
        add_retenciones
    );
    assert_multiple!(
        ConceptoTraslados,
        ConceptoTraslado,
        add_traslado,
        multi_traslado,
        iter_traslado
    );
    assert_multiple!(
        ConceptoRetenciones,
        ConceptoRetencion,
        add_retencion,
        multi_retencion,
        iter_retencion
    );
    assert_element::<Parte>("cfdi:Parte", &["cfdi:InformacionAduanera"]);
    assert_multiple!(
        Parte,
        InformacionAduanera,
        add_informacion_aduanera,
        multi_informacion_aduanera,
        iter_informacion_aduanera
    );
    // en el comprobante, Retenciones va antes que Traslados
    assert_element::<Impuestos>("cfdi:Impuestos", &["cfdi:Retenciones", "cfdi:Traslados"]);
    assert_single!(
        Impuestos,
        Traslados,
        traslados,
        traslados_mut,
        add_traslados
    );
    assert_single!(
        Impuestos,
        Retenciones,
        retenciones,
        retenciones_mut,
        add_retenciones
    );
    assert_multiple!(
        Traslados,
        Traslado,
        add_traslado,
        multi_traslado,
        iter_traslado
    );
    assert_multiple!(
        Retenciones,
        Retencion,
        add_retencion,
        multi_retencion,
        iter_retencion
    );
    assert_element::<Complemento>("cfdi:Complemento", &[]);
    assert_element::<Addenda>("cfdi:Addenda", &[]);
}

#[test]
fn cfdi40_impuestos_helpers() {
    let mut comprobante = cfdi40::Comprobante::default();
    comprobante.add_retencion(attrs! {"Impuesto" => "001"});
    comprobante.multi_traslado([attrs! {"Impuesto" => "002"}, attrs! {"Impuesto" => "003"}]);
    comprobante.multi_retencion([attrs! {"Impuesto" => "002"}]);
    comprobante.add_traslado(attrs! {"Impuesto" => "004"});
    let impuestos = comprobante.impuestos().unwrap();
    assert_eq!(names(impuestos), ["cfdi:Retenciones", "cfdi:Traslados"]);
    assert_eq!(impuestos.traslados().unwrap().iter_traslado().count(), 3);
    assert_eq!(impuestos.retenciones().unwrap().iter_retencion().count(), 2);

    let mut concepto = cfdi40::Concepto::default();
    concepto.add_retencion(attrs! {"Impuesto" => "001"});
    concepto.add_traslado(attrs! {"Impuesto" => "002"});
    concepto.multi_traslado([attrs! {"Impuesto" => "003"}]);
    concepto.multi_retencion([attrs! {"Impuesto" => "002"}]);
    let impuestos = concepto.impuestos().unwrap();
    // en el concepto, Traslados va antes que Retenciones
    assert_eq!(names(impuestos), ["cfdi:Traslados", "cfdi:Retenciones"]);
    assert_eq!(impuestos.traslados().unwrap().iter_traslado().count(), 2);
    assert_eq!(impuestos.retenciones().unwrap().iter_retencion().count(), 2);
}

#[test]
fn cfdi40_build_in_any_order() {
    let mut comprobante = cfdi40::Comprobante::new(attrs! {"Serie" => "A", "Folio" => "1"});
    comprobante.add_addenda(Node::new("x:Addenda"));
    let pagos = comprobante.add_complemento(pagos20::Pagos::default());
    pagos
        .add_pago(attrs! {"Monto" => "1"})
        .add_docto_relacionado(attrs! {"IdDocumento" => "X"});
    pagos.add_totales(attrs! {"MontoTotalPagos" => "1"});
    comprobante.add_traslado(attrs! {"Impuesto" => "002"});
    comprobante
        .add_concepto(attrs! {"ClaveProdServ" => "01010101"})
        .add_traslado(attrs! {"Impuesto" => "002"});
    comprobante.add_receptor(attrs! {"Rfc" => "XAXX010101000"});
    comprobante.add_emisor(attrs! {"RegimenFiscal" => "601"});
    comprobante.add_cfdi_relacionados(attrs! {"TipoRelacion" => "04"});
    comprobante.add_informacion_global(attrs! {"Periodicidad" => "01"});

    assert_eq!(
        names(&comprobante),
        [
            "cfdi:InformacionGlobal",
            "cfdi:CfdiRelacionados",
            "cfdi:Emisor",
            "cfdi:Receptor",
            "cfdi:Conceptos",
            "cfdi:Impuestos",
            "cfdi:Complemento",
            "cfdi:Addenda",
        ]
    );
    let pagos = comprobante
        .complemento()
        .unwrap()
        .find_element::<pagos20::Pagos>()
        .unwrap();
    assert_eq!(names(pagos), ["pago20:Totales", "pago20:Pago"]);
    assert_eq!(pagos.attr("Version"), "2.0");
    let xml = compact(&comprobante);
    assert!(xml.starts_with(
        r#"<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:schemaLocation="http://www.sat.gob.mx/cfd/4 http://www.sat.gob.mx/sitio_internet/cfd/4/cfdv40.xsd" Version="4.0" Serie="A" Folio="1">"#
    ));

    // un nodo leído de XML se puede envolver y conserva el orden del elemento
    let node = Node::from_xml(&xml).unwrap();
    let mut read = cfdi40::Comprobante::from_node(node);
    read.add_receptor(attrs! {"Nombre" => "PUBLICO"});
    assert_eq!(read.receptor().unwrap().attr("Nombre"), "PUBLICO");
    assert_eq!(
        compact(&read).len(),
        xml.len() + r#" Nombre="PUBLICO""#.len()
    );
}

// ---------------------------------------------------------------------------------------
// Pagos 2.0

#[test]
fn pagos20_elements() {
    use pagos20::*;
    assert_element::<Pagos>("pago20:Pagos", &["pago20:Totales", "pago20:Pago"]);
    assert_fixed::<Pagos>(&[
        ("xmlns:pago20", "http://www.sat.gob.mx/Pagos20"),
        (
            "xsi:schemaLocation",
            "http://www.sat.gob.mx/Pagos20 http://www.sat.gob.mx/sitio_internet/cfd/Pagos/Pagos20.xsd",
        ),
        ("Version", "2.0"),
    ]);
    assert_single!(Pagos, Totales, totales, totales_mut, add_totales);
    assert_multiple!(Pagos, Pago, add_pago, multi_pago, iter_pago);
    assert_element::<Pago>(
        "pago20:Pago",
        &["pago20:DoctoRelacionado", "pago20:ImpuestosP"],
    );
    assert_multiple!(
        Pago,
        DoctoRelacionado,
        add_docto_relacionado,
        multi_docto_relacionado,
        iter_docto_relacionado
    );
    assert_single!(
        Pago,
        ImpuestosP,
        impuestos_p,
        impuestos_p_mut,
        add_impuestos_p
    );
    assert_element::<DoctoRelacionado>("pago20:DoctoRelacionado", &["pago20:ImpuestosDR"]);
    assert_single!(
        DoctoRelacionado,
        ImpuestosDR,
        impuestos_dr,
        impuestos_dr_mut,
        add_impuestos_dr
    );
    assert_element::<ImpuestosDR>(
        "pago20:ImpuestosDR",
        &["pago20:RetencionesDR", "pago20:TrasladosDR"],
    );
    assert_single!(
        ImpuestosDR,
        RetencionesDR,
        retenciones_dr,
        retenciones_dr_mut,
        add_retenciones_dr
    );
    assert_single!(
        ImpuestosDR,
        TrasladosDR,
        traslados_dr,
        traslados_dr_mut,
        add_traslados_dr
    );
    assert_multiple!(
        RetencionesDR,
        RetencionDR,
        add_retencion_dr,
        multi_retencion_dr,
        iter_retencion_dr
    );
    assert_multiple!(
        TrasladosDR,
        TrasladoDR,
        add_traslado_dr,
        multi_traslado_dr,
        iter_traslado_dr
    );
    assert_element::<ImpuestosP>(
        "pago20:ImpuestosP",
        &["pago20:RetencionesP", "pago20:TrasladosP"],
    );
    assert_single!(
        ImpuestosP,
        RetencionesP,
        retenciones_p,
        retenciones_p_mut,
        add_retenciones_p
    );
    assert_single!(
        ImpuestosP,
        TrasladosP,
        traslados_p,
        traslados_p_mut,
        add_traslados_p
    );
    assert_multiple!(
        RetencionesP,
        RetencionP,
        add_retencion_p,
        multi_retencion_p,
        iter_retencion_p
    );
    assert_multiple!(
        TrasladosP,
        TrasladoP,
        add_traslado_p,
        multi_traslado_p,
        iter_traslado_p
    );
}

#[test]
fn pagos20_helpers() {
    let mut pago = pagos20::Pago::default();
    pago.add_traslado_p(attrs! {"ImpuestoP" => "002"});
    pago.add_retencion_p(attrs! {"ImpuestoP" => "001"});
    let docto = pago.add_docto_relacionado(attrs! {"IdDocumento" => "X"});
    docto.add_traslado_dr(attrs! {"ImpuestoDR" => "002"});
    docto.add_retencion_dr(attrs! {"ImpuestoDR" => "001"});
    assert_eq!(
        names(&pago),
        ["pago20:DoctoRelacionado", "pago20:ImpuestosP"]
    );
    assert_eq!(
        names(pago.impuestos_p().unwrap()),
        ["pago20:RetencionesP", "pago20:TrasladosP"]
    );
    let docto = pago.iter_docto_relacionado().next().unwrap();
    assert_eq!(
        names(docto.impuestos_dr().unwrap()),
        ["pago20:RetencionesDR", "pago20:TrasladosDR"]
    );
}

// ---------------------------------------------------------------------------------------
// Nómina 1.2

#[test]
fn nomina12_elements() {
    use nomina12::*;
    assert_element::<Nomina>(
        "nomina12:Nomina",
        &[
            "nomina12:Emisor",
            "nomina12:Receptor",
            "nomina12:Percepciones",
            "nomina12:Deducciones",
            "nomina12:OtrosPagos",
            "nomina12:Incapacidades",
        ],
    );
    assert_fixed::<Nomina>(&[
        ("xmlns:nomina12", "http://www.sat.gob.mx/nomina12"),
        (
            "xsi:schemaLocation",
            "http://www.sat.gob.mx/nomina12 http://www.sat.gob.mx/sitio_internet/cfd/nomina/nomina12.xsd",
        ),
        ("Version", "1.2"),
    ]);
    assert_single!(Nomina, Emisor, emisor, emisor_mut, add_emisor);
    assert_single!(Nomina, Receptor, receptor, receptor_mut, add_receptor);
    assert_single!(
        Nomina,
        Percepciones,
        percepciones,
        percepciones_mut,
        add_percepciones
    );
    assert_single!(
        Nomina,
        Deducciones,
        deducciones,
        deducciones_mut,
        add_deducciones
    );
    assert_single!(
        Nomina,
        OtrosPagos,
        otros_pagos,
        otros_pagos_mut,
        add_otros_pagos
    );
    assert_single!(
        Nomina,
        Incapacidades,
        incapacidades,
        incapacidades_mut,
        add_incapacidades
    );
    assert_single!(
        Emisor,
        EntidadSNCF,
        entidad_sncf,
        entidad_sncf_mut,
        add_entidad_sncf
    );
    assert_multiple!(
        Receptor,
        SubContratacion,
        add_sub_contratacion,
        multi_sub_contratacion,
        iter_sub_contratacion
    );
    assert_element::<Percepciones>(
        "nomina12:Percepciones",
        &[
            "nomina12:Percepcion",
            "nomina12:JubilacionPensionRetiro",
            "nomina12:SeparacionIndemnizacion",
        ],
    );
    assert_multiple!(
        Percepciones,
        Percepcion,
        add_percepcion,
        multi_percepcion,
        iter_percepcion
    );
    assert_single!(
        Percepciones,
        JubilacionPensionRetiro,
        jubilacion_pension_retiro,
        jubilacion_pension_retiro_mut,
        add_jubilacion_pension_retiro
    );
    assert_single!(
        Percepciones,
        SeparacionIndemnizacion,
        separacion_indemnizacion,
        separacion_indemnizacion_mut,
        add_separacion_indemnizacion
    );
    assert_element::<Percepcion>(
        "nomina12:Percepcion",
        &["nomina12:AccionesOTitulos", "nomina12:HorasExtra"],
    );
    assert_single!(
        Percepcion,
        AccionesOTitulos,
        acciones_o_titulos,
        acciones_o_titulos_mut,
        add_acciones_o_titulos
    );
    assert_multiple!(
        Percepcion,
        HorasExtra,
        add_horas_extra,
        multi_horas_extra,
        iter_horas_extra
    );
    assert_multiple!(
        Deducciones,
        Deduccion,
        add_deduccion,
        multi_deduccion,
        iter_deduccion
    );
    assert_multiple!(
        OtrosPagos,
        OtroPago,
        add_otro_pago,
        multi_otro_pago,
        iter_otro_pago
    );
    assert_element::<OtroPago>(
        "nomina12:OtroPago",
        &[
            "nomina12:SubsidioAlEmpleo",
            "nomina12:CompensacionSaldosAFavor",
        ],
    );
    assert_single!(
        OtroPago,
        SubsidioAlEmpleo,
        subsidio_al_empleo,
        subsidio_al_empleo_mut,
        add_subsidio_al_empleo
    );
    assert_single!(
        OtroPago,
        CompensacionSaldosAFavor,
        compensacion_saldos_a_favor,
        compensacion_saldos_a_favor_mut,
        add_compensacion_saldos_a_favor
    );
    assert_multiple!(
        Incapacidades,
        Incapacidad,
        add_incapacidad,
        multi_incapacidad,
        iter_incapacidad
    );
}

#[test]
fn nomina12_helpers() {
    let mut nomina = nomina12::Nomina::new(attrs! {"TipoNomina" => "O"});
    nomina.add_incapacidad(attrs! {"DiasIncapacidad" => "1"});
    nomina.add_otro_pago(attrs! {"TipoOtroPago" => "002"});
    nomina.add_deduccion(attrs! {"TipoDeduccion" => "001"});
    nomina
        .add_percepcion(attrs! {"TipoPercepcion" => "001"})
        .add_horas_extra(attrs! {"Dias" => "1"});
    nomina.add_receptor(attrs! {"Curp" => "X"});
    nomina.add_emisor(attrs! {"RegistroPatronal" => "Y"});
    assert_eq!(
        names(&nomina),
        [
            "nomina12:Emisor",
            "nomina12:Receptor",
            "nomina12:Percepciones",
            "nomina12:Deducciones",
            "nomina12:OtrosPagos",
            "nomina12:Incapacidades",
        ]
    );
}

// ---------------------------------------------------------------------------------------
// Carta Porte 3.1

#[test]
fn cartaporte31_elements() {
    use cartaporte31::*;
    assert_element::<CartaPorte>(
        "cartaporte31:CartaPorte",
        &[
            "cartaporte31:RegimenesAduaneros",
            "cartaporte31:Ubicaciones",
            "cartaporte31:Mercancias",
            "cartaporte31:FiguraTransporte",
        ],
    );
    assert_fixed::<CartaPorte>(&[
        ("xmlns:cartaporte31", "http://www.sat.gob.mx/CartaPorte31"),
        (
            "xsi:schemaLocation",
            "http://www.sat.gob.mx/CartaPorte31 http://www.sat.gob.mx/sitio_internet/cfd/CartaPorte/CartaPorte31.xsd",
        ),
        ("Version", "3.1"),
    ]);
    assert_single!(
        CartaPorte,
        RegimenesAduaneros,
        regimenes_aduaneros,
        regimenes_aduaneros_mut,
        add_regimenes_aduaneros
    );
    assert_single!(
        CartaPorte,
        Ubicaciones,
        ubicaciones,
        ubicaciones_mut,
        add_ubicaciones
    );
    assert_single!(
        CartaPorte,
        Mercancias,
        mercancias,
        mercancias_mut,
        add_mercancias
    );
    assert_single!(
        CartaPorte,
        FiguraTransporte,
        figura_transporte,
        figura_transporte_mut,
        add_figura_transporte
    );
    assert_multiple!(
        RegimenesAduaneros,
        RegimenAduaneroCCP,
        add_regimen_aduanero_ccp,
        multi_regimen_aduanero_ccp,
        iter_regimen_aduanero_ccp
    );
    assert_multiple!(
        Ubicaciones,
        Ubicacion,
        add_ubicacion,
        multi_ubicacion,
        iter_ubicacion
    );
    assert_single!(
        Ubicacion,
        Domicilio,
        domicilio,
        domicilio_mut,
        add_domicilio
    );
    assert_element::<Mercancias>(
        "cartaporte31:Mercancias",
        &[
            "cartaporte31:Mercancia",
            "cartaporte31:Autotransporte",
            "cartaporte31:TransporteMaritimo",
            "cartaporte31:TransporteAereo",
            "cartaporte31:TransporteFerroviario",
        ],
    );
    assert_multiple!(
        Mercancias,
        Mercancia,
        add_mercancia,
        multi_mercancia,
        iter_mercancia
    );
    assert_single!(
        Mercancias,
        Autotransporte,
        autotransporte,
        autotransporte_mut,
        add_autotransporte
    );
    assert_single!(
        Mercancias,
        TransporteMaritimo,
        transporte_maritimo,
        transporte_maritimo_mut,
        add_transporte_maritimo
    );
    assert_single!(
        Mercancias,
        TransporteAereo,
        transporte_aereo,
        transporte_aereo_mut,
        add_transporte_aereo
    );
    assert_single!(
        Mercancias,
        TransporteFerroviario,
        transporte_ferroviario,
        transporte_ferroviario_mut,
        add_transporte_ferroviario
    );
    assert_element::<Mercancia>(
        "cartaporte31:Mercancia",
        &[
            "cartaporte31:DocumentacionAduanera",
            "cartaporte31:GuiasIdentificacion",
            "cartaporte31:CantidadTransporta",
            "cartaporte31:DetalleMercancia",
        ],
    );
    assert_multiple!(
        Mercancia,
        DocumentacionAduanera,
        add_documentacion_aduanera,
        multi_documentacion_aduanera,
        iter_documentacion_aduanera
    );
    assert_multiple!(
        Mercancia,
        GuiasIdentificacion,
        add_guias_identificacion,
        multi_guias_identificacion,
        iter_guias_identificacion
    );
    assert_multiple!(
        Mercancia,
        CantidadTransporta,
        add_cantidad_transporta,
        multi_cantidad_transporta,
        iter_cantidad_transporta
    );
    assert_single!(
        Mercancia,
        DetalleMercancia,
        detalle_mercancia,
        detalle_mercancia_mut,
        add_detalle_mercancia
    );
    assert_element::<Autotransporte>(
        "cartaporte31:Autotransporte",
        &[
            "cartaporte31:IdentificacionVehicular",
            "cartaporte31:Seguros",
            "cartaporte31:Remolques",
        ],
    );
    assert_single!(
        Autotransporte,
        IdentificacionVehicular,
        identificacion_vehicular,
        identificacion_vehicular_mut,
        add_identificacion_vehicular
    );
    assert_single!(Autotransporte, Seguros, seguros, seguros_mut, add_seguros);
    assert_single!(
        Autotransporte,
        Remolques,
        remolques,
        remolques_mut,
        add_remolques
    );
    assert_multiple!(
        Remolques,
        Remolque,
        add_remolque,
        multi_remolque,
        iter_remolque
    );
    // Contenedor tiene estructura distinta en el transporte marítimo y en el ferroviario
    assert_multiple!(
        TransporteMaritimo,
        ContenedorMaritimo,
        add_contenedor,
        multi_contenedor,
        iter_contenedor
    );
    assert_single!(
        ContenedorMaritimo,
        RemolquesCCP,
        remolques_ccp,
        remolques_ccp_mut,
        add_remolques_ccp
    );
    assert_multiple!(
        RemolquesCCP,
        RemolqueCCP,
        add_remolque_ccp,
        multi_remolque_ccp,
        iter_remolque_ccp
    );
    assert_element::<TransporteFerroviario>(
        "cartaporte31:TransporteFerroviario",
        &["cartaporte31:DerechosDePaso", "cartaporte31:Carro"],
    );
    assert_multiple!(
        TransporteFerroviario,
        DerechosDePaso,
        add_derechos_de_paso,
        multi_derechos_de_paso,
        iter_derechos_de_paso
    );
    assert_multiple!(
        TransporteFerroviario,
        Carro,
        add_carro,
        multi_carro,
        iter_carro
    );
    assert_multiple!(
        Carro,
        ContenedorFerroviario,
        add_contenedor,
        multi_contenedor,
        iter_contenedor
    );
    assert_eq!(ContenedorMaritimo::NAME, ContenedorFerroviario::NAME);
    assert_multiple!(
        FiguraTransporte,
        TiposFigura,
        add_tipos_figura,
        multi_tipos_figura,
        iter_tipos_figura
    );
    assert_element::<TiposFigura>(
        "cartaporte31:TiposFigura",
        &["cartaporte31:PartesTransporte", "cartaporte31:Domicilio"],
    );
    assert_multiple!(
        TiposFigura,
        PartesTransporte,
        add_partes_transporte,
        multi_partes_transporte,
        iter_partes_transporte
    );
    // el domicilio de la figura de transporte comparte el tipo con el de la ubicación
    assert_single!(
        TiposFigura,
        Domicilio,
        domicilio,
        domicilio_mut,
        add_domicilio
    );
}

// ---------------------------------------------------------------------------------------
// Comercio exterior 2.0

#[test]
fn cce20_elements() {
    use cce20::*;
    assert_element::<ComercioExterior>(
        "cce20:ComercioExterior",
        &[
            "cce20:Emisor",
            "cce20:Propietario",
            "cce20:Receptor",
            "cce20:Destinatario",
            "cce20:Mercancias",
        ],
    );
    assert_fixed::<ComercioExterior>(&[
        ("xmlns:cce20", "http://www.sat.gob.mx/ComercioExterior20"),
        (
            "xsi:schemaLocation",
            "http://www.sat.gob.mx/ComercioExterior20 http://www.sat.gob.mx/sitio_internet/cfd/ComercioExterior20/ComercioExterior20.xsd",
        ),
        ("Version", "2.0"),
    ]);
    assert_single!(ComercioExterior, Emisor, emisor, emisor_mut, add_emisor);
    assert_multiple!(
        ComercioExterior,
        Propietario,
        add_propietario,
        multi_propietario,
        iter_propietario
    );
    assert_single!(
        ComercioExterior,
        Receptor,
        receptor,
        receptor_mut,
        add_receptor
    );
    assert_multiple!(
        ComercioExterior,
        Destinatario,
        add_destinatario,
        multi_destinatario,
        iter_destinatario
    );
    assert_single!(
        ComercioExterior,
        Mercancias,
        mercancias,
        mercancias_mut,
        add_mercancias
    );
    assert_single!(
        Emisor,
        EmisorDomicilio,
        domicilio,
        domicilio_mut,
        add_domicilio
    );
    assert_single!(Receptor, Domicilio, domicilio, domicilio_mut, add_domicilio);
    // el domicilio del destinatario es igual al del receptor y puede repetirse
    assert_multiple!(
        Destinatario,
        Domicilio,
        add_domicilio,
        multi_domicilio,
        iter_domicilio
    );
    assert_multiple!(
        Mercancias,
        Mercancia,
        add_mercancia,
        multi_mercancia,
        iter_mercancia
    );
    assert_multiple!(
        Mercancia,
        DescripcionesEspecificas,
        add_descripciones_especificas,
        multi_descripciones_especificas,
        iter_descripciones_especificas
    );
}

// ---------------------------------------------------------------------------------------
// Otros complementos

#[test]
fn implocal10_elements() {
    use implocal10::*;
    assert_element::<ImpuestosLocales>(
        "implocal:ImpuestosLocales",
        &["implocal:RetencionesLocales", "implocal:TrasladosLocales"],
    );
    assert_fixed::<ImpuestosLocales>(&[
        ("xmlns:implocal", "http://www.sat.gob.mx/implocal"),
        (
            "xsi:schemaLocation",
            "http://www.sat.gob.mx/implocal http://www.sat.gob.mx/sitio_internet/cfd/implocal/implocal.xsd",
        ),
        ("version", "1.0"),
    ]);
    assert_multiple!(
        ImpuestosLocales,
        RetencionesLocales,
        add_retenciones_locales,
        multi_retenciones_locales,
        iter_retenciones_locales
    );
    assert_multiple!(
        ImpuestosLocales,
        TrasladosLocales,
        add_traslados_locales,
        multi_traslados_locales,
        iter_traslados_locales
    );
    let mut implocal = ImpuestosLocales::default();
    implocal.add_traslado_local(attrs! {"ImpLocTrasladado" => "ISH"});
    implocal.add_retencion_local(attrs! {"ImpLocRetenido" => "IVA"});
    assert_eq!(
        names(&implocal),
        ["implocal:RetencionesLocales", "implocal:TrasladosLocales"]
    );
}

#[test]
fn tfd11_and_leyendas() {
    assert_element::<tfd11::TimbreFiscalDigital>("tfd:TimbreFiscalDigital", &[]);
    assert_fixed::<tfd11::TimbreFiscalDigital>(&[
        ("xmlns:tfd", "http://www.sat.gob.mx/TimbreFiscalDigital"),
        (
            "xsi:schemaLocation",
            "http://www.sat.gob.mx/TimbreFiscalDigital http://www.sat.gob.mx/sitio_internet/cfd/TimbreFiscalDigital/TimbreFiscalDigitalv11.xsd",
        ),
        ("Version", "1.1"),
    ]);
    use leyendasfisc10::*;
    assert_element::<LeyendasFiscales>("leyendasFisc:LeyendasFiscales", &["leyendasFisc:Leyenda"]);
    assert_multiple!(
        LeyendasFiscales,
        Leyenda,
        add_leyenda,
        multi_leyenda,
        iter_leyenda
    );
    assert_eq!(LeyendasFiscales::default().attr("version"), "1.0");
}

#[test]
fn retenciones20_elements() {
    use retenciones20::*;
    assert_element::<Retenciones>(
        "retenciones:Retenciones",
        &[
            "retenciones:CfdiRetenRelacionados",
            "retenciones:Emisor",
            "retenciones:Receptor",
            "retenciones:Periodo",
            "retenciones:Totales",
            "retenciones:Complemento",
            "retenciones:Addenda",
        ],
    );
    assert_fixed::<Retenciones>(&[
        (
            "xmlns:retenciones",
            "http://www.sat.gob.mx/esquemas/retencionpago/2",
        ),
        ("xmlns:xsi", "http://www.w3.org/2001/XMLSchema-instance"),
        (
            "xsi:schemaLocation",
            "http://www.sat.gob.mx/esquemas/retencionpago/2 http://www.sat.gob.mx/esquemas/retencionpago/2/retencionpagov2.xsd",
        ),
        ("Version", "2.0"),
    ]);
    assert_single!(
        Retenciones,
        CfdiRetenRelacionados,
        cfdi_reten_relacionados,
        cfdi_reten_relacionados_mut,
        add_cfdi_reten_relacionados
    );
    assert_single!(Retenciones, Emisor, emisor, emisor_mut, add_emisor);
    assert_single!(Retenciones, Receptor, receptor, receptor_mut, add_receptor);
    assert_single!(Retenciones, Periodo, periodo, periodo_mut, add_periodo);
    assert_single!(Retenciones, Totales, totales, totales_mut, add_totales);
    assert_container!(Retenciones, Complemento, complemento, add_complemento);
    assert_container!(Retenciones, Addenda, addenda, add_addenda);
    assert_single!(Receptor, Nacional, nacional, nacional_mut, add_nacional);
    assert_single!(
        Receptor,
        Extranjero,
        extranjero,
        extranjero_mut,
        add_extranjero
    );
    assert_multiple!(
        Totales,
        ImpRetenidos,
        add_imp_retenidos,
        multi_imp_retenidos,
        iter_imp_retenidos
    );

    let mut retenciones = Retenciones::default();
    retenciones.multi_imp_retenidos([
        attrs! {"ImpuestoRet" => "001"},
        attrs! {"ImpuestoRet" => "002"},
    ]);
    retenciones.add_imp_retenidos(attrs! {"ImpuestoRet" => "003"});
    assert_eq!(
        retenciones.totales().unwrap().iter_imp_retenidos().count(),
        3
    );
    // Nacional y Extranjero son excluyentes (xs:choice)
    let receptor = Receptor::SPEC.unwrap();
    assert_eq!(receptor.choices.len(), 1);
    assert_eq!(
        receptor.child("retenciones:Nacional").unwrap().choice,
        Some(0)
    );
    assert_eq!(
        receptor.child("retenciones:Extranjero").unwrap().choice,
        Some(0)
    );
}

// ---------------------------------------------------------------------------------------
// Metadatos

#[test]
fn specs_describe_attributes() {
    let spec = cfdi40::Comprobante::SPEC.unwrap();
    let version = spec.attribute("Version").unwrap();
    assert!(version.required);
    assert_eq!(version.fixed, Some("4.0"));
    let serie = spec.attribute("Serie").unwrap();
    assert!(!serie.required);
    assert_eq!(serie.value.min_length, Some(1));
    assert_eq!(serie.value.max_length, Some(25));
    assert_eq!(serie.value.patterns, ["[^|]{1,25}"]);
    let forma_pago = spec.attribute("FormaPago").unwrap();
    assert!(forma_pago.value.catalog);
    assert_eq!(forma_pago.value.type_name, Some("catCFDI:c_FormaPago"));
    let total = spec.attribute("Total").unwrap();
    assert_eq!(total.value.base, "xs:decimal");
    assert_eq!(total.value.fraction_digits, Some(6));
    assert_eq!(total.value.min_inclusive, Some("0.000000"));
    assert!(
        total
            .documentation
            .starts_with("Atributo requerido para representar la suma")
    );

    let complemento = spec.child("cfdi:Complemento").unwrap();
    assert!(complemento.element.any_children);
    assert_eq!(
        (complemento.min_occurs, complemento.max_occurs),
        (0, Some(1))
    );
    let relacionados = spec.child("cfdi:CfdiRelacionados").unwrap();
    assert_eq!(relacionados.max_occurs, None);

    let pagos = find_schema("http://www.sat.gob.mx/Pagos20").unwrap();
    assert_eq!(pagos.kind, SchemaKind::Complemento);
    assert_eq!(pagos.root("Pagos").unwrap().rust_type, "Pagos");
    let iedu = find_schema("http://www.sat.gob.mx/iedu").unwrap();
    assert_eq!(iedu.kind, SchemaKind::ComplementoConcepto);
}

/// Llena un nodo con todos los hijos posibles agregándolos en orden inverso.
fn fill(node: &mut Node, spec: &'static ElementSpec, depth: usize) {
    assert!(depth < 20, "estructura demasiado profunda en {}", spec.name);
    for child in spec.children.iter().rev() {
        let count = if child.max_occurs.is_none_or(|max| max > 1) {
            2
        } else {
            1
        };
        for _ in 0..count {
            let mut child_node = (child.element.create)();
            fill(&mut child_node, child.element, depth + 1);
            node.add_child(child_node);
        }
    }
    if spec.any_children {
        node.add_child(Node::new("x:Cualquiera"));
    }
}

/// Verifica que los hijos estén en el orden del XSD en todo el árbol.
fn check_order(node: &Node, spec: &'static ElementSpec) {
    let expected: Vec<&str> = spec.children.iter().map(|child| child.name).collect();
    assert_eq!(
        node.children_order().unwrap_or(&[]),
        expected.as_slice(),
        "orden de hijos de {} ({})",
        spec.name,
        spec.rust_type
    );
    let mut last = 0;
    for child in node.children() {
        let Some(position) = expected.iter().position(|name| *name == child.name()) else {
            assert!(
                spec.any_children,
                "hijo inesperado {} en {}",
                child.name(),
                spec.name
            );
            continue;
        };
        assert!(
            position >= last,
            "{} fuera de orden en {}",
            child.name(),
            spec.name
        );
        last = position;
        check_order(child, spec.children[position].element);
    }
}

#[test]
fn smoke_all_schemas_in_xsd_order() {
    assert!(SCHEMAS.len() >= 47);
    let mut modules: Vec<&str> = SCHEMAS.iter().map(|schema| schema.module).collect();
    modules.sort_unstable();
    modules.dedup();
    assert_eq!(modules.len(), SCHEMAS.len(), "módulos repetidos");
    for schema in SCHEMAS {
        assert!(!schema.roots.is_empty(), "{} sin raíz", schema.module);
        for root in schema.roots {
            let mut node = (root.create)();
            assert_eq!(node.name(), root.name);
            assert_eq!(
                node.attr(&format!("xmlns:{}", schema.prefix)),
                schema.namespace
            );
            assert_eq!(
                node.attr("xsi:schemaLocation"),
                format!("{} {}", schema.namespace, schema.xsd_location)
            );
            for attribute in root.attributes.iter().filter(|a| a.fixed.is_some()) {
                assert_eq!(Some(node.attr(attribute.name)), attribute.fixed);
            }
            fill(&mut node, root, 0);
            check_order(&node, root);
            let reread = Node::from_xml(&node.to_xml()).expect("XML bien formado");
            assert_eq!(compact(&reread), compact(&node), "{}", schema.module);
        }
    }
}

/// Valida documentos construidos con los elementos contra los XSD del espejo local del SAT
/// usando `xmllint`. Requiere `xmllint` y la variable `SAT_RESOURCES` (o el espejo en la
/// ruta por omisión del generador).
#[test]
#[ignore = "requiere xmllint y el espejo local de recursos del SAT"]
fn xmllint_validates_built_documents() {
    let resources = std::env::var("SAT_RESOURCES").unwrap_or_else(|_| {
        "/Volumes/Ivan/Codigoaxaca/rust-libraries/.sat-resources/resources-sat-xml/resources"
            .to_string()
    });
    let resources = std::path::Path::new(&resources);
    assert!(resources.is_dir(), "no existe {}", resources.display());

    let comprobante = sample_cfdi_with_pagos();
    validate_with_xmllint(
        resources,
        &compact(&comprobante),
        &[cfdi40::SCHEMA.xsd_location, pagos20::SCHEMA.xsd_location],
        &[cfdi40::NAMESPACE, pagos20::NAMESPACE],
    );
    let retenciones = sample_retenciones_with_dividendos();
    validate_with_xmllint(
        resources,
        &compact(&retenciones),
        &[
            retenciones20::SCHEMA.xsd_location,
            cfdiutils::elements::dividendos10::SCHEMA.xsd_location,
        ],
        &[
            retenciones20::NAMESPACE,
            cfdiutils::elements::dividendos10::NAMESPACE,
        ],
    );
}

fn validate_with_xmllint(
    resources: &std::path::Path,
    xml: &str,
    locations: &[&str],
    namespaces: &[&str],
) {
    let dir = std::env::temp_dir().join(format!("cfdiutils-xmllint-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut imports = String::new();
    for (location, namespace) in locations.iter().zip(namespaces) {
        let local = resources.join(location.trim_start_matches("http://"));
        imports.push_str(&format!(
            r#"<xs:import namespace="{namespace}" schemaLocation="{}"/>"#,
            local.display()
        ));
    }
    let wrapper = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">{imports}</xs:schema>"#
    );
    let schema_path = dir.join("schema.xsd");
    let xml_path = dir.join("document.xml");
    std::fs::write(&schema_path, wrapper).unwrap();
    std::fs::write(&xml_path, xml).unwrap();
    let output = std::process::Command::new("xmllint")
        .arg("--noout")
        .arg("--nonet")
        .arg("--schema")
        .arg(&schema_path)
        .arg(&xml_path)
        .output()
        .expect("ejecutar xmllint");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        output.status.success(),
        "xmllint: {}\n{xml}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn sample_cfdi_with_pagos() -> cfdi40::Comprobante {
    let mut comprobante = cfdi40::Comprobante::new(attrs! {
        "Serie" => "P",
        "Folio" => "1",
        "Fecha" => "2024-01-15T12:00:00",
        "Sello" => "",
        "NoCertificado" => "30001000000500003416",
        "Certificado" => "",
        "SubTotal" => "0",
        "Moneda" => "XXX",
        "Total" => "0",
        "TipoDeComprobante" => "P",
        "Exportacion" => "01",
        "LugarExpedicion" => "42501",
    });
    // complemento antes que el emisor: el orden se corrige solo
    let pagos = comprobante.add_complemento(pagos20::Pagos::default());
    let pago = pagos.add_pago(attrs! {
        "FechaPago" => "2024-01-15T12:00:00",
        "FormaDePagoP" => "03",
        "MonedaP" => "MXN",
        "TipoCambioP" => "1",
        "Monto" => "116.00",
    });
    pago.add_traslado_p(attrs! {
        "BaseP" => "100.00",
        "ImpuestoP" => "002",
        "TipoFactorP" => "Tasa",
        "TasaOCuotaP" => "0.160000",
        "ImporteP" => "16.00",
    });
    pago.add_docto_relacionado(attrs! {
        "IdDocumento" => "11111111-2222-3333-4444-000000000001",
        "MonedaDR" => "MXN",
        "EquivalenciaDR" => "1",
        "NumParcialidad" => "1",
        "ImpSaldoAnt" => "116.00",
        "ImpPagado" => "116.00",
        "ImpSaldoInsoluto" => "0.00",
        "ObjetoImpDR" => "02",
    })
    .add_traslado_dr(attrs! {
        "BaseDR" => "100.00",
        "ImpuestoDR" => "002",
        "TipoFactorDR" => "Tasa",
        "TasaOCuotaDR" => "0.160000",
        "ImporteDR" => "16.00",
    });
    pagos.add_totales(attrs! {
        "TotalTrasladosBaseIVA16" => "100.00",
        "TotalTrasladosImpuestoIVA16" => "16.00",
        "MontoTotalPagos" => "116.00",
    });
    comprobante.add_concepto(attrs! {
        "ClaveProdServ" => "84111506",
        "Cantidad" => "1",
        "ClaveUnidad" => "ACT",
        "Descripcion" => "Pago",
        "ValorUnitario" => "0",
        "Importe" => "0",
        "ObjetoImp" => "01",
    });
    comprobante.add_receptor(attrs! {
        "Rfc" => "XAXX010101000",
        "Nombre" => "PUBLICO EN GENERAL",
        "DomicilioFiscalReceptor" => "42501",
        "RegimenFiscalReceptor" => "616",
        "UsoCFDI" => "CP01",
    });
    comprobante.add_emisor(attrs! {
        "Rfc" => "EKU9003173C9",
        "Nombre" => "ESCUELA KEMPER URGATE",
        "RegimenFiscal" => "601",
    });
    comprobante
}

fn sample_retenciones_with_dividendos() -> retenciones20::Retenciones {
    use cfdiutils::elements::dividendos10;
    let mut retenciones = retenciones20::Retenciones::new(attrs! {
        "NoCertificado" => "30001000000500003416",
        "Certificado" => "",
        "Sello" => "",
        "FechaExp" => "2024-01-15T12:00:00",
        "LugarExpRetenc" => "42501",
        "CveRetenc" => "14",
    });
    let dividendos = retenciones.add_complemento(dividendos10::Dividendos::default());
    dividendos.add_divid_o_util(attrs! {
        "CveTipDivOUtil" => "01",
        "MontISRAcredRetMexico" => "0",
        "MontISRAcredRetExtranjero" => "0",
        "TipoSocDistrDiv" => "Sociedad Nacional",
    });
    retenciones.add_imp_retenidos(attrs! {
        "BaseRet" => "100",
        "ImpuestoRet" => "001",
        "MontoRet" => "10",
        "TipoPagoRet" => "01",
    });
    retenciones.add_totales(attrs! {
        "MontoTotOperacion" => "100",
        "MontoTotGrav" => "100",
        "MontoTotExent" => "0",
        "MontoTotRet" => "10",
    });
    retenciones.add_periodo(attrs! {"MesIni" => "01", "MesFin" => "01", "Ejercicio" => "2024"});
    retenciones
        .add_receptor(attrs! {"NacionalidadR" => "Nacional"})
        .add_nacional(attrs! {
            "RfcR" => "XAXX010101000",
            "NomDenRazSocR" => "PUBLICO EN GENERAL",
            "DomicilioFiscalR" => "42501",
        });
    retenciones.add_emisor(attrs! {
        "RfcE" => "EKU9003173C9",
        "NomDenRazSocE" => "ESCUELA KEMPER URGATE",
        "RegimenFiscalE" => "601",
    });
    retenciones
}
