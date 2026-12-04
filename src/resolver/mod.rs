//! Resolución de esquemas, hojas de transformación y certificados del SAT.

mod resource;

use std::collections::HashSet;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use tempfile::{NamedTempFile, TempDir};
use thiserror::Error;

use resource::{ResourceKind, ResourceUrl};

/// Error al obtener un recurso del SAT.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ResolverError {
    /// La URL está fuera de las ubicaciones admitidas para recursos del SAT.
    #[error("URL de recurso del SAT no admitida: {0}")]
    InvalidUrl(String),

    /// El número de certificado debe contener exactamente 20 dígitos ASCII.
    #[error("el número de certificado del SAT debe contener 20 dígitos ASCII")]
    InvalidCertificateNumber,

    /// El recurso no está disponible en modo sin conexión.
    #[error("descarga desactivada para el recurso {0}")]
    Offline(String),

    /// El descargador no pudo recuperar el recurso.
    #[error("no se pudo descargar {url}: {message}")]
    Download {
        /// URL solicitada.
        url: String,
        /// Detalle del fallo de descarga.
        message: String,
    },

    /// El recurso descargado o almacenado contiene XML que no se puede procesar.
    #[error("recurso XML inválido en {url}: {message}")]
    InvalidXml {
        /// URL del recurso.
        url: String,
        /// Detalle del fallo de lectura.
        message: String,
    },

    /// No se pudo acceder al almacenamiento local.
    #[error("no se pudo acceder a {path:?}: {source}")]
    Io {
        /// Ruta afectada.
        path: PathBuf,
        /// Error del sistema de archivos.
        #[source]
        source: io::Error,
    },
}

impl ResolverError {
    fn io(path: &Path, source: io::Error) -> Self {
        Self::Io {
            path: path.to_owned(),
            source,
        }
    }
}

/// Obtiene los bytes de un recurso mediante un transporte configurable.
pub trait Downloader {
    /// Descarga el contenido de la URL indicada.
    fn download(&self, url: &str) -> Result<Vec<u8>, ResolverError>;
}

/// Impide las descargas y permite utilizar exclusivamente los recursos locales.
#[derive(Debug, Default, Clone, Copy)]
pub struct OfflineDownloader;

impl Downloader for OfflineDownloader {
    fn download(&self, url: &str) -> Result<Vec<u8>, ResolverError> {
        Err(ResolverError::Offline(url.to_owned()))
    }
}

/// Descarga bloqueante de recursos del SAT mediante HTTP o HTTPS.
#[cfg(feature = "http")]
#[derive(Debug, Clone)]
pub struct UreqDownloader {
    agent: ureq::Agent,
}

#[cfg(feature = "http")]
impl UreqDownloader {
    /// Crea un descargador con un tiempo límite total por petición.
    pub fn new(timeout: std::time::Duration) -> Self {
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(timeout))
            .max_redirects(0)
            .user_agent(concat!("cfdiutils/", env!("CARGO_PKG_VERSION")))
            .build();
        Self {
            agent: config.into(),
        }
    }
}

#[cfg(feature = "http")]
impl Default for UreqDownloader {
    fn default() -> Self {
        Self::new(std::time::Duration::from_secs(30))
    }
}

#[cfg(feature = "http")]
impl Downloader for UreqDownloader {
    fn download(&self, url: &str) -> Result<Vec<u8>, ResolverError> {
        let resource = ResourceUrl::parse(url)?;
        let error = |message| ResolverError::Download {
            url: url.to_owned(),
            message,
        };
        let mut response = self
            .agent
            .get(resource.as_str())
            .call()
            .map_err(|source| error(source.to_string()))?;
        if !response.status().is_success() {
            return Err(error(format!("respuesta HTTP {}", response.status())));
        }
        response
            .body_mut()
            .read_to_vec()
            .map_err(|source| error(source.to_string()))
    }
}

