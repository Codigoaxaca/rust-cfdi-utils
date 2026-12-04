# Cadena de origen

La cadena de origen es el texto que las hojas XSLT del SAT obtienen de un
documento XML. Las hojas determinan qué datos entran en la cadena, en qué orden
y cómo se separan. Al sellar un CFDI se firma esta secuencia exacta de bytes con
la llave privada del certificado de sello digital. El Timbre Fiscal Digital
(TFD) tiene su propia cadena.

## Generar la cadena

`CadenaOrigenBuilder::new()` usa las hojas incluidas en el crate.
`build_for_document` elige la hoja por el nombre y el espacio de nombres de la
raíz y por su atributo de versión. Admite CFDI 3.2, 3.3 y 4.0, Retenciones 1.0
y 2.0 y TFD 1.0 y 1.1. El resultado es texto UTF-8 y se puede entregar al
firmador con `as_bytes()`.

```rust,no_run
use cfdiutils::cadena_origen::CadenaOrigenBuilder;

fn main() -> cfdiutils::Result<()> {
    let xml = std::fs::read_to_string("factura.xml")?;
    let builder = CadenaOrigenBuilder::new();
    let cadena = builder.build_for_document(&xml)?;
    let bytes_para_firmar = cadena.as_bytes();
    assert!(bytes_para_firmar.starts_with(b"||"));
    Ok(())
}
```

Para elegir explícitamente la hoja, use `builder.build(&xml, ubicación)`.
`CfdiDefaultLocations` ofrece las ubicaciones oficiales de las versiones
detectadas automáticamente. El mismo constructor puede reutilizarse entre
documentos e hilos. Cada hoja se compila al primer uso y su compilación se
comparte entre las hojas que la incluyen.

Use `build_tfd(&xml)` para generar la cadena de un timbre independiente o para
extraer el timbre de `Complemento` en un CFDI. El timbre extraído conserva sus
espacios de nombres y se transforma como documento independiente. Para usar
otra fuente XSLT con el timbre, llame a `builder.build_tfd(&xml)`.

```rust
use cfdiutils::cadena_origen::{CadenaOrigenError, build_tfd};

fn cadena_del_timbre(factura: &str) -> Result<String, CadenaOrigenError> {
    build_tfd(factura)
}
```

## Usar un espejo local o hojas propias

`DirectoryXsltSource` lee archivos con la estructura `host/ruta`, como la
carpeta `resources` de un checkout de `phpcfdi/resources-sat-xml`. Tanto
`http://www.sat.gob.mx/sitio_internet/…` como
`https://www.sat.gob.mx/sitio_internet/…` corresponden al mismo archivo bajo
`www.sat.gob.mx/sitio_internet/…`. Los `include` relativos se resuelven desde
la hoja que los declara. La transformación se realiza sin conexiones de red.

```rust
use cfdiutils::cadena_origen::{
    CadenaOrigenBuilder, CadenaOrigenError, CfdiDefaultLocations, DirectoryXsltSource,
};

fn cadena_con_espejo(xml: &str, recursos: &std::path::Path) -> Result<String, CadenaOrigenError> {
    let builder = CadenaOrigenBuilder::with_source(DirectoryXsltSource::new(recursos));
    builder.build(xml, CfdiDefaultLocations::XSLT_40)
}
```

La fuente debe contener la hoja principal y las inclusiones que requiere.
También puede implementar `XsltSource` para suministrar las hojas desde otra
ubicación. El constructor pide a la fuente claves normalizadas sin esquema.
Cree un constructor nuevo después de actualizar los archivos del espejo.

## Subconjunto XSLT y XPath

El espejo incluido contiene las 74 hojas `.xsl` y `.xslt` de la revisión
`be6963fcb22425dc6055634e0b8dfd5cee50021d` de
`phpcfdi/resources-sat-xml`. Las hojas conservan su contenido y ubicación.
El censo incluyó 433 plantillas y 162 declaraciones `xsl:include`. Las
hojas que declaran XSLT 2.0 se ejecutan con el subconjunto de XSLT 1.0 que
usan sus instrucciones.

| Área | Funciones disponibles |
| --- | --- |
| Hojas | `xsl:stylesheet`, `xsl:transform`, `xsl:include` y `xsl:output method="text"` en UTF-8. |
| Plantillas | `xsl:template` con `match`, `name` y `priority`. `xsl:apply-templates`, `xsl:call-template`, `xsl:param` y `xsl:with-param` con valores vacíos o `select`. |
| Control y texto | `xsl:for-each`, `xsl:if`, `xsl:choose`, `xsl:when`, `xsl:otherwise`, `xsl:value-of`, texto literal y `xsl:text`. |
| Rutas XPath | Contexto `.`, raíz `/`, pasos de hijo, atributo `@` y descendientes con `//`. Nombres sin prefijo o con prefijo, comodines y pruebas `node()`, `text()`, `comment()` y `processing-instruction()` sin argumentos. Los prefijos se resuelven en la hoja por URI. |
| Expresiones XPath | Variables y rutas desde variables, literales de cadena y números, paréntesis, igualdad `=`, comparación `<` y resta. Las funciones son `string`, `normalize-space`, `string-length`, `concat`, `substring`, `substring-after` y `translate`. |
| Patrones | `/`, nombres y pruebas de nodo, rutas con `/` y `//` y alternativas con `\|`. Se aplica la prioridad de XSLT 1.0. Cuando hay empate gana la última plantilla según el orden de inclusión. |

El motor elimina los nodos de texto que contienen solo espacios XML de la
hoja, con las excepciones de `xsl:text` y `xml:space="preserve"`. Las reglas
integradas recorren los hijos de un documento o elemento y copian el contenido
de texto y atributos seleccionados. `normalize-space` usa los cuatro
caracteres de espacio de XML.

Para una hoja propia, declare la salida de texto y use las instrucciones de la
tabla. Las expresiones fuera del subconjunto, como los predicados y
`document()`, producen un `CadenaOrigenError`. También producen errores las
inclusiones circulares, las dependencias ausentes y los límites de
anidamiento. La detección de la hoja utiliza el XML de entrada y los
espacios de nombres. La validación contra los esquemas XSD corresponde a
un paso independiente.

## Referencias de prueba

Las pruebas comparan los resultados byte por byte con las salidas guardadas
de `xsltproc`. Los XML sintéticos cubren las plantillas de los complementos
incluidos desde CFDI 3.3, CFDI 4.0 y Retenciones 2.0, con casos de atributos
opcionales, espacios múltiples y elementos sin plantilla. Si `xsltproc`
está disponible, se repite la comparación directamente. Para regenerar los
XML sintéticos y las referencias, ejecute
`python3 tests/assets/cadena_origen/generate.py` desde el repositorio.
