# Consulta del estado de un CFDI en el SAT

El SAT cuenta con un web service para consultar el estado de un CFDI: si está
vigente o cancelado, si se puede cancelar y en qué va una solicitud de cancelación.

- Servicio: <https://consultaqr.facturaelectronica.sat.gob.mx/ConsultaCFDIService.svc>

Todo está en el módulo `cfdiutils::consulta_sat`:

| Elemento                                    | Para qué sirve                                          | Característica      |
|---------------------------------------------|---------------------------------------------------------|---------------------|
| `RequestParameters`                         | Datos del CFDI y expresión impresa (texto del QR)       | siempre             |
| `build_soap_request`, `parse_soap_response` | Mensajes SOAP para usar tu propio cliente HTTP          | siempre             |
| `WebService`                                | Cliente bloqueante (`ureq`)                             | `http` (por omisión) |
| `AsyncWebService`                           | Cliente asíncrono (`reqwest` con `rustls`)              | `async`             |
| `StatusResponse`                            | Respuesta del servicio, con textos originales y estados | siempre             |

## Instalación

```toml
[dependencies]
# Cliente bloqueante (característica `http`, activa por omisión)
cfdiutils = "0.1"

# Cliente asíncrono, sin el bloqueante
# cfdiutils = { version = "0.1", default-features = false, features = ["async"] }

# Sin acceso a red: sólo expresiones y mensajes SOAP
# cfdiutils = { version = "0.1", default-features = false }
```

## Datos que se requieren

El web service recibe la **expresión impresa**, es decir, el mismo texto que va en
el código QR de la representación impresa del CFDI. Se construye con:

| Dato           | CFDI 3.2 | CFDI 3.3 y 4.0       | Origen en el XML                                     |
|----------------|----------|----------------------|------------------------------------------------------|
| Versión        | sí       | sí                   | `Comprobante/@Version` (`version` en 3.2)            |
| RFC emisor     | sí       | sí                   | `Emisor/@Rfc` (`rfc` en 3.2)                         |
| RFC receptor   | sí       | sí                   | `Receptor/@Rfc` (`rfc` en 3.2)                       |
| Total          | sí       | sí                   | `Comprobante/@Total` (`total` en 3.2)                |
| UUID           | sí       | sí                   | `Complemento/TimbreFiscalDigital/@UUID`              |
| Sello          | no       | últimos 8 caracteres | `Comprobante/@Sello` (`sello` en 3.2)                |

### A partir del XML

```rust,no_run
use cfdiutils::consulta_sat::RequestParameters;

let xml = std::fs::read_to_string("cfdi.xml")?;
let parametros = RequestParameters::from_xml(&xml)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

### A partir de datos conocidos

```rust
use cfdiutils::consulta_sat::{RequestParameters, VersionCfdi};

let parametros = RequestParameters::new(
    VersionCfdi::V40,
    "EKU9003173C9",                         // RFC emisor, sin escapar
    "COSC8001137NA",                        // RFC receptor, sin escapar
    "1,234.5678",                           // total, puede llevar comas de millares
    "CEE4BE01-ADFA-4DEB-8421-ADD60F0BEDAC", // UUID
    "...23456789",                          // sello (bastan los últimos 8 caracteres)
)?;
# Ok::<(), cfdiutils::consulta_sat::ConsultaSatError>(())
```

Si la versión viene como texto: `"4.0".parse::<VersionCfdi>()?`.

## Texto del código QR

`expression()` devuelve el texto que debe codificarse en el código QR. Para generar
la imagen usa cualquier biblioteca de códigos QR (por ejemplo `qrcode`); `cfdiutils`
sólo produce el texto.

```rust
use cfdiutils::consulta_sat::{RequestParameters, VersionCfdi};

let parametros = RequestParameters::new(
    VersionCfdi::V40,
    "POT9207213D6",
    "DIM8701081LA",
    "2010.010000",
    "CEE4BE01-ADFA-4DEB-8421-ADD60F0BEDAC",
    "...XmE4/OAgdg==",
)?;

assert_eq!(
    parametros.expression(),
    "https://verificacfdi.facturaelectronica.sat.gob.mx/default.aspx\
     ?id=CEE4BE01-ADFA-4DEB-8421-ADD60F0BEDAC\
     &re=POT9207213D6&rr=DIM8701081LA&tt=2010.01&fe=/OAgdg=="
);
assert_eq!(
    parametros.with_version(VersionCfdi::V32).expression(),
    "?re=POT9207213D6&rr=DIM8701081LA&tt=0000002010.010000\
     &id=CEE4BE01-ADFA-4DEB-8421-ADD60F0BEDAC"
);
# Ok::<(), cfdiutils::consulta_sat::ConsultaSatError>(())
```

La operación inversa es `RequestParameters::from_expression`, útil para consultar un
CFDI a partir de un QR leído. Como las expresiones de 3.3 y 4.0 son idénticas, en
ese caso se asigna la versión 4.0.

```rust
use cfdiutils::consulta_sat::{RequestParameters, VersionCfdi};

