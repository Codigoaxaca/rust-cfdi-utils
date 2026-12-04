//! Pruebas de las cadenas de origen del SAT y del subconjunto de XSLT.

use std::borrow::Cow;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};

use cfdiutils::cadena_origen::{
    BundledXsltSource, CadenaOrigenBuilder, CadenaOrigenError, CfdiDefaultLocations as Locations,
    DirectoryXsltSource, XsltSource, build_tfd,
};

const CFD_10: &str =
    "www.sat.gob.mx/sitio_internet/cfd/1/cadenaoriginal_1_0/cadenaoriginal_1_0.xsl";
const VEHICULO: &str = "ejemplo.test/vehiculousado.xslt";
const TEXT_ONLY: &str = "ejemplo.test/texto.xslt";

fn directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/assets")
}

fn fixtures() -> PathBuf {
    directory().join("cadena_origen")
}

struct TestSource(DirectoryXsltSource);

impl Default for TestSource {
    fn default() -> Self {
        Self(DirectoryXsltSource::new(fixtures().join("local")))
    }
}

impl XsltSource for TestSource {
    fn get(&self, location: &str) -> Result<Option<Cow<'static, str>>, CadenaOrigenError> {
        match self.0.get(location)? {
            Some(worksheet) => Ok(Some(worksheet)),
            None => BundledXsltSource.get(location),
        }
    }
}

struct Case {
    xml: PathBuf,
    expected: PathBuf,
    location: &'static str,
}

impl Case {
    fn actual(&self, builder: &CadenaOrigenBuilder) -> String {
        let xml = fs::read_to_string(&self.xml).unwrap();
        let result = match self.location {
            CFD_10 | VEHICULO | TEXT_ONLY => builder.build(&xml, self.location),
            _ => builder.build_for_document(&xml),
        };
        result.unwrap_or_else(|err| panic!("{}: {err}", self.xml.display()))
    }

    fn stylesheet(&self) -> PathBuf {
        if let Some(path) = self.location.strip_prefix("http://www.sat.gob.mx/") {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("resources/sat/www.sat.gob.mx")
                .join(path)
        } else if self.location == CFD_10 {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("resources/sat")
                .join(CFD_10)
        } else {
            fixtures().join("local").join(self.location)
        }
    }
}

fn cases() -> Vec<Case> {
    let mut cases = Vec::new();
    let fixtures = fixtures();
    for (name, location) in [
        ("cfdi33-todos", Locations::XSLT_33),
        ("cfdi33-sin-opcionales", Locations::XSLT_33),
        ("cfdi40-todos", Locations::XSLT_40),
        ("cfdi40-sin-opcionales", Locations::XSLT_40),
        ("retenciones20-todos", Locations::RETENCIONES_20),
        ("retenciones20-sin-opcionales", Locations::RETENCIONES_20),
        ("vehiculousado", VEHICULO),
        ("cfd10", CFD_10),
        ("tfd10", Locations::TFD_10),
        ("tfd11", Locations::TFD_11),
    ] {
        cases.push(Case {
            xml: fixtures.join(format!("{name}.xml")),
            expected: fixtures.join(format!("{name}.txt")),
            location,
        });
    }

    fn references(directory: &Path, files: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(directory).unwrap() {
            let file = entry.unwrap().path();
            if file.is_dir() {
                references(&file, files);
            } else if file.extension().is_some_and(|ext| ext == "txt") {
                files.push(file);
            }
        }
    }

    let directory = directory();
    let reference_directory = fixtures.join("referencias");
    let mut files = Vec::new();
    references(&reference_directory, &mut files);
    files.sort();
    for expected in files {
        let xml = directory
            .join(expected.strip_prefix(&reference_directory).unwrap())
            .with_extension("xml");
        let content = fs::read_to_string(&xml).unwrap();
        let doc = roxmltree::Document::parse(&content).unwrap();
        let root = doc.root_element();
        let location = match (
            root.tag_name().namespace(),
            root.tag_name().name(),
            root.attribute("Version")
                .or_else(|| root.attribute("version")),
        ) {
            (Some("http://www.sat.gob.mx/cfd/3"), "Comprobante", Some("3.2")) => Locations::XSLT_32,
            (Some("http://www.sat.gob.mx/cfd/3"), "Comprobante", Some("3.3")) => Locations::XSLT_33,
            (Some("http://www.sat.gob.mx/cfd/4"), "Comprobante", Some("4.0")) => Locations::XSLT_40,
            (
                Some("http://www.sat.gob.mx/esquemas/retencionpago/1"),
                "Retenciones",
                Some("1.0"),
            ) => Locations::RETENCIONES_10,
            (
                Some("http://www.sat.gob.mx/esquemas/retencionpago/2"),
                "Retenciones",
                Some("2.0"),
            ) => Locations::RETENCIONES_20,
            _ => TEXT_ONLY,
        };
        cases.push(Case {
            xml,
            expected,
            location,
        });
    }
    cases
}