enum Cache {
    Persistent(PathBuf),
    Temporary(Mutex<Vec<TempDir>>),
}

/// Busca recursos del SAT en el disco y obtiene los que faltan con un descargador.
///
/// En la caché, cada URL corresponde a una ruta con el dominio como primer
/// componente. HTTP y HTTPS comparten la misma entrada.
///
/// # Seguridad
///
/// - Solo admite recursos de `www.sat.gob.mx` y `rdc.sat.gob.mx`, sin puerto, usuario,
///   consulta ni fragmento, y con segmentos de ruta restringidos a `[A-Za-z0-9._-]`: un XML
///   no puede hacer que se descargue otra URL ni que se escriba fuera del directorio de caché.
/// - Las descargas se hacen siempre por HTTPS aunque el documento declare `http://`.
/// - El descargador predeterminado no sigue redirecciones.
pub struct XmlResolver {
    cache: Cache,
    downloader: Box<dyn Downloader + Send + Sync>,
}

impl Default for XmlResolver {
    fn default() -> Self {
        match dirs::cache_dir() {
            Some(dir) => Self::new(dir.join("cfdiutils")),
            None => Self::without_cache(),
        }
    }
}

impl XmlResolver {
    /// Configura el directorio local con el descargador predeterminado.
    ///
    /// Con la feature `http` usa `UreqDownloader`. Sin ella, usa
    /// [`OfflineDownloader`].
    pub fn new(cache_dir: impl Into<PathBuf>) -> Self {
        Self {
            cache: Cache::Persistent(cache_dir.into()),
            downloader: default_downloader(),
        }
    }

    /// Utiliza exclusivamente los archivos que ya contiene el directorio.
    pub fn offline(cache_dir: impl Into<PathBuf>) -> Self {
        Self::new(cache_dir).with_downloader(OfflineDownloader)
    }

    /// Descarga cada recurso de nuevo en cada llamada.
    ///
    /// Las rutas devueltas apuntan a directorios temporales que se eliminan al
    /// destruir el resolvedor. Los certificados se descargan directamente a memoria.
    pub fn without_cache() -> Self {
        Self {
            cache: Cache::Temporary(Mutex::default()),
            downloader: default_downloader(),
        }
    }

    /// Sustituye el descargador predeterminado por el indicado.
    pub fn with_downloader(mut self, downloader: impl Downloader + Send + Sync + 'static) -> Self {
        self.downloader = Box::new(downloader);
        self
    }

    /// Devuelve el directorio de caché persistente, si se configuró uno.
    pub fn cache_dir(&self) -> Option<&Path> {
        match &self.cache {
            Cache::Persistent(dir) => Some(dir),
            Cache::Temporary(_) => None,
        }
    }

    /// Obtiene el recurso y devuelve su ruta local.
    ///
    /// Para XSD y XSLT también obtiene sus dependencias y localiza las rutas
    /// de las referencias para que los archivos se puedan usar sin conexión.
    pub fn resolve(&self, url: &str) -> Result<PathBuf, ResolverError> {
        let (_, mut paths) = self.resolve_resources([url], None)?;
        Ok(paths.pop().expect("se resolvió un recurso"))
    }

    /// Obtiene los bytes del certificado publicado por el SAT para el número indicado.
    pub fn resolve_sat_certificate(&self, no_certificado: &str) -> Result<Vec<u8>, ResolverError> {
        let url = certificate_url(no_certificado)?;
        match self.cache_dir() {
            Some(_) => {
                let path = self.resolve(&url)?;
                fs::read(&path).map_err(|source| ResolverError::io(&path, source))
            }
            None => self.downloader.download(&url),
        }
    }

