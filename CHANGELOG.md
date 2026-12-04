# Cambios

Todos los cambios notables de este proyecto se documentan en este archivo.
El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto usa
[versionado semántico](https://semver.org/lang/es/).

## [Sin publicar]

## [0.1.0] - 2026-12-03

Primera versión.

### Agregado

- `creator`: `CfdiCreator40` y `RetencionesCreator20` para crear, sumar, sellar y validar
  comprobantes.
- `elements`: elementos tipados generados de los XSD del SAT para CFDI 4.0, Timbre Fiscal
  Digital 1.1, Retenciones 2.0 y 44 complementos vigentes, con métodos para agregar hijos en el
  orden del esquema y metadatos de cada atributo.
- `certificado`: lectura de certificados y llaves privadas del SAT (DER/PEM, cifradas), firma y
  verificación, número de certificado y datos del titular.
- `cadena_origen`: intérprete XSLT 1.0 en Rust con las hojas oficiales del SAT incluidas.
- `validate`: validaciones de CFDI 4.0 recibidos y creados (estructura, Anexo 20, sumas,
  sellos, timbre, Pagos 2.0 y XSD).
- `consulta_sat`: consulta del estado de un CFDI en el SAT, síncrona (`http`) y asíncrona
  (`async`). Los enumerados de la respuesta son `#[non_exhaustive]`.
- `xsd`: validación contra los esquemas del SAT en Rust puro (feature `xsd`).
- `resolver`: caché local de XSD, XSLT y certificados del SAT.
- `cfdi`, `quickreader`, `cleaner`, `nodes`, `sumas` y `utils` para leer, limpiar y calcular.
- Fechas con [jiff](https://docs.rs/jiff): vigencia de certificados como `jiff::Timestamp`,
  zona horaria de emisión configurable en `ValidationOptions` (`America/Mexico_City` por
  defecto) y atributos a partir de `jiff::civil::DateTime`, `jiff::ZonedDateTime` y
  `jiff::civil::Date`.

### Seguridad

- No se resuelven entidades externas ni DTD, y el motor XSLT no tiene funciones para leer
  archivos (`document()`, `unparsed-text()`); los `xsl:include` no salen del directorio de hojas.
- `Node::from_xml` rechaza documentos con más de 128 niveles de anidamiento
  (`nodes::MAX_XML_DEPTH`) para que un XML malicioso no agote la pila.
- Los nombres de nodos y atributos inválidos provocan un *panic* en lugar de escribir XML
  inyectado; los valores siempre se escapan.
- `XmlResolver` solo descarga recursos de los servidores del SAT, siempre por HTTPS y sin seguir
  redirecciones.
- Pruebas de seguridad, `SECURITY.md` y revisión de avisos y licencias con `cargo-deny` en CI.

[Sin publicar]: https://github.com/Codigoaxaca/rust-cfdi-utils/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Codigoaxaca/rust-cfdi-utils/releases/tag/v0.1.0