let parametros = RequestParameters::from_expression(
    "?re=CTO021007DZ8&rr=XAXX010101000&tt=0000004685.000000\
     &id=80824F3B-323E-407B-8F8E-40D83FE2E69F",
)?;
assert_eq!(parametros.version(), VersionCfdi::V32);
assert_eq!(parametros.rfc_emisor(), "CTO021007DZ8");
# Ok::<(), cfdiutils::consulta_sat::ConsultaSatError>(())
```

### Reglas de cada versión

**CFDI 3.2**: `?re=…&rr=…&tt=…&id=…`

- El total ocupa 17 posiciones: 10 enteros, el punto y 6 decimales, rellenando con
  ceros a la izquierda: `0000001234.567800`.

**CFDI 3.3 y 4.0**:
`https://verificacfdi.facturaelectronica.sat.gob.mx/default.aspx?id=…&re=…&rr=…&tt=…&fe=…`

- El total tiene hasta 18 enteros y 6 decimales, sin ceros no significativos, pero
  conservando siempre al menos un entero y un decimal.
- `fe` son los últimos 8 caracteres del sello.

| Total       | `tt` en 3.3 y 4.0 | `tt` en 3.2         |
|-------------|-------------------|---------------------|
| `0`         | `0.0`             | `0000000000.000000` |
| `0.99`      | `0.99`            | `0000000000.990000` |
| `1`         | `1.0`             | `0000000001.000000` |
| `2010.01`   | `2010.01`         | `0000002010.010000` |
| `0.1234567` | `0.123457`        | `0000000000.123457` |

Los decimales excedentes se redondean (la mitad se aleja de cero).

**Caracteres especiales en el RFC**: el SAT usa escapes de XML, no de URL. Un `&` se
escribe `&amp;` (no `%26`) y la `Ñ` se deja igual. `expression()` lo hace por ti, así
que los RFC deben entregarse sin escapar.

## Consulta bloqueante

Requiere la característica `http`.

```rust,no_run
use std::time::Duration;
use cfdiutils::consulta_sat::{Config, RequestParameters, WebService};

let xml = std::fs::read_to_string("cfdi.xml")?;
let parametros = RequestParameters::from_xml(&xml)?;

let servicio = WebService::new(Config {
    timeout: Duration::from_secs(30),
    ..Config::default()
});
// o simplemente: let servicio = WebService::default();

let respuesta = servicio.consultar(&parametros)?;
println!("{}", respuesta.codigo_estatus_raw()); // S - Comprobante obtenido satisfactoriamente.
println!("{}", respuesta.estado());             // Vigente
println!("{}", respuesta.es_cancelable());      // Cancelable con aceptación
println!("{}", respuesta.estatus_cancelacion()); // (vacío)
println!("{}", respuesta.validacion_efos());    // 200
# Ok::<(), Box<dyn std::error::Error>>(())
```

También se puede consultar directamente el texto de un QR, sin interpretarlo, con
`servicio.consultar_expresion(texto)`.

Hay un ejemplo ejecutable: `cargo run --example estado_sat -- ruta/al/cfdi.xml`.

## Consulta asíncrona

Requiere la característica `async` y un entorno de ejecución Tokio.

```rust,no_run
use cfdiutils::consulta_sat::{AsyncWebService, Config, RequestParameters};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let xml = std::fs::read_to_string("cfdi.xml")?;
    let parametros = RequestParameters::from_xml(&xml)?;

    let servicio = AsyncWebService::new(Config::default())?;
    let respuesta = servicio.consultar(&parametros).await?;
    println!("{}", respuesta.estado());
    Ok(())
}
```

Ejemplo ejecutable:
`cargo run --example estado_sat_async --features async -- ruta/al/cfdi.xml`.

## Configuración

| Campo         | Valor por omisión                                                       |
|---------------|-------------------------------------------------------------------------|
| `service_url` | `https://consultaqr.facturaelectronica.sat.gob.mx/ConsultaCFDIService.svc` |
| `timeout`     | 10 segundos                                                             |

Los clientes incluidos respetan las variables de entorno de proxy habituales
(`HTTPS_PROXY`, etc.). Para otras necesidades (proxy explícito, TLS particular,
compartir conexiones) entrega tu propio agente con `WebService::with_agent`
(`ureq::Agent`) o `AsyncWebService::with_client` (`reqwest::Client`); en ambos casos
la URL y el tiempo de espera se siguen tomando de `Config`.

## Usar tu propio cliente HTTP

