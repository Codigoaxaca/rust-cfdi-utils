//! Pruebas de seguridad: lectura de archivos mediante XSLT o entidades externas, XML
//! malicioso (anidamiento profundo), inyección de XML y descargas fuera del SAT.

use std::fs;

use cfdiutils::Cfdi;
use cfdiutils::cadena_origen::{
    CadenaOrigenBuilder, CadenaOrigenError, CfdiDefaultLocations, DirectoryXsltSource,
};
use cfdiutils::cleaner::Cleaner;
use cfdiutils::nodes::{MAX_XML_DEPTH, Node, XmlWriterOptions};
use cfdiutils::resolver::{ResolverError, XmlResolver};
use cfdiutils::validate::CfdiValidator40;

const CFDI40: &str =
    r#"<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4" Version="4.0" Total="1"/>"#;
const SECRETO: &str = "CONTENIDO-SECRETO-NO-DEBE-APARECER";

/// Estructura de prueba: `raiz/` es la fuente XSLT y `secreto.txt` está fuera de ella.
fn directorio_con_secreto() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("secreto.txt"), SECRETO).unwrap();
    let raiz = dir.path().join("raiz");
    fs::create_dir_all(raiz.join("www.sat.gob.mx/estilos")).unwrap();
    (dir, raiz)
}

fn hoja(cuerpo: &str) -> String {
    format!(
        r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">{cuerpo}</xsl:stylesheet>"#
    )
}

#[test]
fn xslt_no_admite_ubicaciones_fuera_de_la_fuente() {
    let builder = CadenaOrigenBuilder::new();
    let secreto = std::env::temp_dir().join("cfdiutils-secreto.txt");
    for ubicacion in [
        "file:///etc/passwd".to_owned(),
        format!("file://{}", secreto.display()),
        "/etc/passwd".to_owned(),
        "../../etc/passwd".to_owned(),
        "http://www.sat.gob.mx/../../../etc/passwd".to_owned(),
        r"C:\Windows\win.ini".to_owned(),
        "ftp://www.sat.gob.mx/a.xslt".to_owned(),
    ] {
        let resultado = builder.build(CFDI40, &ubicacion);
        assert!(
            matches!(
                resultado,
                Err(CadenaOrigenError::InvalidLocation(_) | CadenaOrigenError::MissingStylesheet(_))
            ),
            "{ubicacion}: {resultado:?}"
        );
    }
}

