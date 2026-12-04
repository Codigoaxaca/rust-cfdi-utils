# Seguridad

## Reportar una vulnerabilidad

**No abras un issue público.** Repórtala de forma privada desde la pestaña
[Security](https://github.com/Codigoaxaca/rust-cfdi-utils/security/advisories/new) del
repositorio ("Report a vulnerability"). Incluye una descripción, la versión afectada y, si es
posible, un XML o código que reproduzca el problema. Responderemos lo antes posible y
publicaremos un aviso junto con la versión corregida.

Solo la versión publicada más reciente recibe correcciones de seguridad.

## Modelo de seguridad

`cfdiutils` está pensada para procesar CFDI **que no son de confianza** (por ejemplo, los que
suben tus usuarios o te envían tus proveedores). Estas son las protecciones que aplica y los
límites que debes conocer.

### Lectura de XML

- **Sin entidades externas (XXE) ni DTD.** El lector de nodos ignora el `DOCTYPE` y rechaza
  cualquier entidad que no sea una de las cinco predefinidas de XML; los demás analizadores
  (cadena de origen, XSD, consulta al SAT) rechazan cualquier documento con DTD. No hay forma de
  leer archivos ni de hacer peticiones de red desde el contenido de un XML, ni de provocar una
  expansión exponencial de entidades ("billion laughs").
- **Profundidad limitada.** `Node::from_xml` (y por lo tanto `Cfdi`, `Cleaner` y `validate`)
  rechaza documentos con más de `nodes::MAX_XML_DEPTH` (128) niveles de anidamiento, para que
  un XML malicioso no pueda agotar la pila y terminar el proceso.
- **Escritura segura.** Los valores de atributos y textos siempre se escapan. Los nombres de
  nodos y atributos se verifican al asignarlos y un nombre inválido provoca un *panic* en lugar
  de inyectar XML; si los nombres provienen de datos externos, verifícalos antes con
  `nodes::is_valid_xml_name`.

### Cadena de origen (XSLT)

- El motor XSLT es propio y solo implementa lo que usan las hojas del SAT: no tiene
  `document()`, `unparsed-text()`, `xsl:import`, funciones de extensión ni acceso a red.
  Una hoja no puede leer archivos.
- Las hojas se leen de las incluidas en el crate (`BundledXsltSource`, predeterminado) o de un
  directorio (`DirectoryXsltSource`). Las ubicaciones y los `xsl:include` se normalizan y no
  pueden salir de esa fuente: se rechazan `file://`, rutas absolutas, unidades de Windows y `..`
  que escape del dominio.
- La recursión de plantillas está limitada, por lo que una hoja no puede ciclarse
  indefinidamente.

### Descargas de recursos del SAT

- `XmlResolver` solo descarga de `www.sat.gob.mx` y `rdc.sat.gob.mx` (sin puerto, usuario,
  consulta ni fragmento) y **siempre por HTTPS**, aunque el XML declare `http://`. Un
  `xsi:schemaLocation` malicioso no puede usarse para hacer peticiones a otros servidores
  (SSRF) ni para escribir fuera del directorio de caché.
- El descargador predeterminado no sigue redirecciones y tiene tiempo límite.
- La caché local se considera de confianza: protege su directorio con los permisos adecuados.

### Llaves privadas

- Las llaves se descifran en memoria; la representación de depuración (`Debug`) de
  `PrivateKey` no muestra el secreto y las exportaciones PEM se devuelven en `Zeroizing` para
  borrarlas de la memoria al liberarlas.
- La contraseña y los archivos `.key` son responsabilidad de tu aplicación: no los guardes en
  el repositorio ni en registros (logs).

### Validación y autenticidad

Que un CFDI pase la validación no prueba que sea auténtico. El sello del emisor se verifica con
el certificado incluido en el propio XML, sin verificar que lo haya emitido el SAT. Para
aceptar un CFDI recibido exige que el sello del timbre (`TFDSELLO01`) se haya verificado con un
resolvedor configurado y consulta su estado en el SAT. Consulta
[docs/validar/validacion-cfdi.md](docs/validar/validacion-cfdi.md#autenticidad-qué-prueba-y-qué-no-prueba-la-validación).

### Código

- El crate prohíbe `unsafe` (`unsafe_code = "forbid"` en `Cargo.toml`).
- Las dependencias se revisan contra la base de datos de avisos de RustSec en CI.
