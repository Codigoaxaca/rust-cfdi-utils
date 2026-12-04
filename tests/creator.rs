//! Creación y sellado de CFDI 4.0 y Retenciones 2.0.

use cfdiutils::attrs;
use cfdiutils::cadena_origen::CadenaOrigenBuilder;
use cfdiutils::certificado::{Certificado, Credential, PrivateKey, SignatureAlgorithm};
use cfdiutils::creator::{CfdiCreator40, CreatorError, RetencionesCreator20};
use cfdiutils::nodes::Node;
use cfdiutils::{Cfdi, CfdiVersion, Error};
use pretty_assertions::assert_eq;

fn asset(name: &str) -> String {
    format!("{}/tests/assets/{name}", env!("CARGO_MANIFEST_DIR"))
}

fn csd() -> Credential {
    Credential::open_files(
        asset("certs/EKU9003173C9.cer"),
        asset("certs/EKU9003173C9.key"),
        "12345678a",
    )
    .unwrap()
}

/// Copia del nodo con los atributos ordenados por nombre, para comparar sin importar el orden.
fn normalize(node: &Node) -> Node {
    let mut attributes: Vec<(&str, &str)> = node.attributes().iter().collect();
    attributes.sort();
    let mut normalized = Node::with_attributes(node.name(), attributes);
    normalized.set_value(node.value());
    for child in node.children() {
        normalized.add_child(normalize(child));
    }
    normalized
}

/// Mismo caso que `CreateComprobante40CaseTest::testCreateCfdiUsingComprobanteElement` de
/// eclipxe13/CfdiUtils: el XML resultante (incluyendo el sello) debe ser idéntico.
fn create_cfdi_with_discounts(csd: &Credential) -> CfdiCreator40 {
    let mut creator = CfdiCreator40::with_certificado(
        attrs! {
            "Serie" => "XXX",
            "Folio" => "0000123456",
            "Fecha" => "2023-06-18T19:20:21",
            "FormaPago" => "01",
            "Moneda" => "USD",
            "TipoCambio" => "18.9008",
            "TipoDeComprobante" => "I",
            "Exportacion" => "01",
            "LugarExpedicion" => "52000",
        },
        csd.certificado(),
    );

    let comprobante = creator.comprobante_mut();
    comprobante.set_attribute("MetodoPago", "PUE");
    comprobante.add_emisor(attrs! {"RegimenFiscal" => "601"});
    comprobante.add_receptor(attrs! {
        "Rfc" => "COSC8001137NA",
        "Nombre" => "Carlos Cortés Soto",
        "UsoCFDI" => "G01",
        "RegimenFiscalReceptor" => "612",
        "DomicilioFiscalReceptor" => "52000",
    });

    let concepto = comprobante.add_concepto(attrs! {
        "ClaveProdServ" => "52161557",
        "NoIdentificacion" => "GAMEPAD007",
        "Cantidad" => "4",
        "ClaveUnidad" => "H87",
        "Unidad" => "PIEZA",
        "Descripcion" => "Portable tetris gamepad pro++",
        "ValorUnitario" => "500",
        "Importe" => "2000",
        "Descuento" => "500",
        "ObjetoImp" => "02",
    });
    concepto.add_traslado(attrs! {
        "Base" => "1500",
        "Impuesto" => "002",
        "TipoFactor" => "Tasa",
        "TasaOCuota" => "0.160000",
        "Importe" => "240",
    });
    concepto.multi_informacion_aduanera([
        [("NumeroPedimento", "17  24  3420  7010987")],
        [("NumeroPedimento", "17  24  3420  7010123")],
    ]);

    comprobante
        .add_concepto(attrs! {
            "ClaveProdServ" => "43211914",
            "NoIdentificacion" => "SCREEN5004",
            "Cantidad" => "1",
            "ClaveUnidad" => "H87",
            "Unidad" => "PIEZA",
            "Descripcion" => "Pantalla led 3x4\" con entrada HDMI",
            "ValorUnitario" => "1000",
            "Importe" => "1000",
            "ObjetoImp" => "02",
        })
        .add_traslado(attrs! {
            "Base" => "1000",
            "Impuesto" => "002",
            "TipoFactor" => "Tasa",
            "TasaOCuota" => "0.160000",
            "Importe" => "160",
        });

    comprobante
        .add_concepto(attrs! {
            "ClaveProdServ" => "78121603",
            "NoIdentificacion" => "FLETE-MX",
            "Cantidad" => "1",
            "ClaveUnidad" => "E48",
            "Unidad" => "SERVICIO",
            "Descripcion" => "Servicio de envío de mercancías",
            "ValorUnitario" => "300",
            "Importe" => "300",
            "ObjetoImp" => "02",
        })
        .add_traslado(attrs! {
            "Base" => "300",
            "Impuesto" => "002",
            "TipoFactor" => "Tasa",
            "TasaOCuota" => "0.160000",
            "Importe" => "48",
        });

    creator.add_sumas_conceptos(2);
    creator.add_sello(csd).unwrap();
    creator
}

