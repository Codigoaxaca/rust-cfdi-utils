//! Valida un CFDI 4.0 recibido usando el XML y, opcionalmente, una caché sin conexión.

use std::ffi::OsStr;
use std::process::ExitCode;

use cfdiutils::resolver::XmlResolver;
use cfdiutils::validate::CfdiValidator40;

fn main() -> Result<ExitCode, Box<dyn std::error::Error>> {
    let mut argumentos = std::env::args_os().skip(1);
    let primero = argumentos.next();
    let creado = primero.as_deref() == Some(OsStr::new("--creado"));
    let ruta = if creado { argumentos.next() } else { primero };
    let Some(ruta) = ruta else {
        eprintln!("Uso: cargo run --example validar -- [--creado] <comprobante.xml> [caché]");
        return Ok(ExitCode::FAILURE);
    };
    let xml = std::fs::read_to_string(ruta)?;
    let mut validador = if creado {
        CfdiValidator40::created()
    } else {
        CfdiValidator40::new()
    };
    if let Some(cache) = argumentos.next() {
        validador = validador.with_resolver(XmlResolver::offline(cache));
    }
    let resultados = validador.validate_xml(&xml)?;
    println!("{resultados}");
    Ok(if resultados.has_errors() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}