    #[cfg(feature = "xsd")]
    pub(crate) fn resolve_schemas<'a>(
        &self,
        urls: impl IntoIterator<Item = &'a str>,
    ) -> Result<(PathBuf, Vec<PathBuf>), ResolverError> {
        self.resolve_resources(urls, Some(ResourceKind::Xsd))
    }

    fn resolve_resources<'a>(
        &self,
        urls: impl IntoIterator<Item = &'a str>,
        kind: Option<ResourceKind>,
    ) -> Result<(PathBuf, Vec<PathBuf>), ResolverError> {
        let resources = urls
            .into_iter()
            .map(ResourceUrl::parse)
            .collect::<Result<Vec<_>, _>>()?;
        match &self.cache {
            Cache::Persistent(dir) => self.materialize(dir, resources, kind),
            Cache::Temporary(dirs) => {
                let dir = tempfile::tempdir()
                    .map_err(|source| ResolverError::io(&std::env::temp_dir(), source))?;
                let resolved = self.materialize(dir.path(), resources, kind)?;
                dirs.lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .push(dir);
                Ok(resolved)
            }
        }
    }

    fn materialize(
        &self,
        root: &Path,
        resources: Vec<ResourceUrl>,
        kind: Option<ResourceKind>,
    ) -> Result<(PathBuf, Vec<PathBuf>), ResolverError> {
        let paths = resources.iter().map(|url| root.join(url.path())).collect();
        let mut pending: Vec<_> = resources
            .into_iter()
            .map(|url| {
                let kind = kind.unwrap_or_else(|| url.kind());
                (url, kind)
            })
            .collect();
        let mut visited = HashSet::new();
        let mut writes = Vec::new();

        while let Some((url, kind)) = pending.pop() {
            let path = root.join(url.path());
            if !visited.insert(path.clone()) {
                continue;
            }

            let (bytes, cached) = match fs::read(&path) {
                Ok(bytes) => (bytes, true),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    (self.downloader.download(&url.download_url())?, false)
                }
                Err(error) => return Err(ResolverError::io(&path, error)),
            };
            let (replacement, dependencies) = kind.inspect(&url, &bytes, cached)?;
            pending.extend(dependencies.into_iter().map(|dep| (dep, kind)));
            if let Some(replacement) = replacement {
                writes.push((path, replacement));
            } else if !cached {
                writes.push((path, bytes));
            }
        }

        // Primero se verifica el grafo completo y luego se publican archivos
        // completos. Una nueva llamada comprueba también las dependencias en caché.
        for (path, bytes) in writes.into_iter().rev() {
            write_resource(&path, &bytes)?;
        }
        Ok((root.to_owned(), paths))
    }
}

fn default_downloader() -> Box<dyn Downloader + Send + Sync> {
    #[cfg(feature = "http")]
    {
        Box::new(UreqDownloader::default())
    }
    #[cfg(not(feature = "http"))]
    {
        Box::new(OfflineDownloader)
    }
}

fn certificate_url(number: &str) -> Result<String, ResolverError> {
    crate::certificado::SatCertificateNumber::new(number)
        .map(|number| number.remote_url())
        .map_err(|_| ResolverError::InvalidCertificateNumber)
}

fn write_resource(path: &Path, bytes: &[u8]) -> Result<(), ResolverError> {
    let parent = path
        .parent()
        .expect("la ruta de un recurso contiene su dominio");
    fs::create_dir_all(parent).map_err(|source| ResolverError::io(parent, source))?;
    let mut file =
        NamedTempFile::new_in(parent).map_err(|source| ResolverError::io(parent, source))?;
    file.write_all(bytes)
        .map_err(|source| ResolverError::io(path, source))?;
    file.persist(path)
        .map_err(|error| ResolverError::io(path, error.error))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segmenta_el_numero_de_certificado() {
        assert_eq!(
            certificate_url("00001000000406258094").unwrap(),
            "https://rdc.sat.gob.mx/rccf/000010/000004/06/25/80/00001000000406258094.cer",
        );
        for number in ["", "0000100000040625809", "0000100000040625809a", "１２３"] {
            assert!(matches!(
                certificate_url(number),
                Err(ResolverError::InvalidCertificateNumber)
            ));
        }
    }
}
