# cfdiutils

[![crates.io](https://img.shields.io/crates/v/cfdiutils.svg)](https://crates.io/crates/cfdiutils)
[![docs.rs](https://img.shields.io/docsrs/cfdiutils)](https://docs.rs/cfdiutils)
[![CI](https://github.com/Codigoaxaca/rust-cfdi-utils/actions/workflows/ci.yml/badge.svg)](https://github.com/Codigoaxaca/rust-cfdi-utils/actions/workflows/ci.yml)
[![MPL-2.0](https://img.shields.io/badge/licencia-MPL--2.0-blue.svg)](LICENSE)

Librería en Rust para trabajar con **CFDI** (Comprobante Fiscal Digital por Internet, la factura
electrónica de México): crear y sellar comprobantes de forma sencilla, leer certificados y
llaves del SAT, generar la cadena de origen, validar comprobantes y consultar su estado en el SAT.

Todo está escrito en Rust puro: sin OpenSSL, sin `xsltproc` y sin `libxml2`.

## Características

- **Creación fácil de CFDI 4.0 y Retenciones 2.0**: agrega nodos con métodos tipados
  (`add_emisor`, `add_concepto`, `add_traslado`...), calcula los totales y sella en una línea.
- **47 esquemas del SAT**: CFDI 4.0, Timbre Fiscal Digital y **todos los complementos vigentes**
  (pagos, nómina, carta porte, comercio exterior, impuestos locales, leyendas fiscales, INE,
  donatarias, retenciones y sus complementos...), generados a partir de los XSD oficiales, con
  la documentación de cada atributo en tu editor.
- **Certificados y llaves (CSD y FIEL)**: abre `.cer` y `.key` (DER o PEM, con contraseña), obtén
  RFC, nombre, número de certificado y vigencia, firma y verifica.
- **Cadena de origen** con un intérprete XSLT propio y las hojas oficiales del SAT incluidas
  (CFDI 3.2, 3.3 y 4.0, Retenciones 1.0 y 2.0, TFD 1.0 y 1.1); verificado byte a byte contra
  `xsltproc`.
- **Validación** de comprobantes creados y recibidos: estructura, sumas, sello, timbre y XSD.
- **Consulta del estado de un CFDI en el SAT** (vigente, cancelado, EFOS...), síncrona o asíncrona.
- **Lectura y limpieza** de CFDI recibidos: lector rápido sin prefijos, eliminación de addendas y
  de espacios de nombres ajenos al SAT sin alterar la cadena de origen.
- **Utilerías**: validación de RFC, sumas de conceptos con aritmética decimal exacta, nombres sin
  régimen de capital, decimales por moneda.

## Instalación

```sh
cargo add cfdiutils
```

| Feature | Predeterminada | Descripción |
|---|---|---|
| `http` | sí | Consulta de estado en el SAT y descarga de recursos (XSD, certificados) con `ureq`. |
| `async` | no | Consulta de estado en el SAT asíncrona con `reqwest`. |
| `xsd` | no | Validación contra los esquemas XSD del SAT. |

Versión mínima de Rust: 1.87.

## Crear y sellar un CFDI 4.0

```rust,no_run
use cfdiutils::attrs;
use cfdiutils::certificado::Credential;
use cfdiutils::creator::CfdiCreator40;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let csd = Credential::open_files("csd.cer", "csd.key", "contraseña")?;

    let mut creator = CfdiCreator40::with_certificado(
        attrs! {
            "Serie" => "A",
            "Folio" => "1001",
            "Fecha" => "2024-06-18T19:20:21",
            "FormaPago" => "03",
            "Moneda" => "MXN",
            "TipoDeComprobante" => "I",
            "Exportacion" => "01",
            "MetodoPago" => "PUE",
            "LugarExpedicion" => "68000",
        },
        csd.certificado(), // NoCertificado, Certificado y Rfc/Nombre del emisor
    );

    let comprobante = creator.comprobante_mut();
    comprobante.add_emisor(attrs! {"RegimenFiscal" => "601"});
    comprobante.add_receptor(attrs! {
        "Rfc" => "COSC8001137NA",
        "Nombre" => "CARLOS CORTES SOTO",
        "DomicilioFiscalReceptor" => "01000",
        "RegimenFiscalReceptor" => "605",
        "UsoCFDI" => "G03",
    });
    comprobante
        .add_concepto(attrs! {
            "ClaveProdServ" => "81112100",
            "Cantidad" => "1",
            "ClaveUnidad" => "E48",
            "Descripcion" => "Servicio de desarrollo de software",
            "ValorUnitario" => "10000.00",
            "Importe" => "10000.00",
            "ObjetoImp" => "02",
        })
        .add_traslado(attrs! {
            "Base" => "10000.00",
            "Impuesto" => "002",
            "TipoFactor" => "Tasa",
            "TasaOCuota" => "0.160000",
            "Importe" => "1600.00",
        });

    creator.add_sumas_conceptos(2);                // SubTotal, Total e Impuestos
    creator.move_sat_definitions_to_comprobante(); // xmlns de complementos a la raíz
    creator.add_sello(&csd)?;                      // cadena de origen + SHA-256

    let asserts = creator.validate();              // Anexo 20, sumas, sello...
    assert!(!asserts.has_errors());
    creator.save_xml("factura.xml")?;
    Ok(())
}
```

## Complementos

```rust
use cfdiutils::attrs;
use cfdiutils::elements::{cfdi40, pagos20};

let mut comprobante = cfdi40::Comprobante::new(attrs! {"TipoDeComprobante" => "P"});
let pagos = comprobante.add_complemento(pagos20::Pagos::default());
pagos.add_totales(attrs! {"MontoTotalPagos" => "1160.00"});
pagos
    .add_pago(attrs! {"FechaPago" => "2024-01-15T12:00:00", "FormaDePagoP" => "03", "MonedaP" => "MXN", "Monto" => "1160.00"})
    .add_docto_relacionado(attrs! {"IdDocumento" => "96f6b4c0-d9b4-4f4b-8d4a-1a2b3c4d5e6f", "MonedaDR" => "MXN"});
```

La lista completa de complementos y ejemplos de cada uno está en
[docs/crear/complementos.md](docs/crear/complementos.md).

## Leer un CFDI y consultar su estado en el SAT

```rust,no_run
use cfdiutils::Cfdi;
use cfdiutils::consulta_sat::{RequestParameters, WebService};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cfdi = Cfdi::from_file("factura.xml")?;
    let reader = cfdi.quick_reader();
    println!("UUID: {}", reader.path("complemento/timbreFiscalDigital").attr("uuid"));
    println!("Total: {}", &reader["total"]);

    let parametros = RequestParameters::from_xml(cfdi.source())?;
    let estado = WebService::default().consultar(&parametros)?;
    println!("Estado: {}", estado.estado().as_str());
    Ok(())
}
```

## Documentación

La documentación de uso, en español, está en la carpeta [`docs/`](docs/README.md); la referencia
de la API está en [docs.rs](https://docs.rs/cfdiutils).

- **Crear**: [CFDI 4.0](docs/crear/crear-cfdi-40.md) ·
  [Retenciones 2.0](docs/crear/crear-retenciones-20.md) ·
  [elementos](docs/crear/elementos.md) · [complementos](docs/crear/complementos.md)
- **Leer**: [lectura de CFDI](docs/leer/leer-cfdi.md) · [limpieza](docs/leer/limpieza-cfdi.md)
- **Validar**: [validación de CFDI](docs/validar/validacion-cfdi.md) ·
  [validaciones de CFDI 4.0](docs/validar/validaciones-40.md) ·
  [validación XSD](docs/validar/validacion-xsd.md)
- **Componentes**: [certificados y llaves](docs/componentes/certificado.md) ·
  [cadena de origen](docs/componentes/cadena-de-origen.md) ·
  [estado del CFDI en el SAT](docs/componentes/estado-sat.md) ·
  [nodos XML](docs/componentes/nodos.md) · [recursos del SAT](docs/componentes/xml-resolver.md)
- **Utilerías**: [sumas de conceptos](docs/utilerias/sumas-conceptos.md) ·
  [RFC, importes y monedas](docs/utilerias/utilerias.md)

Todos los ejemplos de la documentación se compilan y ejecutan como pruebas.

## Seguridad

La librería está pensada para procesar CFDI que no son de confianza: no resuelve entidades
externas ni DTD, el motor XSLT no puede leer archivos, limita la profundidad del XML y solo
descarga recursos de los servidores del SAT por HTTPS. Consulta el modelo de seguridad y cómo
reportar vulnerabilidades en [SECURITY.md](SECURITY.md).

## Créditos

Esta librería está inspirada en [eclipxe13/CfdiUtils](https://github.com/eclipxe13/CfdiUtils)
(PHP, licencia MIT) de Carlos C Soto y colaboradores, de quien toma ideas, reglas de validación
y archivos de prueba. La arquitectura y la implementación son propias de Rust. Los avisos de
licencia de terceros están en [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

Los recursos del SAT (XSD y XSLT) provienen de
[phpcfdi/resources-sat-xml](https://github.com/phpcfdi/resources-sat-xml).

## Licencia

[Mozilla Public License 2.0](LICENSE) (MPL-2.0) © Codigoaxaca y colaboradores.

En resumen (este resumen no sustituye el texto de la licencia):

- Puedes usar `cfdiutils` en proyectos comerciales y en software de código cerrado, y venderlos.
- Si distribuyes una versión modificada de los archivos de esta librería, debes publicar el
  código fuente de esas modificaciones bajo la misma licencia MPL-2.0.
- Tu propio código, que solo usa la librería, puede tener la licencia que tú elijas.

This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of
the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
