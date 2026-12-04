//! Validación de CFDI contra esquemas XSD 1.0 y sus complementos.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use quick_xml::escape::escape;
use roxmltree::Document;
use thiserror::Error;
use url::Url;
use xsd_schema::validation::{
    ErrorOnlySink, SchemaValidator as EngineValidator, SchemaValidity, ValidationError,
    ValidationFlags, drive_quick_xml,
};
use xsd_schema::{SchemaSet, SchemaSetBuilder};

use crate::resolver::{ResolverError, XmlResolver};

const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// Problema al preparar los esquemas necesarios para validar el documento.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum XsdError {
    /// El documento no indica ubicaciones XSD.
    #[error("el documento no contiene pares en xsi:schemaLocation")]
    MissingSchemaLocation,

    /// Un atributo no contiene pares completos de espacio de nombres y URL.
    #[error("pares de espacio de nombres y URL incompletos en xsi:schemaLocation (línea {0})")]
    InvalidSchemaLocation(u32),

    /// No se pudo obtener un esquema.
    #[error(transparent)]
    Resolver(#[from] ResolverError),

    /// No se pudieron compilar los esquemas.
    #[error("no se pudieron compilar los esquemas XSD: {0}")]
    SchemaCompilation(String),
}

/// Incumplimiento detectado durante la lectura o validación del XML.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// Número de línea en el documento, a partir de uno.
    pub line: u32,
    /// Descripción del problema.
    pub message: String,
}

/// Valida un XML contra los esquemas referenciados por sus elementos.
///
/// Conserva el último conjunto de esquemas compilado durante la vida de esta
/// instancia para repetir la validación con las mismas ubicaciones.
pub struct SchemaValidator {
    resolver: Arc<XmlResolver>,
    compiled: Option<CompiledSchemas>,
}

impl SchemaValidator {
    /// Crea un validador que resuelve los esquemas con el proveedor indicado.
    pub fn new(resolver: XmlResolver) -> Self {
        Self::with_shared_resolver(Arc::new(resolver))
    }

    /// Crea un validador con un resolvedor compartido con otros consumidores.
    pub fn with_shared_resolver(resolver: Arc<XmlResolver>) -> Self {
        Self {
            resolver,
            compiled: None,
        }
    }

    /// Valida el XML en UTF-8 y devuelve los problemas encontrados.
    ///
    /// Una lista vacía indica que el XML cumple los esquemas. Los problemas de
    /// resolución o compilación de esquemas se devuelven como [XsdError].
    pub fn validate(&mut self, xml: &str) -> Result<Vec<Diagnostic>, XsdError> {
        let doc = match Document::parse(xml) {
            Ok(doc) => doc,
            Err(error) => {
                return Ok(vec![Diagnostic {
                    line: error.pos().row,
                    message: format!("XML mal formado: {error}"),
                }]);
            }
        };
        let hints = schema_locations(&doc)?;
        let cached = self.compiled.as_ref().is_some_and(|compiled| {
            compiled
                .hints
                .iter()
                .map(|(namespace, url)| (namespace.as_str(), url.as_str()))
                .eq(hints.iter().copied())
        });
        if !cached {
            self.compiled = Some(CompiledSchemas {
                schema: self.compile(&hints)?,
                hints: hints
                    .iter()
                    .map(|&(namespace, url)| (namespace.to_owned(), url.to_owned()))
                    .collect(),
            });
        }
        let compiled = self
            .compiled
            .as_ref()
            .expect("se compiló el conjunto de esquemas");
        Ok(validate_document(&doc, &compiled.schema))
    }

