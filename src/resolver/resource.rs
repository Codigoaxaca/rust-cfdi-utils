use std::path::{Path, PathBuf};
use std::str;

use roxmltree::Document;
use url::Url;

use super::ResolverError;

const XSD: &str = "http://www.w3.org/2001/XMLSchema";
const XSLT: &str = "http://www.w3.org/1999/XSL/Transform";
const XML: &str = "http://www.w3.org/XML/1998/namespace";
const CACHE_ORIGIN: &str = "https://cache.invalid";

pub(super) struct ResourceUrl {
    url: Url,
    path: PathBuf,
}

impl ResourceUrl {
    pub(super) fn parse(location: &str) -> Result<Self, ResolverError> {
        let invalid = || ResolverError::InvalidUrl(location.to_owned());
        let url = Url::parse(location).map_err(|_| invalid())?;
        let host = url
            .host_str()
            .filter(|host| matches!(*host, "www.sat.gob.mx" | "rdc.sat.gob.mx"));
        if !matches!(url.scheme(), "http" | "https")
            || !url.username().is_empty()
            || url.password().is_some()
            || url.port().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
            || location.contains('\\')
        {
            return Err(invalid());
        }

        let mut path = PathBuf::from(host.ok_or_else(invalid)?);
        for segment in url.path_segments().ok_or_else(invalid)? {
            if segment.is_empty()
                || !segment
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
            {
                return Err(invalid());
            }
            path.push(segment);
        }
        Ok(Self { url, path })
    }

    pub(super) fn as_str(&self) -> &str {
        self.url.as_str()
    }

    /// URL que se descarga: siempre HTTPS, aunque el documento la declare con HTTP, para que
    /// nadie en la red pueda sustituir un esquema o certificado durante la descarga.
    pub(super) fn download_url(&self) -> String {
        let mut url = self.url.clone();
        if url.scheme() == "http" {
            url.set_scheme("https")
                .expect("http y https son esquemas especiales intercambiables");
        }
        url.into()
    }

    pub(super) fn path(&self) -> &Path {
        &self.path
    }

    pub(super) fn kind(&self) -> ResourceKind {
        let extension = self
            .path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or_default();
        if extension.eq_ignore_ascii_case("xsd") {
            ResourceKind::Xsd
        } else if extension.eq_ignore_ascii_case("xslt") || extension.eq_ignore_ascii_case("xsl") {
            ResourceKind::Xslt
        } else {
            ResourceKind::Binary
        }
    }

    fn dependency(&self, location: &str, cached: bool) -> Result<Self, ResolverError> {
        let invalid = || ResolverError::InvalidUrl(location.to_owned());
        if cached
            && !location.starts_with('/')
            && matches!(
                Url::parse(location),
                Err(url::ParseError::RelativeUrlWithoutBase)
            )
        {
            // Las rutas que ya son locales pueden cruzar entre los directorios
            // de los dos dominios admitidos dentro de una misma caché.
            let base = format!(
                "{CACHE_ORIGIN}/{}{}",
                self.url.host_str().unwrap_or_default(),
                self.url.path()
            );
            let target = Url::parse(&base)
                .and_then(|base| base.join(location))
                .map_err(|_| invalid())?;
            let local = target
                .as_str()
                .strip_prefix(CACHE_ORIGIN)
                .ok_or_else(invalid)?;
            return Self::parse(&format!("{}:/{local}", self.url.scheme()));
        }
        let target = self.url.join(location).map_err(|_| invalid())?;
        Self::parse(target.as_str())
    }

    fn relative_path_to(&self, dependency: &Self) -> String {
        let source = self.path.parent().unwrap_or(Path::new("")).components();
        let target = dependency.path.components();
        let common = source
            .clone()
            .zip(target.clone())
            .take_while(|(a, b)| a == b)
            .count();
        let mut relative = "../".repeat(source.skip(common).count());
        for component in target.skip(common) {
            if !relative.is_empty() && !relative.ends_with('/') {
                relative.push('/');
            }
            relative.push_str(&component.as_os_str().to_string_lossy());
        }
        relative
    }
}

#[derive(Clone, Copy)]
pub(super) enum ResourceKind {
    Xsd,
    Xslt,
    Binary,
}

impl ResourceKind {
    pub(super) fn inspect(
        self,
        source: &ResourceUrl,
        bytes: &[u8],
        cached: bool,
    ) -> Result<(Option<Vec<u8>>, Vec<ResourceUrl>), ResolverError> {
        let (namespace, attribute) = match self {
            Self::Xsd => (XSD, "schemaLocation"),
            Self::Xslt => (XSLT, "href"),
            Self::Binary => return Ok((None, Vec::new())),
        };

        let xml_error = |message| ResolverError::InvalidXml {
            url: source.as_str().to_owned(),
            message,
        };
        let xml = str::from_utf8(bytes)
            .map_err(|error| xml_error(format!("se esperaba XML en UTF-8 ({error})")))?;
        let document = Document::parse(xml).map_err(|error| xml_error(error.to_string()))?;
        let root = document.root_element();
        let valid_root = match self {
            Self::Xsd => root.has_tag_name((XSD, "schema")),
            Self::Xslt => {
                root.has_tag_name((XSLT, "stylesheet"))
                    || root.has_tag_name((XSLT, "transform"))
                    || root.attribute((XSLT, "version")).is_some()
            }
            Self::Binary => unreachable!(),
        };
        if !valid_root {
            return Err(xml_error(
                "la raíz del documento no corresponde al tipo de recurso".into(),
            ));
        }

        let mut changes = Vec::new();
        let mut dependencies = Vec::new();
        for node in root.children().filter(|node| node.is_element()) {
            let tag = node.tag_name();
            let directive = matches!(tag.name(), "import" | "include")
                || matches!(self, Self::Xsd) && tag.name() == "redefine";
            if tag.namespace() != Some(namespace) || !directive {
                continue;
            }
            let Some(location) = node.attribute_node(attribute) else {
                continue;
            };
            if node
                .ancestors()
                .any(|ancestor| ancestor.attribute((XML, "base")).is_some())
            {
                return Err(xml_error(
                    "las referencias con xml:base no se pueden localizar".into(),
                ));
            }

            let dependency = source.dependency(location.value().trim(), cached)?;
            let relative = source.relative_path_to(&dependency);
            if location.value() != relative {
                changes.push((location.range_value(), relative));
            }
            dependencies.push(dependency);
        }

        let replacement = if changes.is_empty() {
            None
        } else {
            let mut rewritten = String::with_capacity(xml.len());
            let mut start = 0;
            for (range, relative) in changes {
                rewritten.push_str(&xml[start..range.start]);
                rewritten.push_str(&relative);
                start = range.end;
            }
            rewritten.push_str(&xml[start..]);
            Some(rewritten.into_bytes())
        };
        Ok((replacement, dependencies))
    }
}
