//! Pruebas de validación contra los esquemas del SAT.

#![cfg(feature = "xsd")]

use std::fs;

use cfdiutils::resolver::XmlResolver;
use cfdiutils::xsd::{SchemaValidator, XsdError};

const CFDI40: &str = include_str!("assets/cfdi40-valid.xml");
const CFDI33: &str = include_str!("assets/cfdi33-valid.xml");
const PAGO20: &str = include_str!("assets/created-cfdi40-pago20-valid.xml");

#[test]
fn valida_cfdi_y_complementos_con_el_espejo_del_sat() {
    let Some(resources) = std::env::var_os("CFDIUTILS_TEST_SAT_RESOURCES") else {
        eprintln!(
            "Omitida la prueba con el espejo del SAT. Configura CFDIUTILS_TEST_SAT_RESOURCES."
        );
        return;
    };
    let mut validator = SchemaValidator::new(XmlResolver::offline(resources));

    for (file, xml) in [
        ("cfdi40-valid.xml", CFDI40),
        ("cfdi33-valid.xml", CFDI33),
        ("created-cfdi40-pago20-valid.xml", PAGO20),
    ] {
        let diagnostics = validator
            .validate(xml)
            .unwrap_or_else(|error| panic!("{file}: {error}"));
        assert!(diagnostics.is_empty(), "{file}: {diagnostics:?}");
        if xml == PAGO20 {
            continue;
        }

        let input = xml.replacen(r#"Moneda="MXN""#, r#"Moneda="ZZZ""#, 1);
        assert_ne!(xml, input);
        let currency_line = line_containing(&input, r#"Moneda="ZZZ""#);
        let diagnostics = validator.validate(&input).unwrap();
        assert!(
            diagnostics.iter().any(|diagnostic| {
                diagnostic.line == currency_line && diagnostic.message.contains("ZZZ")
            }),
            "{file}: {diagnostics:?}",
        );

        // El esquema del timbre se declara en su propio elemento.
        let stamp = xml.find("<tfd:TimbreFiscalDigital").unwrap();
        let attribute = r#"UUID=""#;
        let uuid_start = stamp + xml[stamp..].find(attribute).unwrap() + attribute.len();
        let mut input = xml.to_owned();
        input.replace_range(uuid_start..uuid_start + 1, "Z");
        let stamp_line = line_containing(&input, r#"UUID="Z"#);
        let diagnostics = validator.validate(&input).unwrap();
        assert!(
            diagnostics.iter().any(|diagnostic| {
                diagnostic.line == stamp_line
                    && diagnostic.message.contains("UUID")
                    && diagnostic.message.contains("pattern")
            }),
            "{file}: {diagnostics:?}",
        );
    }
}

fn line_containing(xml: &str, value: &str) -> u32 {
    u32::try_from(xml.lines().position(|line| line.contains(value)).unwrap() + 1).unwrap()
}

#[test]
fn informa_xml_mal_formado_y_ubicaciones_incompletas() {
    let dir = tempfile::tempdir().unwrap();
    let mut validator = SchemaValidator::new(XmlResolver::offline(dir.path()));
    let diagnostics = validator.validate("<a>\n  <b>\n</a>").unwrap();
    assert!(diagnostics.iter().any(|diagnostic| diagnostic.line == 3));
    assert!(matches!(
        validator.validate("<a/>"),
        Err(XsdError::MissingSchemaLocation)
    ));
    let incomplete = r#"<a xmlns:inst="http://www.w3.org/2001/XMLSchema-instance">
        <b inst:schemaLocation="urn:solo-el-namespace"/>
    </a>"#;
    assert!(matches!(
        validator.validate(incomplete),
        Err(XsdError::InvalidSchemaLocation(2))
    ));
}

#[test]
fn carga_y_verifica_el_namespace_de_cada_esquema() {
    let dir = tempfile::tempdir().unwrap();
    let cache = dir.path().join("esquemas del SAT # México");
    let schemas = cache.join("www.sat.gob.mx");
    fs::create_dir_all(&schemas).unwrap();
    fs::write(
        schemas.join("prueba.xsd"),
        r#"<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema" targetNamespace="urn:correcto">
            <xs:element name="prueba" type="xs:int"/>
        </xs:schema>"#,
    )
    .unwrap();
    let mut validator = SchemaValidator::new(XmlResolver::offline(cache));
    let example = r#"<prueba xmlns="urn:correcto" xmlns:i="http://www.w3.org/2001/XMLSchema-instance"
        i:schemaLocation="urn:correcto https://www.sat.gob.mx/prueba.xsd">4</prueba>"#;
    assert!(validator.validate(example).unwrap().is_empty());

    let wrong_namespace = example.replace(
        "i:schemaLocation=\"urn:correcto",
        "i:schemaLocation=\"urn:incorrecto",
    );
    assert!(matches!(
        validator.validate(&wrong_namespace),
        Err(XsdError::SchemaCompilation(_))
    ));
}