#[test]
fn cadenas_exactas_sin_procesador_externo() {
    let builder = CadenaOrigenBuilder::with_source(TestSource::default());
    for case in cases() {
        let actual = case.actual(&builder);
        let expected = fs::read_to_string(&case.expected).unwrap();
        pretty_assertions::assert_eq!(actual, expected, "{}", case.xml.display());
    }
}

#[test]
fn cadenas_exactas_con_xsltproc_si_esta_disponible() {
    match Command::new("xsltproc").arg("--version").output() {
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return,
        result => assert!(result.unwrap().status.success()),
    }

    let builder = CadenaOrigenBuilder::with_source(TestSource::default());
    for case in cases() {
        let output = Command::new("xsltproc")
            .env("XML_CATALOG_FILES", fixtures().join("local/catalog.xml"))
            .arg("--nonet")
            .arg(case.stylesheet())
            .arg(&case.xml)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}: {}",
            case.xml.display(),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            case.actual(&builder).as_bytes(),
            output.stdout,
            "{}",
            case.xml.display()
        );
    }
}

#[test]
fn cadenas_de_referencia_php() {
    let builder = CadenaOrigenBuilder::new();
    for name in ["cfdi32-real", "cfdi33-real", "cfdi33-valid"] {
        let xml = fs::read_to_string(directory().join(format!("{name}.xml"))).unwrap();
        let xml = if name == "cfdi33-valid" {
            // La referencia PHP corresponde a otro número de certificado.
            xml.replace(
                "NoCertificado=\"30001000000400002434\"",
                "NoCertificado=\"30001000000500003416\"",
            )
        } else {
            xml
        };
        let expected =
            fs::read_to_string(directory().join(format!("{name}-cadenaorigen.txt"))).unwrap();
        assert_eq!(
            builder.build_for_document(&xml).unwrap(),
            expected.trim_end_matches('\n')
        );
    }
}

#[test]
fn timbre_independiente_y_dentro_de_complemento() {
    let xml = fs::read_to_string(fixtures().join("tfd11.xml")).unwrap();
    let expected = fs::read_to_string(fixtures().join("tfd11.txt")).unwrap();
    assert_eq!(build_tfd(&xml).unwrap(), expected);
    let xml = r#"
      <c:Comprobante xmlns:c="http://www.sat.gob.mx/cfd/4"
          xmlns:t="http://www.sat.gob.mx/TimbreFiscalDigital" Version="4.0">
        <c:Addenda><t:TimbreFiscalDigital Version="1.1" UUID="ignorado"/></c:Addenda>
        <c:Complemento><t:TimbreFiscalDigital Version="1.1" UUID=" tfd11   UUID "
            FechaTimbrado="2020-09-18T12:30:00" RfcProvCertif="AAA010101AAA"
            Leyenda="  café&#x9;   &#xA;del&#xD; timbre  " SelloCFD="sello"
            NoCertificadoSAT="00000000000000000002"><otro/></t:TimbreFiscalDigital></c:Complemento>
      </c:Comprobante>"#;
    assert_eq!(build_tfd(xml).unwrap(), expected);
    let xml = r#"<Comprobante xmlns="http://www.sat.gob.mx/cfd/3" version="3.2">
      <Complemento xmlns:t="http://www.sat.gob.mx/TimbreFiscalDigital">
        <t:TimbreFiscalDigital version="1.0" UUID="X" FechaTimbrado="F" selloCFD="S" noCertificadoSAT="N"/>
      </Complemento></Comprobante>"#;
    assert_eq!(build_tfd(xml).unwrap(), "||1.0|X|F|S|N||");
    assert!(matches!(
        build_tfd("<Otro/>"),
        Err(CadenaOrigenError::MissingTfd)
    ));
}

