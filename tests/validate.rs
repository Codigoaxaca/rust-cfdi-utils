//! Pruebas de la validación de CFDI 4.0, con y sin resolvedor.

use std::fs;

use cfdiutils::cadena_origen::CadenaOrigenBuilder;
use cfdiutils::certificado::SatCertificateNumber;
use cfdiutils::nodes::Node;
use cfdiutils::resolver::XmlResolver;
use cfdiutils::validate::*;
use cfdiutils::{Cfdi, CfdiVersion};
use chrono::{TimeDelta, Utc};

const REAL: &str = include_str!("assets/cfdi40-real.xml");
const VALID: &str = include_str!("assets/cfdi40-valid.xml");
const DISCOUNTS: &str = include_str!("assets/created-with-discounts-40.xml");
const PAYMENTS: &str = include_str!("assets/created-cfdi40-pago20-valid.xml");

fn assert_status(asserts: &Asserts, code: &str, expected: Status) {
    let item = asserts
        .get(code)
        .unwrap_or_else(|| panic!("Falta {code}\n{asserts}"));
    assert_eq!(item.status, expected, "{item}");
}

fn evaluate(validator: impl Validator, xml: &str) -> Asserts {
    let node = Node::from_xml(xml).unwrap();
    let builder = CadenaOrigenBuilder::new();
    let options = ValidationOptions::default();
    let mut asserts = Asserts::new();
    validator.validate(
        &node,
        &mut asserts,
        &ValidationContext::new(xml, &builder, &options),
    );
    asserts
}