#[test]
fn creates_the_same_cfdi_as_cfdiutils_php() {
    let csd = csd();
    let creator = create_cfdi_with_discounts(&csd);
    let xml = creator.as_xml();
    assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));

    let expected = std::fs::read_to_string(asset("created-with-discounts-40.xml")).unwrap();
    let expected = Node::from_xml(&expected).unwrap();
    let actual = Node::from_xml(&xml).unwrap();
    assert_eq!(normalize(&actual), normalize(&expected));
}

#[test]
fn created_cfdi_passes_validation() {
    let csd = csd();
    let creator = create_cfdi_with_discounts(&csd);
    let asserts = creator.validate();
    let problems: Vec<_> = asserts.errors().chain(asserts.warnings()).collect();
    assert!(problems.is_empty(), "{problems:#?}");
    assert!(asserts.get("SELLO08").is_some());

    // un cambio después de sellar invalida el sello
    let mut altered = creator.clone();
    altered.comprobante_mut().set_attribute("Folio", "999");
    let asserts = altered.validate();
    assert!(asserts.has_errors());
    assert!(
        asserts
            .errors()
            .any(|assert| assert.code.starts_with("SELLO"))
    );
}

#[test]
fn sello_verifies_with_the_certificate() {
    let csd = csd();
    let creator = create_cfdi_with_discounts(&csd);
    let cfdi = Cfdi::from_xml(&creator.as_xml()).unwrap();
    assert_eq!(cfdi.version(), CfdiVersion::V40);

    let comprobante = cfdi.node();
    let certificado = Certificado::from_base64(comprobante.attr("Certificado")).unwrap();
    assert_eq!(
        comprobante.attr("NoCertificado"),
        certificado.no_certificado()
    );
    let cadena = CadenaOrigenBuilder::new()
        .build_for_document(cfdi.source())
        .unwrap();
    assert_eq!(cadena, creator.build_cadena_de_origen().unwrap());
    assert!(
        certificado
            .verify_base64(
                cadena.as_bytes(),
                comprobante.attr("Sello"),
                SignatureAlgorithm::Sha256
            )
            .unwrap()
    );
}

#[test]
fn put_certificado_writes_emisor_without_regimen_capital() {
    let csd = csd();
    let creator = CfdiCreator40::with_certificado(attrs! {}, csd.certificado());
    let emisor = creator.comprobante().emisor().unwrap();
    assert_eq!(emisor.attr("Rfc"), "EKU9003173C9");
    assert_eq!(emisor.attr("Nombre"), "ESCUELA KEMPER URGATE");
    assert_eq!(
        creator.comprobante().attr("NoCertificado"),
        "30001000000500003416"
    );

    let mut creator = CfdiCreator40::new(attrs! {});
    creator.put_certificado_with(csd.certificado(), false);
    assert!(creator.comprobante().emisor().is_none());
    assert!(creator.comprobante().has_attribute("Certificado"));
}

#[test]
fn add_sello_rejects_a_key_from_another_certificate() {
    let otro = Certificado::from_file(asset("certs/30001000000500003456.cer")).unwrap();
    let mut creator = CfdiCreator40::with_certificado(attrs! {}, &otro);
    let key = PrivateKey::from_file(asset("certs/EKU9003173C9.key"), "12345678a").unwrap();
    let error = creator.add_sello(&key).unwrap_err();
    assert!(matches!(
        error,
        Error::Creator(CreatorError::KeyMismatch { .. })
    ));
    assert!(!creator.comprobante().has_attribute("Sello"));
}

#[test]
fn move_sat_definitions_to_comprobante() {
    let mut creator = CfdiCreator40::new(attrs! {});
    creator
        .comprobante_mut()
        .add_complemento(cfdiutils::elements::leyendasfisc10::LeyendasFiscales::default());
    creator.move_sat_definitions_to_comprobante();
    let comprobante = creator.comprobante();
    assert_eq!(
        comprobante.attr("xmlns:leyendasFisc"),
        "http://www.sat.gob.mx/leyendasFiscales"
    );
    assert!(
        comprobante
            .attr("xsi:schemaLocation")
            .contains("leyendasFisc.xsd")
    );
    let leyendas = comprobante
        .search_node(&["cfdi:Complemento", "leyendasFisc:LeyendasFiscales"])
        .unwrap();
    assert!(!leyendas.has_attribute("xmlns:leyendasFisc"));
}

#[test]
fn jiff_dates_as_attributes() {
    // fecha y hora civil: se escribe tal cual, sin fracciones de segundo
    let fecha = jiff::civil::date(2024, 1, 13).at(9, 5, 1, 123_456_789);
    let creator = CfdiCreator40::new(attrs! {"Fecha" => fecha});
    assert_eq!(creator.comprobante().attr("Fecha"), "2024-01-13T09:05:01");

    // instante con zona horaria: se escribe la hora local de esa zona
    let instante: jiff::Timestamp = "2024-01-13T15:05:01Z".parse().unwrap();
    let en_cancun = instante.in_tz("America/Cancun").unwrap();
    let en_tijuana = instante.in_tz("America/Tijuana").unwrap();
    let creator = CfdiCreator40::new(attrs! {"Fecha" => &en_cancun});
    assert_eq!(creator.comprobante().attr("Fecha"), "2024-01-13T10:05:01");
    let creator = CfdiCreator40::new(attrs! {"Fecha" => en_tijuana});
    assert_eq!(creator.comprobante().attr("Fecha"), "2024-01-13T07:05:01");

    // fecha sola
    let creator = CfdiCreator40::new(attrs! {"FechaPago" => jiff::civil::date(2024, 2, 3)});
    assert_eq!(creator.comprobante().attr("FechaPago"), "2024-02-03");
}