#[test]
fn xsl_include_no_sale_del_directorio_de_hojas() {
    let (_dir, raiz) = directorio_con_secreto();
    let hrefs = [
        "../../../secreto.txt",
        "../../secreto.txt",
        "/../secreto.txt",
        "file:///etc/passwd",
        "//../secreto.txt",
    ];
    for href in hrefs {
        fs::write(
            raiz.join("www.sat.gob.mx/estilos/principal.xslt"),
            hoja(&format!(r#"<xsl:include href="{href}"/>"#)),
        )
        .unwrap();
        let builder = CadenaOrigenBuilder::with_source(DirectoryXsltSource::new(&raiz));
        let resultado = builder.build(CFDI40, "http://www.sat.gob.mx/estilos/principal.xslt");
        assert!(
            matches!(
                resultado,
                Err(CadenaOrigenError::InvalidLocation(_) | CadenaOrigenError::MissingStylesheet(_))
            ),
            "{href}: {resultado:?}"
        );
    }
}

#[test]
fn xslt_no_tiene_funciones_para_leer_archivos() {
    let (_dir, raiz) = directorio_con_secreto();
    let intentos = [
        r#"<xsl:template match="/"><xsl:value-of select="document('../../secreto.txt')"/></xsl:template>"#,
        r#"<xsl:template match="/"><xsl:value-of select="unparsed-text('file:///etc/passwd')"/></xsl:template>"#,
        r#"<xsl:template match="/"><xsl:value-of select="system-property('xsl:vendor')"/></xsl:template>"#,
        r#"<xsl:import href="../../secreto.txt"/>"#,
        r#"<xsl:template match="/"><xsl:copy-of select="document('file:///etc/passwd')"/></xsl:template>"#,
    ];
    for intento in intentos {
        fs::write(
            raiz.join("www.sat.gob.mx/estilos/principal.xslt"),
            hoja(intento),
        )
        .unwrap();
        let builder = CadenaOrigenBuilder::with_source(DirectoryXsltSource::new(&raiz));
        let resultado = builder.build(CFDI40, "http://www.sat.gob.mx/estilos/principal.xslt");
        assert!(
            matches!(resultado, Err(CadenaOrigenError::UnsupportedStylesheet(..))),
            "{intento}: {resultado:?}"
        );
    }
}

#[test]
fn las_entidades_externas_no_se_resuelven() {
    let (dir, _raiz) = directorio_con_secreto();
    let ruta = dir.path().join("secreto.txt");
    let xml = format!(
        r#"<?xml version="1.0"?>
<!DOCTYPE cfdi:Comprobante [<!ENTITY xxe SYSTEM "file://{}">]>
<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4" Version="4.0" Total="1">
  <cfdi:Emisor Nombre="&xxe;"/>
</cfdi:Comprobante>"#,
        ruta.display()
    );

    // lector de nodos: la entidad no se declara, así que el documento se rechaza
    let error = Node::from_xml(&xml).unwrap_err().to_string();
    assert!(!error.contains(SECRETO), "{error}");
    assert!(Cfdi::from_xml(&xml).is_err());
    assert!(Cleaner::clean_xml(&xml).is_err());

    // cadena de origen: los DTD no se admiten
    let resultado = CadenaOrigenBuilder::new().build(&xml, CfdiDefaultLocations::XSLT_40);
    assert!(matches!(resultado, Err(CadenaOrigenError::DocumentXml(_))));

    // validación
    let resultado = CfdiValidator40::new().validate_xml(&xml);
    assert!(resultado.is_err());
}

#[test]
fn entidades_internas_en_expansion_exponencial_se_rechazan() {
    let xml = r#"<?xml version="1.0"?>
<!DOCTYPE a [
  <!ENTITY a "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa">
  <!ENTITY b "&a;&a;&a;&a;&a;&a;&a;&a;&a;&a;&a;&a;&a;&a;&a;&a;&a;&a;&a;&a;">
  <!ENTITY c "&b;&b;&b;&b;&b;&b;&b;&b;&b;&b;&b;&b;&b;&b;&b;&b;&b;&b;&b;&b;">
  <!ENTITY d "&c;&c;&c;&c;&c;&c;&c;&c;&c;&c;&c;&c;&c;&c;&c;&c;&c;&c;&c;&c;">
]>
<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4" Version="4.0">&d;&d;&d;&d;</cfdi:Comprobante>"#;
    assert!(Node::from_xml(xml).is_err());
    assert!(CadenaOrigenBuilder::new().build_for_document(xml).is_err());
}

fn anidado(profundidad: usize) -> String {
    let mut xml = String::from(CFDI40.trim_end_matches("/>"));
    xml.push('>');
    for _ in 1..profundidad {
        xml.push_str("<a>");
    }
    for _ in 1..profundidad {
        xml.push_str("</a>");
    }
    xml.push_str("</cfdi:Comprobante>");
    xml
}

#[test]
fn limita_la_profundidad_del_xml() {
    assert!(Node::from_xml(&anidado(MAX_XML_DEPTH)).is_ok());
    let error = Node::from_xml(&anidado(MAX_XML_DEPTH + 1)).unwrap_err();
    assert!(error.to_string().contains("profundidad"), "{error}");
}

#[test]
fn xml_muy_anidado_no_tumba_el_proceso() {
    // un millón de niveles (≈7 MB) agotaba la pila antes de existir el límite
    let xml = anidado(1_000_000);
    assert!(Node::from_xml(&xml).is_err());
    assert!(Cfdi::from_xml(&xml).is_err());
    assert!(Cleaner::clean_xml(&xml).is_err());
    assert!(CfdiValidator40::new().validate_xml(&xml).is_err());
    assert!(CadenaOrigenBuilder::new().build_for_document(&xml).is_ok());
}

#[test]
fn los_valores_se_escapan_al_escribir() {
    let mut receptor = Node::new("cfdi:Receptor");
    receptor.set_attribute("Nombre", r#"A"/><cfdi:Concepto Importe="0"/><x a=""#);
    receptor.set_value("</cfdi:Receptor><inyectado/>");
    let xml = receptor.to_xml_with(&XmlWriterOptions::compact());
    let leido = Node::from_xml(&xml).unwrap();
    assert_eq!(leido, receptor);
    assert!(leido.children().is_empty());
}

#[test]
#[should_panic(expected = "nombre de nodo XML inválido")]
fn rechaza_nombres_de_nodo_que_inyectan_xml() {
    Node::new("x><script>alert(1)</script");
}

#[test]
#[should_panic(expected = "nombre de atributo XML inválido")]
fn rechaza_nombres_de_atributo_que_inyectan_xml() {
    let mut node = Node::new("cfdi:Emisor");
    node.set_attribute(r#"Rfc="X" Total"#, "0");
}

#[test]
fn el_resolvedor_solo_acepta_recursos_del_sat() {
    let dir = tempfile::tempdir().unwrap();
    let resolver = XmlResolver::offline(dir.path());
    for url in [
        "file:///etc/passwd",
        "http://localhost/a.xsd",
        "http://169.254.169.254/latest/meta-data/",
        "http://www.sat.gob.mx:8080/a.xsd",
        "http://usuario@www.sat.gob.mx/a.xsd",
        "http://www.sat.gob.mx/a%2F..%2F..%2Fetc/passwd.xsd",
        r"http://www.sat.gob.mx/a\..\..\etc.xsd",
        "http://www.sat.gob.mx/a.xsd#x",
    ] {
        assert!(
            matches!(resolver.resolve(url), Err(ResolverError::InvalidUrl(_))),
            "{url}"
        );
    }
    // `..` se normaliza dentro del dominio: nunca sale del directorio de caché
    let ruta = resolver.resolve("http://www.sat.gob.mx/../../../etc/passwd.xsd");
    assert!(matches!(ruta, Err(ResolverError::Offline(_))), "{ruta:?}");
}

#[cfg(feature = "xsd")]
#[test]
fn la_validacion_xsd_no_sigue_esquemas_ajenos_al_sat() {
    use cfdiutils::xsd::{SchemaValidator, XsdError};

    let dir = tempfile::tempdir().unwrap();
    let mut validator = SchemaValidator::new(XmlResolver::offline(dir.path()));
    for location in ["file:///etc/passwd", "http://atacante.example/esquema.xsd"] {
        let xml = format!(
            r#"<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xsi:schemaLocation="http://www.sat.gob.mx/cfd/4 {location}" Version="4.0"/>"#
        );
        let resultado = validator.validate(&xml);
        assert!(
            matches!(
                resultado,
                Err(XsdError::Resolver(ResolverError::InvalidUrl(_)))
            ),
            "{location}: {resultado:?}"
        );
    }
}