`build_soap_request` genera la petición y `parse_soap_response` interpreta la
respuesta. Ninguna de las dos usa la red y están disponibles aun sin las
características `http` y `async`.

```rust
use cfdiutils::consulta_sat::{
    Config, ConsultaSatError, RequestParameters, StatusResponse, VersionCfdi,
    build_soap_request, parse_soap_response,
};

/// Sustituye esta función por la llamada de tu cliente HTTP.
fn enviar(url: &str, encabezados: &[(&str, String)], cuerpo: &str) -> String {
#   let _ = (url, encabezados, cuerpo);
#   r#"<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/"><s:Body>
#   <ConsultaResponse xmlns="http://tempuri.org/"><ConsultaResult>
#   <CodigoEstatus>S - Comprobante obtenido satisfactoriamente.</CodigoEstatus>
#   <Estado>Vigente</Estado></ConsultaResult></ConsultaResponse></s:Body></s:Envelope>"#.to_owned()
    // POST `url` con `encabezados` y `cuerpo`; devuelve el cuerpo de la respuesta.
}

fn consultar(parametros: &RequestParameters) -> Result<StatusResponse, ConsultaSatError> {
    let peticion = build_soap_request(parametros, &Config::default());
    let respuesta = enviar(&peticion.url, &peticion.headers(), &peticion.body);
    parse_soap_response(&respuesta)
}
# let parametros = RequestParameters::new(VersionCfdi::V40, "A", "B", "1", "C", "D")?;
# assert!(consultar(&parametros)?.is_vigente());
# Ok::<(), ConsultaSatError>(())
```

Un error SOAP (`Fault`) suele llegar con estado HTTP 500: entrega el cuerpo a
`parse_soap_response` aun cuando el estado no sea exitoso para obtener
`ConsultaSatError::SoapFault`.

## Datos que entrega la consulta

Cada dato de `StatusResponse` se puede leer como texto original (`estado_raw()`) o
como enumerado (`estado()`). Al interpretar no se distinguen acentos, mayúsculas,
espacios repetidos ni el punto final, y cualquier valor no previsto se conserva en la
variante `Desconocido(String)`.

### `CodigoEstatus` → `CodigoEstatus`

Se refiere a la solicitud de información, no al CFDI.

| Texto del SAT                                         | Variante                  |
|-------------------------------------------------------|---------------------------|
| `S - Comprobante obtenido satisfactoriamente.`        | `Satisfactorio`           |
| `N - 601: La expresión impresa proporcionada no es válida.` | `ExpresionNoValida` |
| `N - 602: Comprobante no encontrado.`                 | `ComprobanteNoEncontrado` |

En la práctica, una expresión bien formada con datos que no corresponden a ningún
comprobante (por ejemplo, con el total alterado) también responde `N - 601`.

### `Estado` → `EstadoCfdi`

| Texto del SAT   | Variante       | Significado                                      |
|-----------------|----------------|--------------------------------------------------|
| `Vigente`       | `Vigente`      | El comprobante está vigente.                     |
| `Cancelado`     | `Cancelado`    | El comprobante está cancelado.                   |
| `No Encontrado` | `NoEncontrado` | El comprobante no está en la base de datos del SAT. |

### `EsCancelable` → `EsCancelable`

| Texto del SAT              | Variante                  | Significado                                       |
|----------------------------|---------------------------|---------------------------------------------------|
| (vacío)                    | `SinInformacion`          | No se entregó el dato (p. ej. cancelado o no encontrado). |
| `No cancelable`            | `NoCancelable`            | No se puede cancelar, quizá tiene documentos relacionados. |
| `Cancelable sin aceptación`| `CancelableSinAceptacion` | Se puede cancelar de inmediato.                   |
| `Cancelable con aceptación`| `CancelableConAceptacion` | Se puede cancelar, esperando la respuesta del receptor. |

### `EstatusCancelacion` → `EstatusCancelacion`

| Texto del SAT              | Variante                 | Significado                                    |
|----------------------------|--------------------------|------------------------------------------------|
| (vacío)                    | `Ninguno`                | No se ha solicitado la cancelación.            |
| `Cancelado sin aceptación` | `CanceladoSinAceptacion` | Se canceló sin necesidad de aceptación.        |
| `En proceso`               | `EnProceso`              | En espera de que el receptor la autorice.      |
| `Plazo vencido`            | `PlazoVencido`           | Cancelado porque venció el plazo para rechazarla. |
| `Cancelado con aceptación` | `CanceladoConAceptacion` | Cancelado con el consentimiento del receptor.  |
| `Solicitud rechazada`      | `SolicitudRechazada`     | No se canceló porque el receptor la rechazó.   |

### `ValidacionEFOS` → `ValidacionEfos`

EFOS: Empresas que Facturan Operaciones Simuladas.

