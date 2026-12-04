# Validación de CFDI 4.0

`CfdiValidator40::new()` valida un CFDI recibido. Usa el XML original para reconstruir la cadena de origen y verificar el sello del emisor. Si hay timbre, también comprueba su versión y verifica el sello del SAT cuando cuenta con el certificado correspondiente.

```rust,no_run
use cfdiutils::validate::{CfdiValidator40, Status};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let xml = std::fs::read_to_string("recibido.xml")?;
    let resultados = CfdiValidator40::new().validate_xml(&xml)?;

    for resultado in resultados.errors().chain(resultados.warnings()) {
        eprintln!("{resultado}");
    }
    let sello_verificado = resultados
        .get("SELLO08")
        .is_some_and(|resultado| resultado.status == Status::Ok);
    println!("Sello del emisor verificado: {sello_verificado}");
    Ok(())
}
```

Para un comprobante creado, ejecuta `CfdiValidator40::created().validate_xml(&xml)` sobre el XML **ya sellado**, antes de solicitar el timbre. Este perfil comprueba el sello del emisor, las reglas del comprobante, la conciliación de importes y Pagos 2.0 cuando aplica. Ambos perfiles ofrecen `validate(&cfdi)` si el comprobante ya está en un `Cfdi`.

El ejemplo ejecutable admite un CFDI recibido o creado y una caché offline opcional.

```sh
cargo run --example validar -- recibido.xml
cargo run --features xsd --example validar -- --creado sellado.xml recursos-sat
```

## Obtener e interpretar los resultados

`validate_xml` devuelve un `Err` si no puede leer el documento XML. Los incumplimientos de un XML que sí pudo leer aparecen en `Asserts` y se consultan por código con `get`, se recorren con `iter` o se filtran con `errors`, `warnings` y `by_status`. Cada código tiene título, estado y explicación cuando hay detalles disponibles. `has_errors()` y `has_warnings()` permiten consultar la colección sin recorrerla manualmente.

| Estado | Significado |
| --- | --- |
| `Ok` | La comprobación se ejecutó y se cumple. |
| `Error` | La comprobación detectó un incumplimiento. |
| `Warning` | El resultado requiere revisión. Por ejemplo, falló una descarga. |
| `None` | La comprobación quedó pendiente o su condición no aplica. |

Si la definición del XML o la validación XSD detecta un error, `must_stop()` indica que se interrumpió la secuencia. Los códigos de etapas posteriores estarán ausentes. Si necesitas confirmar que un sello se verificó, comprueba `Status::Ok` en su código. En un CFDI recibido sin timbre, `TFDVERSION01` y `TFDSELLO01` quedan en `None`.

## Resolver de recursos del SAT

El sello del emisor se verifica sin conexión usando el CSD del XML y los XSLT empaquetados. Para comprobar el sello del timbre y el esquema, configura un `XmlResolver`. `XmlResolver::offline` usa exclusivamente la caché de disco. `XmlResolver::new` también puede descargar recursos faltantes con la feature `http`, habilitada por defecto. Los recursos ausentes en modo offline dejan la comprobación pendiente. Un error de descarga genera un aviso y permite ejecutar las demás reglas.

```rust,no_run
use cfdiutils::resolver::XmlResolver;
use cfdiutils::validate::CfdiValidator40;

let offline = CfdiValidator40::new().with_resolver(XmlResolver::offline("recursos-sat"));
let con_red = CfdiValidator40::new().with_resolver(XmlResolver::new("recursos-sat"));
```

Activa la feature `xsd` para ejecutar `XSD01`. También se necesita configurar un resolver que pueda obtener los esquemas. La estructura de la caché y la configuración para usar un espejo se describen en la [documentación del resolver](../componentes/xml-resolver.md) y en la [guía de validación XSD](validacion-xsd.md).

## Autenticidad: qué prueba y qué no prueba la validación

Que un CFDI pase la validación **no demuestra por sí solo que sea auténtico**:

- El sello del emisor (`SELLO08`) se verifica con el certificado que viene **dentro del mismo
  XML**. La librería comprueba que el RFC y las fechas del certificado coincidan con el
  comprobante, pero no que el certificado haya sido emitido por el SAT. Cualquiera puede
  generar un certificado propio con el RFC de otra persona y producir un sello "válido".
- Lo que prueba que el comprobante pasó por el SAT es el **sello del timbre** (`TFDSELLO01`),
  que se verifica con el certificado del SAT descargado de `rdc.sat.gob.mx` por HTTPS. Sin un
  resolvedor configurado esa comprobación **no se ejecuta** y queda en `Status::None`, no en
  error.

Para aceptar CFDI recibidos (por ejemplo, para deducir gastos o pagar facturas):

1. Configura un resolvedor (`with_resolver`) y exige que `TFDSELLO01` esté en `Status::Ok`.
2. Consulta el estado en el SAT ([estado-sat](../componentes/estado-sat.md)): un CFDI
   correctamente timbrado puede estar cancelado.

```rust,no_run
use cfdiutils::resolver::XmlResolver;
use cfdiutils::validate::{CfdiValidator40, Status};

let xml = std::fs::read_to_string("recibido.xml")?;
let validator = CfdiValidator40::new().with_resolver(XmlResolver::default());
let asserts = validator.validate_xml(&xml)?;
let timbre_autentico = asserts
    .get("TFDSELLO01")
    .is_some_and(|assert| assert.status == Status::Ok);
let aceptable = !asserts.has_errors() && timbre_autentico;
# let _ = aceptable;
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Opciones y alcance

- `ValidationOptions` permite fijar el instante de referencia (`reference_time`, un `jiff::Timestamp`), la zona horaria del lugar de emisión (`issuance_time_zone`, un `jiff::tz::TimeZone`) y la tolerancia de `FECHA02` (`date_tolerance`). Por defecto se usan el instante de validación, `America/Mexico_City` (UTC−06:00 fijo si el sistema no tiene la base de zonas horarias) y cinco minutos. Configura la zona correspondiente cuando el comprobante se emite en otra región, por ejemplo `TimeZone::get("America/Tijuana")`.
- Los controles de decimales y sumas conocen MXN, USD, EUR y XXX. `additional_currency` admite una moneda adicional mediante `CurrencyDecimals::new`. Los controles que requieren conocer los decimales quedan pendientes si la moneda carece de configuración.
- Para armar otra secuencia, implementa `Validator`, agrégalo a `MultiValidator` y ejecútala con el `Node` y un `ValidationContext` que conserve el XML original.
- La validación criptográfica comprueba los sellos y su correspondencia con el XML, además de los datos y fechas del CSD incorporado. El estado del CFDI, la confianza de la cadena de certificados, la revocación y la consulta de listas del SAT quedan fuera de estos perfiles.

El [catálogo de validaciones](validaciones-40.md) describe los códigos, las reglas aplicadas y el alcance de Pagos 2.0.
