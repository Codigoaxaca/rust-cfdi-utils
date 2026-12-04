# Recursos del SAT en caché local

El SAT publica esquemas XSD, hojas de transformación XSLT y certificados CER. `XmlResolver` busca cada recurso en disco y usa su descargador si falta un archivo. Para los esquemas y las hojas XSLT, también obtiene las dependencias recursivamente y convierte sus referencias en rutas relativas locales.

## Configurar la caché

`XmlResolver::default()` usa el directorio de caché del usuario, bajo `cfdiutils`. En Linux suele ser `~/.cache/cfdiutils` y en macOS `~/Library/Caches/cfdiutils`. Las URLs HTTP y HTTPS comparten la misma entrada. Por ejemplo, el esquema CFDI 4.0 se guarda en `www.sat.gob.mx/sitio_internet/cfd/4/cfdv40.xsd` dentro de la caché.

`XmlResolver::new` permite elegir otro directorio. Los archivos permanecen ahí hasta que los elimines. Para actualizar un conjunto de esquemas, elimina los archivos correspondientes y sus dependencias. El resolver obtiene las copias faltantes la siguiente vez que se usan.

`XmlResolver::without_cache()` descarga cada recurso al solicitarlo. Las rutas que devuelve apuntan a directorios temporales que duran hasta que se destruya el resolvedor. En este modo, los certificados se devuelven directamente en memoria.

## Usar un espejo sin conexión

El espejo de PhpCfdi ya contiene las dependencias con rutas relativas. Usa la carpeta `resources` del espejo, que contiene el subdirectorio `www.sat.gob.mx`. [Recursos XML del SAT de PhpCfdi](https://github.com/phpcfdi/resources-sat-xml).

```rust,no_run
use cfdiutils::resolver::XmlResolver;

fn main() -> cfdiutils::Result<()> {
    let resolver = XmlResolver::offline("/ruta/resources-sat-xml/resources");
    let ruta = resolver.resolve("http://www.sat.gob.mx/sitio_internet/cfd/4/cfdv40.xsd")?;
    println!("{}", ruta.display());
    Ok(())
}
```

`XmlResolver::offline` devuelve un error si falta un recurso. También puedes compilar el crate con `default-features = false` para omitir el descargador HTTP integrado.

Con la feature `http`, habilitada por defecto, el descargador usa `ureq`, un límite total de 30 segundos por petición y el agente de usuario `cfdiutils/<versión>`. Puedes cambiar el tiempo con `UreqDownloader::new` o instalar un objeto que implemente `Downloader` con `with_downloader`. La descarga HTTPS usa TLS 1.3 con Rustls y un proveedor criptográfico en Rust. Las dependencias de ese proveedor requieren Rust 1.87 o posterior.

El resolver admite URLs HTTP y HTTPS de `www.sat.gob.mx` y `rdc.sat.gob.mx`. Usa rutas de recursos sin credenciales, consultas ni fragmentos. Los componentes de las rutas admiten letras ASCII, dígitos, puntos, guiones y guiones bajos. Los esquemas y las hojas deben estar en UTF-8.

## Obtener el certificado de un timbre

Pasa el atributo `NoCertificadoSAT` del `TimbreFiscalDigital`, con sus 20 dígitos y ceros iniciales. El resolver construye la URL de `rdc.sat.gob.mx`, guarda el certificado en la caché configurada y devuelve sus bytes.

```rust,no_run
use cfdiutils::resolver::XmlResolver;

fn main() -> cfdiutils::Result<()> {
    let resolver = XmlResolver::default();
    let certificado = resolver.resolve_sat_certificate("00001000000406258094")?;
    println!("Certificado de {} bytes", certificado.len());
    Ok(())
}
```
