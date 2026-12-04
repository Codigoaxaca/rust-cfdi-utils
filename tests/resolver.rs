//! Pruebas del almacenamiento local de recursos y certificados del SAT.

use std::collections::HashMap;
use std::fs;
use std::sync::{Arc, Mutex};

use cfdiutils::resolver::{Downloader, ResolverError, XmlResolver};

const CFDI40: &str = "http://www.sat.gob.mx/sitio_internet/cfd/4/cfdv40.xsd";
const CADENA40: &str =
    "http://www.sat.gob.mx/sitio_internet/cfd/4/cadenaoriginal_4_0/cadenaoriginal_4_0.xslt";

/// Las descargas siempre se piden por HTTPS: el simulador registra las URL tal como las recibe
/// y busca los archivos por su versión HTTPS.
fn https(url: &str) -> String {
    url.replacen("http://", "https://", 1)
}

#[derive(Clone, Default)]
struct Downloads {
    files: HashMap<String, &'static [u8]>,
    calls: Arc<Mutex<Vec<String>>>,
}

impl FromIterator<(&'static str, &'static [u8])> for Downloads {
    fn from_iter<T: IntoIterator<Item = (&'static str, &'static [u8])>>(iter: T) -> Self {
        Self {
            files: iter
                .into_iter()
                .map(|(url, bytes)| (https(url), bytes))
                .collect(),
            ..Self::default()
        }
    }
}

impl Downloader for Downloads {
    fn download(&self, url: &str) -> Result<Vec<u8>, ResolverError> {
        assert!(url.starts_with("https://"), "descarga sin HTTPS: {url}");
        self.calls.lock().unwrap().push(url.to_owned());
        self.files
            .get(url)
            .map(|bytes| bytes.to_vec())
            .ok_or_else(|| ResolverError::Offline(url.to_owned()))
    }
}

