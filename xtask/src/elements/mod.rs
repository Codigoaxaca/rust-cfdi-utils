//! Tarea `elements`: genera `src/elements/generated/*.rs` a partir de los XSD del SAT.
//!
//! Uso: `cargo run -p xtask -- elements [--check] [ruta-recursos]`
//!
//! - `ruta-recursos`: carpeta `resources` del espejo `phpcfdi/resources-sat-xml`
//!   (por omisión la variable de entorno `SAT_RESOURCES` o
//!   `/Volumes/Ivan/Codigoaxaca/rust-libraries/.sat-resources/resources-sat-xml/resources`).
//! - `--check`: no escribe nada; termina con error si el código generado no está al día.

mod codegen;
mod config;
mod model;
mod xsd;

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use model::Module;
use xsd::{Loader, Result};

const DEFAULT_RESOURCES: &str =
    "/Volumes/Ivan/Codigoaxaca/rust-libraries/.sat-resources/resources-sat-xml/resources";

/// Punto de entrada de la tarea.
pub fn run(args: &[String]) -> Result<()> {
    let mut check = false;
    let mut resources = None;
    for arg in args {
        match arg.as_str() {
            "--check" => check = true,
            other if other.starts_with('-') => return Err(format!("opción desconocida: {other}")),
            other => resources = Some(PathBuf::from(other)),
        }
    }
    let resources = resources
        .or_else(|| std::env::var_os("SAT_RESOURCES").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from(DEFAULT_RESOURCES));
    if !resources.is_dir() {
        return Err(format!(
            "no existe la carpeta de recursos del SAT: {}",
            resources.display()
        ));
    }
    let output_dir = workspace_root().join("src/elements/generated");

    let files = generate(&resources)?;

    if check {
        let mut stale = Vec::new();
        for (name, content) in &files {
            let path = output_dir.join(name);
            if std::fs::read_to_string(&path).ok().as_deref() != Some(content.as_str()) {
                stale.push(name.clone());
            }
        }
        let expected: Vec<&String> = files.keys().collect();
        for entry in read_dir_sorted(&output_dir) {
            let name = entry
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_string();
            if (name.ends_with(".rs") || name.ends_with(".md")) && !expected.contains(&&name) {
                stale.push(format!("{name} (sobrante)"));
            }
        }
        if !stale.is_empty() {
            return Err(format!(
                "el código generado no está al día; ejecuta `cargo run -p xtask -- elements`:\n  {}",
                stale.join("\n  ")
            ));
        }
        println!("código generado al día ({} archivos)", files.len());
        return Ok(());
    }

    std::fs::create_dir_all(&output_dir)
        .map_err(|error| format!("no se pudo crear {}: {error}", output_dir.display()))?;
    for entry in read_dir_sorted(&output_dir) {
        let is_rs = entry
            .extension()
            .is_some_and(|ext| ext == "rs" || ext == "md");
        let name = entry
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if is_rs && !files.contains_key(name) {
            std::fs::remove_file(&entry)
                .map_err(|error| format!("no se pudo borrar {}: {error}", entry.display()))?;
        }
    }
    for (name, content) in &files {
        let path = output_dir.join(name);
        std::fs::write(&path, content)
            .map_err(|error| format!("no se pudo escribir {}: {error}", path.display()))?;
    }
    println!(
        "{} archivos generados en {}",
        files.len(),
        output_dir.display()
    );
    Ok(())
}

/// Genera el contenido de todos los archivos (nombre de archivo → contenido formateado).
fn generate(resources: &Path) -> Result<BTreeMap<String, String>> {
    let prefixes = read_prefixes(resources)?;
    let configs = config::modules();
    let mut loader = Loader::new();
    let mut modules = Vec::new();
    for config in &configs {
        let schema = loader.load(&resources.join(config.xsd))?;
        let namespace = schema.target_namespace.clone();
        let prefix = prefixes.get(&namespace).cloned().ok_or_else(|| {
            format!(
                "{}: no se encontró el prefijo del espacio de nombres {namespace} en los XSLT",
                config.module
            )
        })?;
        let root_names: Vec<String> = if config.roots.is_empty() {
            schema.global_elements()
        } else {
            config.roots.iter().map(|r| r.to_string()).collect()
        };
        let mut roots = Vec::new();
        for name in &root_names {
            let def = loader.global_element(schema, name)?;
            codegen::check_definition(config.module, &def)?;
            roots.push(def);
        }
        modules.push(Module::new(config, namespace, prefix, roots)?);
    }

    let mut files = BTreeMap::new();
    for module in &modules {
        let code = codegen::module(module)?;
        files.insert(format!("{}.rs", module.config.module), rustfmt(&code)?);
    }
    files.insert("mod.rs".to_string(), rustfmt(&codegen::index(&modules))?);
    files.insert("modules.md".to_string(), codegen::modules_table(&modules));
    Ok(files)
}

/// Lee los prefijos canónicos (espacio de nombres → prefijo) de los XSLT del SAT.
fn read_prefixes(resources: &Path) -> Result<BTreeMap<String, String>> {
    let mut prefixes = BTreeMap::new();
    let mut sources: Vec<PathBuf> = config::XSLT_SOURCES
        .iter()
        .map(|source| resources.join(source))
        .collect();
    let mut others = Vec::new();
    collect_files(resources, "xslt", &mut others);
    others.sort();
    sources.extend(others);
    for path in sources {
        let text = std::fs::read_to_string(&path)
            .map_err(|error| format!("no se pudo leer {}: {error}", path.display()))?;
        let Ok(doc) = roxmltree::Document::parse(&text) else {
            continue;
        };
        for namespace in doc.root_element().namespaces() {
            if let Some(prefix) = namespace.name() {
                prefixes
                    .entry(namespace.uri().to_string())
                    .or_insert_with(|| prefix.to_string());
            }
        }
    }
    Ok(prefixes)
}

fn collect_files(dir: &Path, extension: &str, out: &mut Vec<PathBuf>) {
    for entry in read_dir_sorted(dir) {
        if entry.is_dir() {
            collect_files(&entry, extension, out);
        } else if entry.extension().is_some_and(|ext| ext == extension) {
            out.push(entry);
        }
    }
}

fn read_dir_sorted(dir: &Path) -> Vec<PathBuf> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|entries| entries.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    entries.sort();
    entries
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask vive dentro del workspace")
        .to_path_buf()
}

/// Formatea código con `rustfmt` (edición 2024).
fn rustfmt(code: &str) -> Result<String> {
    let mut child = Command::new("rustfmt")
        .args(["--edition", "2024", "--emit", "stdout", "--quiet"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("no se pudo ejecutar rustfmt: {error}"))?;
    {
        let mut stdin = child.stdin.take().expect("stdin de rustfmt");
        let code = code.to_string();
        // escribir en otro hilo para no bloquear con salidas grandes
        let writer = std::thread::spawn(move || stdin.write_all(code.as_bytes()));
        let output = child
            .wait_with_output()
            .map_err(|error| format!("rustfmt falló: {error}"))?;
        writer
            .join()
            .map_err(|_| "rustfmt: error al escribir".to_string())?
            .map_err(|error| format!("rustfmt: {error}"))?;
        if !output.status.success() {
            return Err(format!(
                "rustfmt falló: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        String::from_utf8(output.stdout).map_err(|error| format!("rustfmt: {error}"))
    }
}
