//! Tareas de desarrollo de `cfdiutils`.
//!
//! Uso: `cargo run -p xtask -- <tarea>`
//!
//! Tareas:
//!
//! - `elements [--check] [ruta-recursos]`: genera los elementos tipados a partir de los XSD del SAT.

mod elements;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("elements") => elements::run(&args[1..]),
        Some(other) => Err(format!("tarea desconocida: {other}")),
        None => Err("uso: cargo run -p xtask -- elements [--check] [ruta-recursos]".to_string()),
    };
    if let Err(error) = result {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