fn create_retenciones(csd: &Credential) -> RetencionesCreator20 {
    let mut creator = RetencionesCreator20::with_certificado(
        attrs! {
            "FechaExp" => "2022-01-13T14:15:16",
            "CveRetenc" => "14",
            "LugarExpRetenc" => "45079",
        },
        csd.certificado(),
    );
    let retenciones = creator.retenciones_mut();
    retenciones.add_emisor(attrs! {"RegimenFiscalE" => "601"});
    retenciones
        .add_receptor(attrs! {"NacionalidadR" => "Nacional"})
        .add_nacional(attrs! {
            "RfcR" => "COSC8001137NA",
            "NomDenRazSocR" => "CARLOS CORTES SOTO",
            "DomicilioFiscalR" => "01000",
        });
    retenciones.add_periodo(attrs! {"MesIni" => "05", "MesFin" => "05", "Ejercicio" => "2021"});
    retenciones.add_totales(attrs! {
        "MontoTotOperacion" => "55578643",
        "MontoTotGrav" => "0",
        "MontoTotExent" => "55578643",
        "MontoTotRet" => "0",
    });
    creator.move_sat_definitions_to_retenciones();
    creator.add_sello(csd).unwrap();
    creator
}

#[test]
fn creates_and_seals_retenciones_20() {
    let csd = csd();
    let xml = create_retenciones(&csd).as_xml();
    let root = Node::from_xml(&xml).unwrap();
    assert_eq!(root.name(), "retenciones:Retenciones");
    assert_eq!(root.attr("Version"), "2.0");
    assert_eq!(
        root.search_attribute(&["retenciones:Emisor"], "NomDenRazSocE"),
        "ESCUELA KEMPER URGATE"
    );
    let cadena = CadenaOrigenBuilder::new().build_for_document(&xml).unwrap();
    assert_eq!(
        cadena,
        "||2.0|30001000000500003416|2022-01-13T14:15:16|45079|14|EKU9003173C9|ESCUELA KEMPER URGATE\
         |601|Nacional|COSC8001137NA|CARLOS CORTES SOTO|01000|05|05|2021|55578643|0|55578643|0||"
    );
    assert!(
        csd.verify_base64(
            cadena.as_bytes(),
            root.attr("Sello"),
            SignatureAlgorithm::Sha256
        )
        .unwrap()
    );
}

#[cfg(feature = "xsd")]
#[test]
fn created_documents_are_valid_against_xsd() {
    use cfdiutils::resolver::XmlResolver;
    use cfdiutils::xsd::SchemaValidator;

    let Ok(resources) = std::env::var("CFDIUTILS_TEST_SAT_RESOURCES") else {
        eprintln!("CFDIUTILS_TEST_SAT_RESOURCES no está definida; se omite la validación XSD");
        return;
    };
    let csd = csd();
    let mut schema_validator = SchemaValidator::new(XmlResolver::offline(&resources));
    // validación completa del CFDI con el esquema
    let validator = cfdiutils::validate::CfdiValidator40::created()
        .with_resolver(XmlResolver::offline(&resources));
    let asserts = create_cfdi_with_discounts(&csd).validate_with(&validator);
    let problems: Vec<_> = asserts.errors().chain(asserts.warnings()).collect();
    assert!(problems.is_empty(), "{problems:#?}");

    for xml in [
        create_cfdi_with_discounts(&csd).as_xml(),
        create_retenciones(&csd).as_xml(),
    ] {
        let diagnostics = schema_validator.validate(&xml).unwrap();
        assert!(diagnostics.is_empty(), "{diagnostics:#?}");
    }
}

#[test]
fn from_xml_continues_an_existing_document() {
    let csd = csd();
    let original = create_cfdi_with_discounts(&csd);
    let mut creator = CfdiCreator40::from_xml(&original.as_xml()).unwrap();
    creator.put_certificado(csd.certificado());
    creator.add_sello(&csd).unwrap();
    assert_eq!(
        creator.comprobante().attr("Sello"),
        original.comprobante().attr("Sello")
    );

    let cfdi33 = std::fs::read_to_string(asset("cfdi33-real.xml")).unwrap();
    assert!(CfdiCreator40::from_xml(&cfdi33).is_err());

    let retenciones = create_retenciones(&csd).as_xml();
    let creator = RetencionesCreator20::from_xml(&retenciones).unwrap();
    assert_eq!(creator.retenciones().attr("Version"), "2.0");
    assert!(RetencionesCreator20::from_xml(&cfdi33).is_err());
}
