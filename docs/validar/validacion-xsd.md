# Validación de CFDI contra esquemas XSD

Habilita la feature `xsd` para validar la estructura y los valores de un CFDI mediante sus esquemas XSD 1.0.

```toml
[dependencies]
cfdiutils = { version = "0.1", features = ["xsd"] }
```

El motor `xsd-schema` está escrito en Rust y usa el toolchain del proyecto en macOS y Linux. La feature `xsd` funciona sin instalar libxml2 ni paquetes de desarrollo adicionales. Para un binario sin el descargador de red, añade `default-features = false` a la dependencia de `cfdiutils`. [xsd-schema en crates.io](https://crates.io/crates/xsd-schema).

## Validar un CFDI con el espejo del SAT

```rust,no_run
use cfdiutils::resolver::XmlResolver;
use cfdiutils::xsd::SchemaValidator;

fn main() -> cfdiutils::Result<()> {
    let resolver = XmlResolver::offline("/ruta/resources-sat-xml/resources");
    let mut validator = SchemaValidator::new(resolver);
    let xml = std::fs::read_to_string("factura.xml")?;

    let diagnostics = validator.validate(&xml)?;
    for diagnostic in &diagnostics {
        eprintln!("Línea {} — {}", diagnostic.line, diagnostic.message);
    }
    if diagnostics.is_empty() {
        println!("El CFDI cumple los esquemas referenciados.");
    }
    Ok(())
}
```

El validador lee los pares de espacio de nombres y URL en `xsi:schemaLocation` de todos los elementos. Esto incluye las referencias del `TimbreFiscalDigital` en su propio nodo y las de complementos como Pagos 2.0. Usa el prefijo que el XML haya vinculado a `http://www.w3.org/2001/XMLSchema-instance`. El resolver obtiene los XSD y el validador los importa en un esquema en memoria.

Una lista vacía indica que el XML cumple los esquemas cargados. Cada diagnóstico contiene una línea empezando en uno y un mensaje. Los diagnósticos del motor incluyen el código de la restricción XSD y su detalle original. Las ubicaciones incompletas, los recursos faltantes y los errores de compilación se devuelven como `XsdError`.

Una instancia reutiliza el último conjunto de esquemas compilado mientras coincidan las ubicaciones. Crea una nueva instancia tras actualizar o sustituir los archivos de la caché. La validez XSD cubre los tipos, valores y la estructura que definen los esquemas. El sello del emisor, el sello del SAT y las reglas de negocio se verifican por separado.

Para permitir descargas, crea el validador con `XmlResolver::default()` o con `XmlResolver::new("/ruta/a/cache")` y conserva la feature `http`. La guía del resolver explica cómo preparar el espejo y elegir el modo de almacenamiento. [Configuración del resolver](../componentes/xml-resolver.md).

## Probar con el espejo local

```sh
CFDIUTILS_TEST_SAT_RESOURCES=/ruta/resources-sat-xml/resources cargo test --features xsd
```