#[test]
fn localiza_importaciones_e_inclusiones_xsd_incluso_con_ciclos() {
    const MAIN: &str = "http://www.sat.gob.mx/cfd/principal.xsd";
    const TYPES: &str = "https://www.sat.gob.mx/tipos/tipos.xsd";
    const DETAIL: &str = "https://www.sat.gob.mx/tipos/detalle.xsd";
    let main_xml = br#"<a:schema xmlns:a="http://www.w3.org/2001/XMLSchema">
  <a:import namespace="urn:tipos" schemaLocation='https://www.sat.gob.mx/tipos/tipos.xsd'/>
</a:schema>"#;
    let types_xml = br#"<schema xmlns="http://www.w3.org/2001/XMLSchema">
  <include schemaLocation="./detalle.xsd"/>
</schema>"#;
    let detail_xml = br#"<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:include schemaLocation="/cfd/principal.xsd"/>
</xs:schema>"#;
    let downloads: Downloads = [
        (MAIN, main_xml.as_slice()),
        (TYPES, types_xml.as_slice()),
        (DETAIL, detail_xml.as_slice()),
    ]
    .into_iter()
    .collect();
    let dir = tempfile::tempdir().unwrap();
    let resolver = XmlResolver::new(dir.path()).with_downloader(downloads.clone());

    let main = resolver.resolve(MAIN).unwrap();
    assert_eq!(main, dir.path().join("www.sat.gob.mx/cfd/principal.xsd"));
    assert!(
        fs::read_to_string(&main)
            .unwrap()
            .contains("schemaLocation='../tipos/tipos.xsd'")
    );
    let types = dir.path().join("www.sat.gob.mx/tipos");
    assert!(
        fs::read_to_string(types.join("tipos.xsd"))
            .unwrap()
            .contains(r#"schemaLocation="detalle.xsd""#)
    );
    assert!(
        fs::read_to_string(types.join("detalle.xsd"))
            .unwrap()
            .contains(r#"schemaLocation="../cfd/principal.xsd""#)
    );
    assert_eq!(
        XmlResolver::offline(dir.path()).resolve(MAIN).unwrap(),
        main
    );
    assert_eq!(
        downloads.calls.lock().unwrap().as_slice(),
        [https(MAIN), https(TYPES), https(DETAIL)]
    );
}

#[test]
fn localiza_inclusiones_e_importaciones_xslt() {
    const MAIN: &str = "http://www.sat.gob.mx/estilos/principal.xslt";
    const SHARED: &str = "http://www.sat.gob.mx/comun/compartido.xsl";
    const EXTRA: &str = "http://www.sat.gob.mx/estilos/extra.xslt";
    let stylesheet =
        br#"<t:stylesheet xmlns:t="http://www.w3.org/1999/XSL/Transform" version="1.0">
  <t:import href="http://www.sat.gob.mx/comun/compartido.xsl"/>
  <t:include href="extra.xslt"/>
</t:stylesheet>"#;
    let empty = include_bytes!("assets/empty.xslt");
    let downloads = [
        (MAIN, stylesheet.as_slice()),
        (SHARED, empty.as_slice()),
        (EXTRA, empty.as_slice()),
    ]
    .into_iter()
    .collect::<Downloads>();
    let dir = tempfile::tempdir().unwrap();
    let path = XmlResolver::new(dir.path())
        .with_downloader(downloads)
        .resolve(MAIN)
        .unwrap();
    let text = fs::read_to_string(path).unwrap();
    assert!(text.contains(r#"href="../comun/compartido.xsl""#));
    assert!(text.contains(r#"href="extra.xslt""#));
    assert!(
        dir.path()
            .join("www.sat.gob.mx/comun/compartido.xsl")
            .is_file()
    );
    assert!(
        dir.path()
            .join("www.sat.gob.mx/estilos/extra.xslt")
            .is_file()
    );
}

#[test]
fn permite_reintentar_una_descarga_incompleta() {
    const ROOT: &str = "https://www.sat.gob.mx/raiz.xsd";
    const CHILD: &str = "https://www.sat.gob.mx/hijo.xsd";
    let main = br#"<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:include schemaLocation="hijo.xsd"/>
</xs:schema>"#;
    let child = br#"<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"/>"#;
    let dir = tempfile::tempdir().unwrap();
    let downloads = [(ROOT, main.as_slice())].into_iter().collect::<Downloads>();
    let resolver = XmlResolver::new(dir.path()).with_downloader(downloads);

    assert!(matches!(resolver.resolve(ROOT), Err(ResolverError::Offline(url)) if url == CHILD));
    assert!(!dir.path().join("www.sat.gob.mx/raiz.xsd").exists());
    let downloads = [(ROOT, main.as_slice()), (CHILD, child.as_slice())]
        .into_iter()
        .collect::<Downloads>();
    let path = resolver.with_downloader(downloads).resolve(ROOT).unwrap();
    assert!(path.is_file());
    assert!(dir.path().join("www.sat.gob.mx/hijo.xsd").is_file());
}

#[test]
fn recupera_y_reutiliza_un_certificado() {
    const NUMBER: &str = "00001000000708361114";
    const URL: &str = "https://rdc.sat.gob.mx/rccf/000010/000007/08/36/11/00001000000708361114.cer";
    let certificate = include_bytes!("assets/certs/00001000000708361114.cer");
    let downloads = [(URL, certificate.as_slice())]
        .into_iter()
        .collect::<Downloads>();
    let dir = tempfile::tempdir().unwrap();
    let resolver = XmlResolver::new(dir.path()).with_downloader(downloads.clone());
    assert_eq!(
        resolver.resolve_sat_certificate(NUMBER).unwrap(),
        certificate
    );
    assert_eq!(
        XmlResolver::offline(dir.path())
            .resolve_sat_certificate(NUMBER)
            .unwrap(),
        certificate
    );
    assert_eq!(downloads.calls.lock().unwrap().as_slice(), [URL]);
}

#[test]
fn sin_cache_crea_una_copia_temporal_por_llamada() {
    const URL: &str = "https://www.sat.gob.mx/temporal.xslt";
    let bytes = include_bytes!("assets/empty.xslt");
    let downloads = [(URL, bytes.as_slice())].into_iter().collect::<Downloads>();
    let resolver = XmlResolver::without_cache().with_downloader(downloads.clone());
    assert!(resolver.cache_dir().is_none());

    let first = resolver.resolve(URL).unwrap();
    let second = resolver.resolve(URL).unwrap();
    assert_ne!(first, second);
    assert!(first.is_file() && second.is_file());
    assert_eq!(downloads.calls.lock().unwrap().as_slice(), [URL, URL]);
    drop(resolver);
    assert!(!first.exists() && !second.exists());
}

#[test]
fn limita_las_urls_a_recursos_del_sat() {
    let dir = tempfile::tempdir().unwrap();
    let resolver = XmlResolver::offline(dir.path());
    for url in [
        "file:///tmp/cfdv40.xsd",
        "http://www.sat.gob.mx.example.com/a.xsd",
        "https://www.sat.gob.mx@127.0.0.1/a.xsd",
        "https://www.sat.gob.mx/%2Ftmp/a.xsd",
        "https://www.sat.gob.mx/a.xsd?otro",
    ] {
        assert!(
            matches!(resolver.resolve(url), Err(ResolverError::InvalidUrl(_))),
            "{url}"
        );
    }
}

#[test]
fn localiza_esquemas_y_hojas_en_el_espejo_sin_red() {
    let Some(resources) = std::env::var_os("CFDIUTILS_TEST_SAT_RESOURCES") else {
        eprintln!(
            "Omitida la prueba con el espejo del SAT. Configura CFDIUTILS_TEST_SAT_RESOURCES."
        );
        return;
    };
    let resolver = XmlResolver::offline(resources);
    assert!(resolver.resolve(CFDI40).unwrap().is_file());
    assert!(resolver.resolve(CADENA40).unwrap().is_file());
}

#[cfg(feature = "http")]
#[test]
#[ignore = "requiere conexión con www.sat.gob.mx"]
fn descarga_esquema_cfd40_y_sus_catalogos_del_sat() {
    let dir = tempfile::tempdir().unwrap();
    let resolver = XmlResolver::new(dir.path());
    let local = resolver
        .resolve(&CFDI40.replacen("http:", "https:", 1))
        .unwrap();
    let xml = fs::read_to_string(local).unwrap();
    assert!(xml.contains(r#"schemaLocation="../catalogos/catCFDI.xsd""#));
    let catalog = dir
        .path()
        .join("www.sat.gob.mx/sitio_internet/cfd/catalogos/catCFDI.xsd");
    assert!(fs::metadata(catalog).unwrap().len() > 1_000_000);
    assert!(XmlResolver::offline(dir.path()).resolve(CFDI40).is_ok());
}

#[cfg(feature = "http")]
#[test]
#[ignore = "requiere conexión con rdc.sat.gob.mx"]
fn descarga_certificado_real_del_sat() {
    let dir = tempfile::tempdir().unwrap();
    let resolver = XmlResolver::new(dir.path());
    let number = "00001000000406258094";
    let certificate = resolver.resolve_sat_certificate(number).unwrap();
    assert_eq!(certificate.first(), Some(&0x30));
    assert!(certificate.len() > 256);
    assert_eq!(
        XmlResolver::offline(dir.path())
            .resolve_sat_certificate(number)
            .unwrap(),
        certificate
    );
}
