//! Consulta el estado de un CFDI en el SAT (cliente bloqueante).
//!
//! ```text
//! cargo run --example estado_sat -- ruta/al/cfdi.xml
//! ```
//!
//! También admite el texto del código QR en lugar de la ruta de un archivo:
//!
//! ```text
//! cargo run --example estado_sat -- 'https://verificacfdi.facturaelectronica.sat.gob.mx/default.aspx?id=...'
//! ```

use std::error::Error;

use cfdiutils::consulta_sat::{RequestParameters, URL_VERIFICACION_CFDI, WebService};

fn main() -> Result<(), Box<dyn Error>> {
    let entrada = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "tests/assets/cfdi40-real.xml".to_owned());

    let parametros = if entrada.starts_with(URL_VERIFICACION_CFDI) || entrada.starts_with('?') {
        RequestParameters::from_expression(&entrada)?
    } else {
        RequestParameters::from_xml(&std::fs::read_to_string(&entrada)?)?
    };
    println!("Expresión impresa:   {}", parametros.expression());

    let respuesta = WebService::default().consultar(&parametros)?;
    println!("CodigoEstatus:       {}", respuesta.codigo_estatus_raw());
    println!("Estado:              {}", respuesta.estado_raw());
    println!("EsCancelable:        {}", respuesta.es_cancelable_raw());
    println!(
        "EstatusCancelacion:  {}",
        respuesta.estatus_cancelacion_raw()
    );
    println!("ValidacionEFOS:      {}", respuesta.validacion_efos_raw());

    if !respuesta.is_satisfactorio() {
        println!("=> El SAT no reconoce un comprobante con estos datos.");
    } else if respuesta.is_vigente() {
        println!("=> El comprobante está vigente.");
    } else if respuesta.is_cancelado() {
        println!("=> El comprobante está cancelado.");
    }
    Ok(())
}
