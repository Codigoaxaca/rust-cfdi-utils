//! Tareas de desarrollo de `cfdiutils`.
//!
//! Uso: `cargo run -p xtask -- <tarea>`

fn main() {
    let task = std::env::args().nth(1);
    match task.as_deref() {
        Some(other) => {
            eprintln!("tarea desconocida: {other}");
            std::process::exit(1);
        }
        None => {
            eprintln!("uso: cargo run -p xtask -- <tarea>");
        }
    }
}