fn store_sat_cert(cache: &std::path::Path, number: &str, bytes: &[u8]) {
    let url = SatCertificateNumber::new(number).unwrap().remote_url();
    let path = cache.join(url.strip_prefix("https://").unwrap());
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

fn offline_cert_resolver(cache: &std::path::Path) -> XmlResolver {
    store_sat_cert(
        cache,
        "00001000000708361114",
        include_bytes!("assets/certs/00001000000708361114.cer"),
    );
    store_sat_cert(
        cache,
        "30001000000500003456",
        include_bytes!("assets/certs/30001000000500003456.cer"),
    );
    XmlResolver::offline(cache)
}

#[test]
fn valida_recibidos_con_y_sin_certificado_sat() {
    let cache = tempfile::tempdir().unwrap();
    let verifier = CfdiValidator40::new().with_resolver(offline_cert_resolver(cache.path()));
    for xml in [REAL, VALID] {
        let cfdi = Cfdi::from_xml(xml).unwrap();
        let offline = CfdiValidator40::new().validate(&cfdi);
        assert_status(&offline, "TFDSELLO01", Status::None);
        let results = verifier.validate(&cfdi);
        assert!(!results.has_errors(), "{results}");
        for code in [
            "SELLO08",
            "TFDVERSION01",
            "TFDSELLO01",
            "SUMAS01",
            "SUMAS03",
        ] {
            assert_status(&results, code, Status::Ok);
        }
    }
}

#[test]
fn detecta_importe_y_timbre_alterados() {
    let cache = tempfile::tempdir().unwrap();
    let validator = CfdiValidator40::new().with_resolver(offline_cert_resolver(cache.path()));
    let result = validator
        .validate_xml(&REAL.replace("Importe=\"8.620690\"", "Importe=\"9.620690\""))
        .unwrap();
    for code in ["SELLO08", "SUMAS01", "SUMAS03"] {
        assert_status(&result, code, Status::Error);
    }
    assert_status(&result, "TFDSELLO01", Status::Ok);
    let result = validator
        .validate_xml(&REAL.replace("C2832671-", "D2832671-"))
        .unwrap();
    assert_status(&result, "TFDSELLO01", Status::Error);
    assert_status(&result, "SELLO08", Status::Ok);
    let wrong_sello = REAL.replace("SelloCFD=\"W", "SelloCFD=\"X");
    assert_status(
        &CfdiValidator40::new().validate_xml(&wrong_sello).unwrap(),
        "TFDSELLO01",
        Status::Error,
    );
    let wrong_number = REAL.replace(
        "NoCertificadoSAT=\"00001000000708361114\"",
        "NoCertificadoSAT=\"123\"",
    );
    assert_status(
        &CfdiValidator40::new().validate_xml(&wrong_number).unwrap(),
        "TFDSELLO01",
        Status::Error,
    );
}

#[test]
fn distingue_certificado_ausente_de_descarga_fallida() {
    use cfdiutils::resolver::{Downloader, ResolverError};

    struct FallaDescarga;
    impl Downloader for FallaDescarga {
        fn download(&self, url: &str) -> Result<Vec<u8>, ResolverError> {
            Err(ResolverError::Download {
                url: url.to_owned(),
                message: "Fallo de transporte de prueba".to_owned(),
            })
        }
    }

    let cache = tempfile::tempdir().unwrap();
    let resolver = XmlResolver::offline(cache.path());
    let result = CfdiValidator40::new()
        .with_resolver(resolver)
        .validate_xml(REAL)
        .unwrap();
    assert_status(&result, "TFDSELLO01", Status::None);
    assert_status(&result, "XSD01", Status::None);
    let resolver = XmlResolver::offline(cache.path()).with_downloader(FallaDescarga);
    let result = CfdiValidator40::new()
        .with_resolver(resolver)
        .validate_xml(REAL)
        .unwrap();
    assert_status(&result, "TFDSELLO01", Status::Warning);
    assert_status(&result, "SELLO08", Status::Ok);
    assert!(!result.must_stop());
}

#[test]
fn comprueba_la_version_y_el_namespace_del_timbre() {
    let cache = tempfile::tempdir().unwrap();
    let validator = CfdiValidator40::new().with_resolver(offline_cert_resolver(cache.path()));
    let alternative_prefix = REAL
        .replace("xmlns:tfd", "xmlns:stamp")
        .replace("tfd:TimbreFiscalDigital", "stamp:TimbreFiscalDigital");
    assert_status(
        &validator.validate_xml(&alternative_prefix).unwrap(),
        "TFDSELLO01",
        Status::Ok,
    );
    let wrong_version = REAL.replace("Version=\"1.1\"", "Version=\"1.0\"");
    let result = validator.validate_xml(&wrong_version).unwrap();
    assert_status(&result, "TFDVERSION01", Status::Error);
    assert_status(&result, "TFDSELLO01", Status::None);
    let wrong_namespace = REAL.replace(
        "xmlns:tfd=\"http://www.sat.gob.mx/TimbreFiscalDigital\"",
        "xmlns:tfd=\"urn:otro\"",
    );
    assert_status(
        &CfdiValidator40::new()
            .validate_xml(&wrong_namespace)
            .unwrap(),
        "TFDVERSION01",
        Status::None,
    );
}

#[test]
fn valida_creados_sellados_sin_pedir_timbre() {
    let validator = CfdiValidator40::created();
    for xml in [DISCOUNTS, PAYMENTS] {
        let results = validator.validate_xml(xml).unwrap();
        assert!(!results.has_errors(), "{results}");
        for code in [
            "XML01", "XML02", "XML03", "SELLO01", "SELLO02", "SELLO03", "SELLO04", "SELLO05",
            "SELLO06", "SELLO07", "SELLO08",
        ] {
            assert_status(&results, code, Status::Ok);
        }
        assert!(results.get("TFDVERSION01").is_none());
        assert!(results.get("TFDSELLO01").is_none());
    }
    let result = CfdiValidator40::new().validate_xml(DISCOUNTS).unwrap();
    assert_status(&result, "TFDVERSION01", Status::None);
    assert_status(&result, "TFDSELLO01", Status::None);
}

#[test]
fn comprueba_definicion_del_xml_y_detiene_la_secuencia() {
    let validator = CfdiValidator40::new();
    for (xml, code) in [
        (
            VALID.replace("http://www.sat.gob.mx/cfd/4", "urn:otro"),
            "XML01",
        ),
        (VALID.replace("cfdi:Comprobante", "cfdi:Cfdi"), "XML02"),
        (VALID.replace("Version=\"4.0\"", "version=\"4.0\""), "XML03"),
        (VALID.replace("Version=\"4.0\"", "Version=\"3.3\""), "XML03"),
    ] {
        let result = validator.validate_xml(&xml).unwrap();
        assert_status(&result, code, Status::Error);
        assert!(result.must_stop());
        assert!(result.get("SELLO01").is_none());
    }
    for xml in ["<cfdi:Comprobante", "<1ab/>", "<ab 2cd=\"x\"/>"] {
        assert!(validator.validate_xml(xml).is_err(), "{xml}");
    }
}

#[test]
fn comprueba_identidad_vigencia_y_formato_del_sello() {
    for (original, replacement, code) in [
        ("Certificado=\"MIIF", "Certificado=\"?MIIF", "SELLO01"),
        ("NoCertificado=\"3000", "NoCertificado=\"4000", "SELLO02"),
        ("Rfc=\"EKU9003173C9", "Rfc=\"AAA010101AAA", "SELLO03"),
        (
            "Nombre=\"ESCUELA KEMPER URGATE\"",
            "Nombre=\"ESCUELA KEMPER URGATE SA DE CV\"",
            "SELLO04",
        ),
        ("Fecha=\"2023-06-18", "Fecha=\"2022-06-18", "SELLO05"),
        ("Fecha=\"2023-06-18", "Fecha=\"2028-06-18", "SELLO06"),
        ("Sello=\"D+wq", "Sello=\"?D+wq", "SELLO07"),
    ] {
        let result = evaluate(
            SelloDigitalCertificado,
            &DISCOUNTS.replace(original, replacement),
        );
        assert_status(&result, code, Status::Error);
    }
    // Se conserva la exención de identidad del emisor del complemento Registro Fiscal.
    let source = DISCOUNTS.replace("</cfdi:Comprobante>", r#"<cfdi:Complemento>
        <registrofiscal:CFDIRegistroFiscal xmlns:registrofiscal="http://www.sat.gob.mx/registrofiscal"/>
        <tfd:TimbreFiscalDigital xmlns:tfd="http://www.sat.gob.mx/TimbreFiscalDigital"
            NoCertificadoSAT="30001000000500003416"/>
    </cfdi:Complemento></cfdi:Comprobante>"#);
    let result = evaluate(SelloDigitalCertificado, &source);
    assert_status(&result, "SELLO03", Status::None);
    assert_status(&result, "SELLO04", Status::None);
}

#[test]
fn valida_fecha_calendario_y_tolerancia() {
    let verifier = CfdiValidator40::new().with_options(ValidationOptions {
        reference_time: Some(
            "2025-01-24T16:10:00Z"
                .parse::<chrono::DateTime<Utc>>()
                .unwrap(),
        ),
        date_tolerance: TimeDelta::seconds(41),
        ..ValidationOptions::default()
    });
    assert_status(&verifier.validate_xml(REAL).unwrap(), "FECHA02", Status::Ok);
    let later = REAL.replace(
        "Fecha=\"2025-01-24T10:10:41\"",
        "Fecha=\"2025-01-24T10:10:42\"",
    );
    assert_status(
        &verifier.validate_xml(&later).unwrap(),
        "FECHA02",
        Status::Error,
    );
    let invalid = REAL.replace("2025-01-24T10:10:41", "2025-02-30T10:10:41");
    let result = evaluate(FechaComprobante, &invalid);
    assert_status(&result, "FECHA01", Status::Error);
    assert_status(&result, "FECHA02", Status::None);
}

#[test]
fn comprueba_reglas_estandar_adaptadas() {
    let verifier = CfdiValidator40::new();
    for (original, replacement, code) in [
        ("TipoCambio=\"1\"", "TipoCambio=\"1.01\"", "TIPOCAMBIO02"),
        ("Moneda=\"MXN\"", "Moneda=\"XXX\"", "TIPOCAMBIO03"),
        ("TipoCambio=\"18.9008\"", "TipoCambio=\"0\"", "TIPOCAMBIO04"),
        ("MetodoPago=\"PUE\"", "MetodoPago=\"PPD\"", "CFDI40105"),
        ("FormaPago=\"04\"", "FormaPago=\"29\"", "TIPOCOMP03"),
        ("SubTotal=\"862.07\"", "SubTotal=\"862.070\"", "MONDEC01"),
        ("Total=\"1000.00\"", "Total=\"1E3\"", "TOTAL01"),
        ("Exportacion=\"01\"", "Exportacion=\"02\"", "CFDI40122"),
        ("RegimenFiscal=\"601\"", "RegimenFiscal=\"605\"", "REGFIS01"),
        ("ObjetoImp=\"02\"", "ObjetoImp=\"01\"", "CFDI40172"),
        (
            "<cfdi:Impuestos TotalImpuestosTrasladados=\"137.93\">",
            "<cfdi:Impuestos>",
            "COMPIMPUESTOSC02",
        ),
        ("Traslado Base=\"862.07\"", "Traslado", "CFDI40213"),
    ] {
        let mut xml = if original.contains("18.9008") {
            DISCOUNTS
        } else {
            REAL
        }
        .replacen(original, replacement, 1);
        if code == "TIPOCOMP03" {
            xml = xml.replace("TipoDeComprobante=\"I\"", "TipoDeComprobante=\"N\"");
        }
        assert_status(&verifier.validate_xml(&xml).unwrap(), code, Status::Error);
    }
    let xml = DISCOUNTS.replace(
        "Descuento=\"500\" ObjetoImp",
        "Descuento=\"2000.001\" ObjetoImp",
    );
    let result = verifier.validate_xml(&xml).unwrap();
    for code in ["CONCEPDESC01", "CFDI40168", "SUMAS02"] {
        assert_status(&result, code, Status::Error);
    }
    let xml = DISCOUNTS.replace("Descuento=\"500.00\"", "Descuento=\"3301.00\"");
    assert_status(
        &verifier.validate_xml(&xml).unwrap(),
        "DESCUENTO01",
        Status::Error,
    );
}

#[test]
fn comprueba_publico_en_general_y_rfc_extranjero() {
    let validator = CfdiValidator40::new();
    let global = REAL
        .replace(
            "<cfdi:Emisor",
            "<cfdi:InformacionGlobal Periodicidad=\"04\" Meses=\"01\" Año=\"2025\"/><cfdi:Emisor",
        )
        .replace("COSC8001137NA", "XAXX010101000")
        .replace("CARLOS CORTES SOTO", "PUBLICO EN GENERAL");
    let result = validator.validate_xml(&global).unwrap();
    assert_status(&result, "CFDI40130", Status::Ok);
    assert_status(&result, "CFDI40149", Status::Error);
    assert_status(&result, "CFDI40159", Status::Error);
    let global = global.replace("52176", "11529").replace(
        "RegimenFiscalReceptor=\"612\"",
        "RegimenFiscalReceptor=\"616\"",
    );
    let result = validator.validate_xml(&global).unwrap();
    for code in ["CFDI40149", "CFDI40159", "CFDI40134", "CFDI40136"] {
        assert_status(&result, code, Status::Ok);
    }
    let xml = REAL
        .replace("COSC8001137NA", "XEXX010101000")
        .replace("UsoCFDI=\"G03\"", "UsoCFDI=\"S01\" NumRegIdTrib=\"123\"");
    assert_status(
        &validator.validate_xml(&xml).unwrap(),
        "RESFISC03",
        Status::Error,
    );
    let xml = xml.replace(
        "NumRegIdTrib=\"123\"",
        "NumRegIdTrib=\"123\" ResidenciaFiscal=\"USA\"",
    );
    assert_status(
        &validator.validate_xml(&xml).unwrap(),
        "RESFISC03",
        Status::Ok,
    );
    assert_status(
        &validator
            .validate_xml(&xml.replace("XEXX010101000", "XAXX010101000"))
            .unwrap(),
        "RESFISC01",
        Status::Error,
    );
}

#[test]
fn comprueba_objeto_y_atributos_condicionales_de_impuestos() {
    let traslado = r#"<cfdi:Traslado Impuesto="002" TipoFactor="Tasa" Base="1.00" TasaOCuota="0.16" Importe="0.16"/>"#;
    let retencion = r#"<cfdi:Retencion Impuesto="001" TipoFactor="Tasa" Base="1.00" TasaOCuota="0.10" Importe="0.10"/>"#;
    let taxes = format!(
        "<cfdi:Impuestos><cfdi:Traslados>{traslado}</cfdi:Traslados>\
        <cfdi:Retenciones>{retencion}</cfdi:Retenciones></cfdi:Impuestos>"
    );
    for (object, impuestos, code) in [
        ("02", String::new(), "CFDI40171"),
        ("02", "<cfdi:Impuestos/>".to_owned(), "CONCEPIMPC01"),
        (
            "02",
            taxes.replacen(r#"Base="1.00""#, r#"Base="0""#, 1),
            "CONCEPIMPC02",
        ),
        (
            "02",
            taxes.replacen(r#"TipoFactor="Tasa""#, r#"TipoFactor="Exento""#, 1),
            "CONCEPIMPC03",
        ),
        (
            "02",
            taxes.replace(r#" TasaOCuota="0.16""#, ""),
            "CONCEPIMPC04",
        ),
        (
            "02",
            taxes.replace(
                retencion,
                &retencion.replace(r#"Base="1.00""#, r#"Base="0""#),
            ),
            "CONCEPIMPC05",
        ),
        (
            "02",
            taxes.replace(retencion, &retencion.replace("Tasa", "Exento")),
            "CONCEPIMPC06",
        ),
        ("06", taxes.clone(), "CFDI140226"),
        ("07", taxes.clone(), "CFDI140227"),
    ] {
        let xml = format!(
            r#"<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4">
            <cfdi:Conceptos><cfdi:Concepto ObjetoImp="{object}">{impuestos}</cfdi:Concepto></cfdi:Conceptos>
        </cfdi:Comprobante>"#
        );
        assert_status(&evaluate(ConceptoImpuestos, &xml), code, Status::Error);
    }
}

#[test]
fn concilia_traslados_exentos_gravados_y_retenciones() {
    let xml = r#"<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4" Moneda="MXN" TipoDeComprobante="I" SubTotal="100.00" Total="100.14">
        <cfdi:Conceptos>
            <cfdi:Concepto Importe="100.00" ObjetoImp="02">
                <cfdi:Impuestos>
                    <cfdi:Traslados>
                        <cfdi:Traslado Impuesto="002" TipoFactor="Exento" Base="99.00"/>
                        <cfdi:Traslado Impuesto="002" TipoFactor="Tasa" Base="0.50" TasaOCuota="0.16" Importe="0.08"/>
                        <cfdi:Traslado Impuesto="002" TipoFactor="Tasa" Base="0.50" TasaOCuota="0.160000" Importe="0.08"/>
                    </cfdi:Traslados>
                    <cfdi:Retenciones>
                        <cfdi:Retencion Impuesto="001" TipoFactor="Tasa" Base="1.00" TasaOCuota="0.02" Importe="0.02"/>
                    </cfdi:Retenciones>
                </cfdi:Impuestos>
            </cfdi:Concepto>
        </cfdi:Conceptos>
        <cfdi:Impuestos TotalImpuestosTrasladados="0.16" TotalImpuestosRetenidos="0.02">
            <cfdi:Retenciones><cfdi:Retencion Impuesto="001" Importe="0.02"/></cfdi:Retenciones>
            <cfdi:Traslados>
                <cfdi:Traslado Impuesto="002" TipoFactor="Exento" Base="99.00"/>
                <cfdi:Traslado Impuesto="002" TipoFactor="Tasa" Base="1.00" TasaOCuota="0.160000" Importe="0.16"/>
            </cfdi:Traslados>
        </cfdi:Impuestos>
    </cfdi:Comprobante>"#;
    let result = evaluate(SumasConceptosComprobanteImpuestos, xml);
    assert!(!result.has_errors(), "{result}");
    let extra_discount = xml.replace("SubTotal=", "Descuento=\"0\" SubTotal=");
    assert_status(
        &evaluate(SumasConceptosComprobanteImpuestos, &extra_discount),
        "SUMAS02",
        Status::Error,
    );
    let mismatches = xml
        .replace(
            "Base=\"1.00\" TasaOCuota=\"0.160000\"",
            "Base=\"2.00\" TasaOCuota=\"0.160000\"",
        )
        .replace(
            "Impuesto=\"001\" Importe=\"0.02\"/>",
            "Impuesto=\"001\" Importe=\"0.03\"/>",
        );
    let result = evaluate(SumasConceptosComprobanteImpuestos, &mismatches);
    for code in ["SUMAS06", "SUMAS06:001", "SUMAS10", "SUMAS10:001"] {
        assert_status(&result, code, Status::Error);
    }
    let malformed = xml.replace(
        "Importe=\"100.00\"",
        "Importe=\"99999999999999999999999999999\"",
    );
    assert_status(
        &evaluate(SumasConceptosComprobanteImpuestos, &malformed),
        "SUMAS01",
        Status::Error,
    );
    let only_exempt = r#"<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4" Moneda="MXN">
        <cfdi:Impuestos><cfdi:Traslados>
            <cfdi:Traslado Impuesto="002" TipoFactor="Exento" Base="99.00"/>
        </cfdi:Traslados></cfdi:Impuestos></cfdi:Comprobante>"#;
    let result = evaluate(ComprobanteImpuestos, only_exempt);
    assert!(!result.has_errors(), "{result}");
    assert_status(
        &evaluate(
            ComprobanteImpuestos,
            &only_exempt.replace("Base=\"99.00\"", "Base=\"99.00\" Importe=\"0\""),
        ),
        "CFDI40213",
        Status::Error,
    );
}

#[test]
fn valida_montos_y_totales_de_pagos() {
    let validator = CfdiValidator40::created();
    let result = validator.validate_xml(PAYMENTS).unwrap();
    for code in [
        "CRP20204", "CRP20205", "CRP20211", "CRP20217", "CRP20238", "CRP20244",
    ] {
        assert_status(&result, code, Status::Ok);
    }
    let altered = PAYMENTS
        .replace("Monto=\"15000.00\"", "Monto=\"14999.00\"")
        .replace(
            "TotalTrasladosBaseIVA16=\"12931.04\"",
            "TotalTrasladosBaseIVA16=\"12931.03\"",
        );
    let result = validator.validate_xml(&altered).unwrap();
    for code in ["SELLO08", "CRP20204", "CRP20211", "CRP20217"] {
        assert_status(&result, code, Status::Error);
    }
    let converted = PAYMENTS.replace(
        "MonedaDR=\"MXN\" EquivalenciaDR=\"1\"",
        "MonedaDR=\"USD\" EquivalenciaDR=\"0.4999999999\"",
    );
    assert_status(
        &validator.validate_xml(&converted).unwrap(),
        "PAGOS20MONTO01",
        Status::Warning,
    );
}

#[test]
fn multivalidador_omite_versiones_y_respeta_must_stop() {
    struct Stop;
    impl Validator for Stop {
        fn validate(&self, _: &Node, asserts: &mut Asserts, _: &ValidationContext<'_>) {
            asserts.put_status("DETENER", Status::Error, None);
            asserts.set_must_stop(true);
        }
    }
    let mut multi = MultiValidator::new(CfdiVersion::V40);
    multi.add(Stop).add(ComprobanteTotal);
    let result = evaluate(multi, VALID);
    assert!(result.must_stop());
    assert_status(&result, "DETENER", Status::Error);
    assert!(result.get("TOTAL01").is_none());

    let mut multi = MultiValidator::new(CfdiVersion::V33);
    multi.add(Stop);
    assert!(evaluate(multi, VALID).is_empty());
}

#[cfg(feature = "xsd")]
#[test]
fn xsd_con_espejo_y_certificado_sat_local() {
    use cfdiutils::resolver::{Downloader, ResolverError};
    use std::path::PathBuf;

    struct Mirror(PathBuf);
    impl Downloader for Mirror {
        fn download(&self, location: &str) -> Result<Vec<u8>, ResolverError> {
            let url = url::Url::parse(location).unwrap();
            let path = self
                .0
                .join(url.host_str().unwrap())
                .join(url.path().trim_start_matches('/'));
            fs::read(path).map_err(|e| ResolverError::Download {
                url: location.to_owned(),
                message: e.to_string(),
            })
        }
    }

    let Some(resources) = std::env::var_os("CFDIUTILS_TEST_SAT_RESOURCES") else {
        return;
    };
    let cache = tempfile::tempdir().unwrap();
    let resolver = offline_cert_resolver(cache.path()).with_downloader(Mirror(resources.into()));
    let validator = CfdiValidator40::new().with_resolver(resolver);
    for xml in [REAL, VALID, DISCOUNTS, PAYMENTS] {
        let result = validator.validate_xml(xml).unwrap();
        assert_status(&result, "XSD01", Status::Ok);
        assert_status(&result, "SELLO08", Status::Ok);
    }
    let invalid = REAL.replace("Moneda=\"MXN\"", "Moneda=\"ZZZ\"");
    let result = validator.validate_xml(&invalid).unwrap();
    assert_status(&result, "XSD01", Status::Error);
    assert!(result.must_stop());
    assert!(result.get("SELLO08").is_none());
}

#[cfg(feature = "http")]
#[test]
#[ignore = "descarga un certificado desde el repositorio público del SAT"]
fn descarga_certificado_para_verificar_timbre_real() {
    let validator = CfdiValidator40::new()
        .with_resolver(XmlResolver::without_cache())
        .with_options(ValidationOptions {
            check_schema: false,
            ..ValidationOptions::default()
        });
    let result = validator.validate_xml(REAL).unwrap();
    assert_status(&result, "TFDSELLO01", Status::Ok);
}