#[test]
fn espejo_en_directorio() {
    let local = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/sat");
    let xml = fs::read_to_string(directory().join("retenciones/retenciones20.xml")).unwrap();
    let expected =
        fs::read_to_string(fixtures().join("referencias/retenciones/retenciones20.txt")).unwrap();
    let builder = CadenaOrigenBuilder::with_source(DirectoryXsltSource::new(local));
    assert_eq!(builder.build_for_document(&xml).unwrap(), expected);
}

struct MemorySource {
    sheets: HashMap<&'static str, String>,
    reads: Arc<Mutex<HashMap<String, usize>>>,
}

impl XsltSource for MemorySource {
    fn get(&self, location: &str) -> Result<Option<Cow<'static, str>>, CadenaOrigenError> {
        *self
            .reads
            .lock()
            .unwrap()
            .entry(location.to_owned())
            .or_default() += 1;
        Ok(self
            .sheets
            .get(location)
            .map(|text| Cow::Owned(text.clone())))
    }
}

fn stylesheet(body: &str) -> String {
    format!(
        r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>{body}</xsl:stylesheet>"#
    )
}

fn custom(
    sheets: &[(&'static str, &str)],
) -> (CadenaOrigenBuilder, Arc<Mutex<HashMap<String, usize>>>) {
    let reads = Arc::new(Mutex::new(HashMap::new()));
    let source = MemorySource {
        sheets: sheets
            .iter()
            .map(|(location, body)| (*location, stylesheet(body)))
            .collect(),
        reads: reads.clone(),
    };
    (CadenaOrigenBuilder::with_source(source), reads)
}

#[test]
fn prioridad_inclusiones_prefijos_y_orden_del_documento() {
    let (builder, _) = custom(&[
        (
            "ejemplo.test/main.xsl",
            r#"
        <xsl:include href="a/primera.xsl"/>
        <xsl:template match="/"><xsl:apply-templates select="/r/*"/></xsl:template>
        <xsl:template match="x"><xsl:text>antes</xsl:text></xsl:template>
        <xsl:include href="http://Ejemplo.test/a/segunda.xsl"/>
        <xsl:template match="/r/x"><xsl:text>ruta</xsl:text></xsl:template>
        <xsl:template match="z">
            <xsl:text> </xsl:text><xsl:value-of select="string(.//p:d/@id)" xmlns:p="urn:p"/>
            <xsl:if test=".//p:d/@id = 'segundo'" xmlns:p="urn:p"> igual </xsl:if>
            <xsl:apply-templates/>
        </xsl:template>
        <xsl:template match="x|a"><xsl:text>última</xsl:text></xsl:template>"#,
        ),
        (
            "ejemplo.test/a/primera.xsl",
            r#"
        <xsl:template match="/"><xsl:text>omitida</xsl:text></xsl:template>
        <xsl:template match="n:e" xmlns:n="urn:n">primera</xsl:template>"#,
        ),
        (
            "ejemplo.test/a/segunda.xsl",
            r#"
        <xsl:template match="n:e" xmlns:n="urn:n">segunda</xsl:template>
        <xsl:template match="w" priority="1">prioridad</xsl:template>
        <xsl:template match="w">omitida</xsl:template>"#,
        ),
    ]);
    let xml = r#"<r xmlns:m="urn:n" xmlns:p="urn:p"><x/><m:e/><w/><a/><z><p:d id="primero"/>
        <u>texto<p:d id="segundo"/> literal</u></z></r>"#;
    let actual = builder.build(xml, "https://ejemplo.test/main.xsl").unwrap();
    assert_eq!(
        actual,
        "rutasegundaprioridadúltima primero igual \n        texto literal"
    );
}

#[test]
fn cache_reutiliza_includes_compartidos_e_identifica_aliases() {
    let (builder, reads) = custom(&[
        (
            "ejemplo.test/a/main.xsl",
            r#"<xsl:include href="../common.xsl"/>"#,
        ),
        (
            "ejemplo.test/b/main.xsl",
            r#"<xsl:include href="/common.xsl"/>"#,
        ),
        (
            "ejemplo.test/common.xsl",
            r#"<xsl:template match="/">original</xsl:template>"#,
        ),
    ]);
    std::thread::scope(|scope| {
        for url in [
            "http://ejemplo.test/a/main.xsl",
            "https://Ejemplo.test/a/./main.xsl",
            "ejemplo.test/b/main.xsl",
        ] {
            let builder = &builder;
            scope.spawn(move || assert_eq!(builder.build("<r/>", url).unwrap(), "original"));
        }
    });
    let reads = reads.lock().unwrap();
    assert_eq!(reads.len(), 3);
    assert!(reads.values().all(|count| *count == 1));
}

#[test]
fn errores_explicitos() {
    let (builder, _) = custom(&[
        ("cycle.xsl", r#"<xsl:include href="cycle.xsl"/>"#),
        (
            "unknown.xsl",
            r#"<xsl:template match="/"><xsl:copy/></xsl:template>"#,
        ),
        (
            "unknown-attr.xsl",
            r#"<xsl:template match="/" mode="otro"/>"#,
        ),
        (
            "unknown-xpath.xsl",
            r#"<xsl:template match="/"><xsl:value-of select="./n[1]"/></xsl:template>"#,
        ),
        (
            "unknown-function.xsl",
            r#"<xsl:template match="/"><xsl:value-of select="document('otra.xml')"/></xsl:template>"#,
        ),
        ("unknown-prefix.xsl", r#"<xsl:template match="x:n"/>"#),
        (
            "unknown-template.xsl",
            r#"<xsl:template match="/"><xsl:call-template name="falta"/></xsl:template>"#,
        ),
        (
            "invalid-path.xsl",
            r#"<xsl:template match="/"><xsl:apply-templates select="'a'/n"/></xsl:template>"#,
        ),
    ]);
    assert!(matches!(
        builder.build("<x/>", "cycle.xsl"),
        Err(CadenaOrigenError::IncludeCycle(_))
    ));
    assert!(matches!(
        builder.build("<x/>", "absent.xsl"),
        Err(CadenaOrigenError::MissingStylesheet(_))
    ));
    assert!(matches!(
        builder.build("<x/>", "../main.xsl"),
        Err(CadenaOrigenError::InvalidLocation(_))
    ));
    for path in [
        "unknown.xsl",
        "unknown-attr.xsl",
        "unknown-xpath.xsl",
        "unknown-function.xsl",
        "unknown-prefix.xsl",
        "unknown-template.xsl",
    ] {
        assert!(
            matches!(
                builder.build("<x/>", path),
                Err(CadenaOrigenError::UnsupportedStylesheet(_, _))
            ),
            "{path}"
        );
    }
    assert!(matches!(
        builder.build("<x/>", "invalid-path.xsl"),
        Err(CadenaOrigenError::Evaluation(_))
    ));
    assert!(matches!(
        builder.build_for_document("<x>"),
        Err(CadenaOrigenError::DocumentXml(_))
    ));
    assert!(matches!(
        builder.build_for_document("<Comprobante Version=\"4.0\"/>"),
        Err(CadenaOrigenError::UnsupportedDocument(_))
    ));
}

#[test]
fn conserva_espacios_y_parametros_en_reglas_integradas() {
    let source = MemorySource {
        sheets: HashMap::from([("espacios.xsl", r#"
<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0" xml:space="preserve">
  <xsl:output method="text"/>
  <xsl:template match="/">   <xsl:apply-templates select="/r"/>
    <xsl:text> </xsl:text>
  </xsl:template>
  <xsl:template match="x"><xsl:param name="p" select="'def'"/><xsl:value-of select="$p"/></xsl:template>
  <xsl:template match="r" xml:space="default">
    <xsl:apply-templates><xsl:with-param name="p" select="'visible'"/></xsl:apply-templates>
  </xsl:template>
</xsl:stylesheet>"#.to_owned())]),
        reads: Arc::new(Mutex::new(HashMap::new())),
    };
    let actual = CadenaOrigenBuilder::with_source(source)
        .build("<r><w><x/></w><x/></r>", "espacios.xsl")
        .unwrap();
    assert_eq!(actual, "   visiblevisible\n     \n  ");
}