| Código  | Variante         | Significado                                                  |
|---------|------------------|--------------------------------------------------------------|
| `100`   | `Listado`        | El emisor está en el listado de EFOS.                        |
| `200`   | `NoListado`      | El emisor no está en el listado.                             |
| `201`   | `NoListado`      | Ni el emisor ni el RFC a cuenta de terceros están listados.  |
| (vacío) | `SinInformacion` | No se entregó el dato.                                       |
| otro    | `Desconocido`    | Código no previsto.                                          |

No se sabe si el SAT evalúa el listado al momento de la emisión, de la certificación
o de la consulta. Si necesitas ser estricto, exige `is_no_listado()` en lugar de
conformarte con `!is_listado()`. Ten en cuenta que el SAT puede devolver `200` aun
cuando no encontró el comprobante.

## Estados mutuamente excluyentes

| `CodigoEstatus` | `Estado`  | `EsCancelable`            | `EstatusCancelacion`     | Explicación                                           |
|-----------------|-----------|---------------------------|--------------------------|-------------------------------------------------------|
| N - ...         | *         | *                         | *                        | El SAT no sabe del CFDI con los datos ofrecidos       |
| S - ...         | Cancelado | *                         | Plazo vencido            | Cancelado por plazo vencido                           |
| S - ...         | Cancelado | *                         | Cancelado con aceptación | Cancelado con aceptación del receptor                 |
| S - ...         | Cancelado | *                         | Cancelado sin aceptación | No fue requerido preguntarle al receptor y se canceló |
| S - ...         | Vigente   | No cancelable             | *                        | No se puede cancelar                                  |
| S - ...         | Vigente   | Cancelable sin aceptación | *                        | Se puede cancelar pero no se ha realizado solicitud   |
| S - ...         | Vigente   | Cancelable con aceptación | (ninguno)                | Se puede cancelar pero no se ha realizado solicitud   |
| S - ...         | Vigente   | Cancelable con aceptación | En proceso               | Se hizo la solicitud y se está en espera              |
| S - ...         | Vigente   | Cancelable con aceptación | Solicitud rechazada      | Se hizo la solicitud y fue rechazada                  |

Un CFDI cancelado también puede responder con `EsCancelable` y `EstatusCancelacion`
vacíos, así que decide primero por `Estado`.

La tabla se traduce así:

```rust
use cfdiutils::consulta_sat::{
    EsCancelable, EstadoCfdi, EstatusCancelacion, StatusResponse,
};

fn explicar(r: &StatusResponse) -> &'static str {
    use EsCancelable as C;
    use EstatusCancelacion as E;

    if !r.is_satisfactorio() {
        return "El SAT no sabe del CFDI con los datos ofrecidos";
    }
    match (r.estado(), r.es_cancelable(), r.estatus_cancelacion()) {
        (EstadoCfdi::Cancelado, _, E::PlazoVencido) => "Cancelado por plazo vencido",
        (EstadoCfdi::Cancelado, _, E::CanceladoConAceptacion) => "Cancelado con aceptación",
        (EstadoCfdi::Cancelado, _, E::CanceladoSinAceptacion) => "Cancelado sin aceptación",
        (EstadoCfdi::Cancelado, _, _) => "Cancelado",
        (EstadoCfdi::Vigente, C::NoCancelable, _) => "No se puede cancelar",
        (EstadoCfdi::Vigente, C::CancelableSinAceptacion, _) => "Cancelable, sin solicitud",
        (EstadoCfdi::Vigente, C::CancelableConAceptacion, E::Ninguno) => "Cancelable, sin solicitud",
        (EstadoCfdi::Vigente, C::CancelableConAceptacion, E::EnProceso) => "Solicitud en espera",
        (EstadoCfdi::Vigente, C::CancelableConAceptacion, E::SolicitudRechazada) => {
            "Solicitud rechazada"
        }
        _ => "Combinación no prevista",
    }
}

let respuesta = StatusResponse::new(
    "S - Comprobante obtenido satisfactoriamente.",
    "Vigente",
    "Cancelable con aceptación",
    "En proceso",
    "200",
);
assert_eq!(explicar(&respuesta), "Solicitud en espera");
```

## Errores

Que el SAT no encuentre un comprobante **no** es un error: se informa en
`StatusResponse`. `ConsultaSatError` se reserva para datos que no permiten construir
la consulta (XML, total, versión, datos faltantes), problemas de comunicación
(`Transporte`, `EstadoHttp`) y respuestas inesperadas (`SoapFault`,
`RespuestaInvalida`). El servicio del SAT falla con cierta frecuencia, así que
conviene reintentar con una espera ante errores de comunicación.

## Limitaciones

- No se generan expresiones ni consultas para CFDI de retenciones e información de
  pagos (usan otro formato y otro servicio).
- Al interpretar el XML no se verifica el sello ni la estructura del comprobante.
