//! Crea, sella e imprime un CFDI 4.0 con el CSD de pruebas del SAT.
//!
//! ```sh
//! cargo run --example crear_cfdi40
//! ```

use cfdiutils::attrs;
use cfdiutils::certificado::Credential;
use cfdiutils::creator::CfdiCreator40;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let csd = Credential::open_files(
        "tests/assets/certs/EKU9003173C9.cer",
        "tests/assets/certs/EKU9003173C9.key",
        "12345678a",
    )?;

    // hora local del lugar de expedición (Oaxaca, zona centro)
    let fecha = jiff::Timestamp::now().in_tz("America/Mexico_City")?;
    let mut creator = CfdiCreator40::with_certificado(
        attrs! {
            "Serie" => "A",
            "Folio" => "1001",
            "Fecha" => &fecha,
            "FormaPago" => "03",
            "Moneda" => "MXN",
            "TipoDeComprobante" => "I",
            "Exportacion" => "01",
            "MetodoPago" => "PUE",
            "LugarExpedicion" => "68000",
        },
        csd.certificado(),
    );

    let comprobante = creator.comprobante_mut();
    comprobante.add_emisor(attrs! {"RegimenFiscal" => "601"});
    comprobante.add_receptor(attrs! {
        "Rfc" => "COSC8001137NA",
        "Nombre" => "CARLOS CORTES SOTO",
        "DomicilioFiscalReceptor" => "01000",
        "RegimenFiscalReceptor" => "605",
        "UsoCFDI" => "G03",
    });
    comprobante
        .add_concepto(attrs! {
            "ClaveProdServ" => "81112100",
            "Cantidad" => "1",
            "ClaveUnidad" => "E48",
            "Descripcion" => "Servicio de desarrollo de software",
            "ValorUnitario" => "10000.00",
            "Importe" => "10000.00",
            "ObjetoImp" => "02",
        })
        .add_traslado(attrs! {
            "Base" => "10000.00",
            "Impuesto" => "002",
            "TipoFactor" => "Tasa",
            "TasaOCuota" => "0.160000",
            "Importe" => "1600.00",
        });

    creator.add_sumas_conceptos(2);
    creator.move_sat_definitions_to_comprobante();
    creator.add_sello(&csd)?;

    println!("{}", creator.as_xml());
    eprintln!("Cadena de origen: {}", creator.build_cadena_de_origen()?);
    Ok(())
}