    fn compile(&self, hints: &BTreeSet<(&str, &str)>) -> Result<SchemaSet, XsdError> {
        let (cache, paths) = self
            .resolver
            .resolve_schemas(hints.iter().map(|&(_, url)| url))?;
        let base = file_url(&cache.join("esquemas-cfdi.xsd"))?;
        let mut schema = String::from(r#"<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">"#);
        for (&(namespace, _), path) in hints.iter().zip(paths) {
            let location = file_url(&path)?;
            schema.push_str(&format!(
                r#"<xs:import namespace="{}" schemaLocation="{}"/>"#,
                escape(namespace),
                escape(location.as_str())
            ));
        }
        schema.push_str("</xs:schema>");

        let compiled = SchemaSetBuilder::new()
            .add_source(&schema, base.as_str())
            .and_then(SchemaSetBuilder::compile)
            .map_err(|error| XsdError::SchemaCompilation(error.to_string()))?
            .into_schema_set();
        if let Some(failure) = compiled
            .directive_failures()
            .iter()
            .find(|failure| !failure.namespace_supplied() || failure.schema_location().is_some())
        {
            return Err(XsdError::SchemaCompilation(failure.error().to_string()));
        }
        Ok(compiled)
    }
}

struct CompiledSchemas {
    hints: Vec<(String, String)>,
    schema: SchemaSet,
}

fn file_url(path: &Path) -> Result<Url, XsdError> {
    let absolute = std::path::absolute(path)
        .map_err(|error| XsdError::SchemaCompilation(format!("{path:?}: {error}")))?;
    Url::from_file_path(&absolute).map_err(|()| {
        XsdError::SchemaCompilation(format!("ruta de archivo no admitida: {absolute:?}"))
    })
}

fn schema_locations<'a, 'input: 'a>(
    doc: &'a Document<'input>,
) -> Result<BTreeSet<(&'a str, &'a str)>, XsdError> {
    let mut hints = BTreeSet::new();
    for node in doc.descendants() {
        let Some(location) = node.attribute((XSI, "schemaLocation")) else {
            continue;
        };
        let mut tokens = location.split_ascii_whitespace();
        while let Some(namespace) = tokens.next() {
            let url = tokens.next().ok_or_else(|| {
                XsdError::InvalidSchemaLocation(doc.text_pos_at(node.range().start).row)
            })?;
            hints.insert((namespace, url));
        }
    }
    if hints.is_empty() {
        return Err(XsdError::MissingSchemaLocation);
    }
    Ok(hints)
}

fn validate_document(doc: &Document<'_>, schema: &SchemaSet) -> Vec<Diagnostic> {
    let mut errors = Vec::new();
    let validator = EngineValidator::new(schema, ValidationFlags::default());
    let outcome = {
        let mut runtime = validator.start_run(ErrorOnlySink {
            errors: &mut errors,
        });
        drive_quick_xml(doc.input_text().as_bytes(), &mut runtime, schema)
    };
    let mut diagnostics: Vec<_> = errors
        .into_iter()
        .map(|error| {
            let line = diagnostic_line(doc, &error)
                .unwrap_or_else(|| doc.text_pos_at(doc.root_element().range().start).row);
            let subject = error.subject().map(|subject| subject.name().local_name());
            let message = format!(
                "{} incumple la restricción [{}]. {}",
                subject.unwrap_or("El documento"),
                error.constraint,
                error.message
            );
            Diagnostic { line, message }
        })
        .collect();
    let root_line = doc.text_pos_at(doc.root_element().range().start).row;
    match outcome {
        Err(error) => diagnostics.push(Diagnostic {
            line: root_line,
            message: format!("no se pudo completar la validación: {error}"),
        }),
        Ok(outcome)
            if diagnostics.is_empty() && outcome.root_validity != Some(SchemaValidity::Valid) =>
        {
            diagnostics.push(Diagnostic {
                line: root_line,
                message: "no se pudo confirmar la validez del elemento raíz".into(),
            });
        }
        Ok(_) => {}
    }
    diagnostics
}

fn diagnostic_line(doc: &Document<'_>, error: &ValidationError) -> Option<u32> {
    if let Some(location) = &error.location {
        return u32::try_from(location.line).ok();
    }
    let mut node = doc.root();
    for step in error.instance_path()?.steps() {
        let name = step.name();
        let expanded = (name.namespace_uri(), name.local_name());
        if let Some(position) = step.position() {
            node = node
                .children()
                .filter(|child| {
                    child.is_element()
                        && child.tag_name().namespace().unwrap_or("") == expanded.0
                        && child.tag_name().name() == expanded.1
                })
                .nth(position.checked_sub(1)?)?;
        } else if let Some(attribute) = node.attributes().find(|attribute| {
            attribute.namespace().unwrap_or("") == expanded.0 && attribute.name() == expanded.1
        }) {
            return Some(doc.text_pos_at(attribute.range().start).row);
        }
    }
    Some(doc.text_pos_at(node.range().start).row)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reune_pares_unicos_de_todos_los_elementos() {
        let doc = Document::parse(
            r#"<a xmlns:inst="http://www.w3.org/2001/XMLSchema-instance"
                  inst:schemaLocation="urn:a https://www.sat.gob.mx/a.xsd
                    urn:b https://www.sat.gob.mx/b.xsd">
                <b xmlns:x="http://www.w3.org/2001/XMLSchema-instance"
                   x:schemaLocation="urn:a https://www.sat.gob.mx/a.xsd
                     urn:c https://www.sat.gob.mx/c.xsd"/>
            </a>"#,
        )
        .unwrap();
        assert_eq!(
            schema_locations(&doc).unwrap(),
            BTreeSet::from([
                ("urn:a", "https://www.sat.gob.mx/a.xsd"),
                ("urn:b", "https://www.sat.gob.mx/b.xsd"),
                ("urn:c", "https://www.sat.gob.mx/c.xsd"),
            ])
        );
    }
}
