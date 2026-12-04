//! Consulta el estado de un CFDI en el SAT (cliente asíncrono).
//!
//! ```text
//! cargo run --example estado_sat_async --features async -- ruta/al/cfdi.xml
//! ```

use std::error::Error;

use cfdiutils::consulta_sat::{AsyncWebService, Config, RequestParameters};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    let ruta = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "tests/assets/cfdi40-real.xml".to_owned());
    let parametros = RequestParameters::from_xml(&std::fs::read_to_string(ruta)?)?;
    println!("Expresión impresa: {}", parametros.expression());

    let servicio = AsyncWebService::new(Config::default())?;
    let respuesta = servicio.consultar(&parametros).await?;
    println!("{respuesta:#?}");
    Ok(())
}
