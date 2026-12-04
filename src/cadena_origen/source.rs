use std::borrow::Cow;
use std::path::PathBuf;

use super::{CadenaOrigenError, bundled::STYLESHEETS};

/// Fuente de hojas XSLT. El constructor solicita claves normalizadas como `host/ruta`.
pub trait XsltSource: Send + Sync {
    /// Lee una hoja por su ubicación. Devuelve `None` si la hoja no existe.
    fn get(&self, location: &str) -> Result<Option<Cow<'static, str>>, CadenaOrigenError>;
}

/// Hojas XSLT del SAT incluidas en el crate.
#[derive(Clone, Copy, Debug, Default)]
pub struct BundledXsltSource;

impl XsltSource for BundledXsltSource {
    fn get(&self, location: &str) -> Result<Option<Cow<'static, str>>, CadenaOrigenError> {
        let key = normalize(location)?;
        Ok(STYLESHEETS
            .binary_search_by_key(&key.as_str(), |(location, _)| *location)
            .ok()
            .map(|index| Cow::Borrowed(STYLESHEETS[index].1)))
    }
}

/// Hojas XSLT locales organizadas por host y ruta, como en el espejo del SAT.
#[derive(Clone, Debug)]
pub struct DirectoryXsltSource {
    root: PathBuf,
}

impl DirectoryXsltSource {
    /// Usa el directorio que contiene las carpetas de los hosts.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
}

impl XsltSource for DirectoryXsltSource {
    fn get(&self, location: &str) -> Result<Option<Cow<'static, str>>, CadenaOrigenError> {
        let path = self.root.join(normalize(location)?);
        match std::fs::read_to_string(&path) {
            Ok(contents) => Ok(Some(Cow::Owned(contents))),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(CadenaOrigenError::ReadStylesheet(path, err)),
        }
    }
}

pub(super) fn normalize(location: &str) -> Result<String, CadenaOrigenError> {
    let error = || CadenaOrigenError::InvalidLocation(location.to_owned());
    let location = location.trim();
    let key = if let Some((scheme, key)) = location.split_once("://") {
        if (!scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https"))
            || !key.contains('/')
        {
            return Err(error());
        }
        key
    } else {
        location
            .strip_prefix("//")
            .unwrap_or_else(|| location.trim_start_matches("./"))
    };
    if key.contains(['\\', ':', '?', '#']) || key.chars().any(char::is_control) {
        return Err(error());
    }

    let mut components = key.split('/');
    let host = components
        .next()
        .filter(|part| !matches!(*part, "" | "." | ".."))
        .ok_or_else(error)?;
    let mut path = Vec::new();
    for part in components {
        match part {
            "" | "." => {}
            ".." => {
                path.pop().ok_or_else(error)?;
            }
            _ => path.push(part),
        }
    }
    let mut result = if key.contains('/') {
        host.to_ascii_lowercase()
    } else {
        host.to_owned()
    };
    for part in path {
        result.push('/');
        result.push_str(part);
    }
    Ok(result)
}

pub(super) fn include_location(base: &str, href: &str) -> Result<String, CadenaOrigenError> {
    let href = href.trim();
    if href.is_empty() {
        return Err(CadenaOrigenError::InvalidLocation(href.to_owned()));
    }
    let joined;
    let location = if href.contains("://") || href.starts_with("//") {
        href
    } else if let Some(path) = href.strip_prefix('/') {
        let (host, _) = base
            .split_once('/')
            .ok_or_else(|| CadenaOrigenError::InvalidLocation(href.to_owned()))?;
        joined = format!("{host}/{path}");
        &joined
    } else if let Some((directory, _)) = base.rsplit_once('/') {
        joined = format!("{directory}/{href}");
        &joined
    } else {
        href
    };
    normalize(location)
}
