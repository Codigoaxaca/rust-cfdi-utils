//! Pruebas del limpiador de CFDI.

use cfdiutils::cadena_origen::CadenaOrigenBuilder;
use cfdiutils::cleaner::Cleaner;

fn asset(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/tests/assets/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

#[test]
fn limpiar_no_altera_la_cadena_de_origen() {
    let builder = CadenaOrigenBuilder::new();
    for name in [
        "cfdi32-real.xml",
        "cfdi33-real.xml",
        "cfdi40-real.xml",
        "cfdi40-valid.xml",
        "cleaner/v32-dirty.xml",
    ] {
        let original = asset(name);
        let clean = Cleaner::clean_xml(&original).unwrap();
        assert_eq!(
            builder
                .build_for_document(&Cleaner::before_load(&original))
                .unwrap(),
            builder.build_for_document(&clean).unwrap(),
            "{name}"
        );
    }
}

#[test]
fn limpiar_es_idempotente() {
    let once = Cleaner::clean_xml(&asset("cleaner/v32-dirty.xml")).unwrap();
    let twice = Cleaner::clean_xml(&once).unwrap();
    assert_eq!(once, twice);
}
