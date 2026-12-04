# Cambios

Todos los cambios notables de este proyecto se documentan en este archivo.
El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto usa
[versionado semántico](https://semver.org/lang/es/).

## [Sin publicar]

### Seguridad

- `Node::from_xml` rechaza documentos con más de 128 niveles de anidamiento
  (`nodes::MAX_XML_DEPTH`); antes un XML muy anidado podía agotar la pila y terminar el proceso.
- Los nombres de nodos y atributos inválidos provocan un *panic* también en compilaciones
  *release*, en lugar de escribir XML inyectado.
- `XmlResolver` descarga siempre por HTTPS aunque el documento declare `http://`.
- Pruebas de seguridad (XXE, lectura de archivos desde XSLT, SSRF, profundidad, inyección),
  `SECURITY.md` y revisión de avisos y licencias con `cargo-deny` en CI.

## [0.1.0]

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
  (`async`).
- `xsd`: validación contra los esquemas del SAT en Rust puro (feature `xsd`).
- `resolver`: caché local de XSD, XSLT y certificados del SAT.
- `cfdi`, `quickreader`, `cleaner`, `nodes`, `sumas` y `utils` para leer, limpiar y calcular.
