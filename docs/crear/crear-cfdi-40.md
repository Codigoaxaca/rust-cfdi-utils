# Crear un CFDI 4.0

`cfdiutils::creator::CfdiCreator40` reúne todo lo necesario para generar un CFDI 4.0 listo
para enviarse a timbrar:

1. crear el comprobante con sus atributos y el certificado (CSD) del emisor;
2. agregar emisor, receptor, conceptos, impuestos y complementos;
3. calcular subtotal, descuentos, impuestos y total;
4. mover las declaraciones de los complementos al nodo raíz;
5. sellar con la llave privada;
6. validar y obtener el XML.

## Ejemplo completo

```rust
use cfdiutils::attrs;
use cfdiutils::certificado::Credential;
use cfdiutils::creator::CfdiCreator40;

// certificado de sello digital (CSD) y su llave privada
let csd = Credential::open_files(
    "tests/assets/certs/EKU9003173C9.cer",
    "tests/assets/certs/EKU9003173C9.key",
    "12345678a",
)?;

// el nodo raíz ya incluye xmlns:cfdi, xmlns:xsi, xsi:schemaLocation y Version="4.0";
// with_certificado escribe NoCertificado, Certificado y el Rfc y Nombre del emisor
let mut creator = CfdiCreator40::with_certificado(
    attrs! {
        "Serie" => "XXX",
        "Folio" => "0000123456",
        "Fecha" => "2023-06-18T19:20:21",
        "FormaPago" => "01",                 // efectivo
        "Moneda" => "USD",
        "TipoCambio" => "18.9008",
        "TipoDeComprobante" => "I",          // ingreso
        "Exportacion" => "01",               // no aplica
        "MetodoPago" => "PUE",               // pago en una sola exhibición
        "LugarExpedicion" => "52000",
    },
    csd.certificado(),
);

let comprobante = creator.comprobante_mut();
comprobante.add_emisor(attrs! {"RegimenFiscal" => "601"});
comprobante.add_receptor(attrs! {
    "Rfc" => "COSC8001137NA",
    "Nombre" => "CARLOS CORTES SOTO",
    "UsoCFDI" => "G01",
    "RegimenFiscalReceptor" => "612",
    "DomicilioFiscalReceptor" => "52000",
});

// concepto con descuento, impuesto trasladado e información aduanera
let concepto = comprobante.add_concepto(attrs! {
    "ClaveProdServ" => "52161557",
    "NoIdentificacion" => "GAMEPAD007",
    "Cantidad" => "4",
    "ClaveUnidad" => "H87",
    "Unidad" => "PIEZA",
    "Descripcion" => "Portable tetris gamepad pro++",
    "ValorUnitario" => "500",
    "Importe" => "2000",
    "Descuento" => "500",
    "ObjetoImp" => "02",
});
concepto.add_traslado(attrs! {
    "Base" => "1500",
    "Impuesto" => "002",
    "TipoFactor" => "Tasa",
    "TasaOCuota" => "0.160000",
    "Importe" => "240",
});
concepto.add_informacion_aduanera(attrs! {"NumeroPedimento" => "17  24  3420  7010987"});

// segundo concepto, encadenando
comprobante
    .add_concepto(attrs! {
        "ClaveProdServ" => "43211914",
        "NoIdentificacion" => "SCREEN5004",
        "Cantidad" => "1",
        "ClaveUnidad" => "H87",
        "Unidad" => "PIEZA",
        "Descripcion" => "Pantalla led 3x4\" con entrada HDMI",
        "ValorUnitario" => "1000",
        "Importe" => "1000",
        "ObjetoImp" => "02",
    })
    .add_traslado(attrs! {
        "Base" => "1000",
        "Impuesto" => "002",
        "TipoFactor" => "Tasa",
        "TasaOCuota" => "0.160000",
        "Importe" => "160",
    });

// SubTotal, Descuento, Total y cfdi:Impuestos a partir de los conceptos
creator.add_sumas_conceptos(2);

// xmlns de los complementos en el nodo raíz (no altera la cadena de origen)
creator.move_sat_definitions_to_comprobante();

// cadena de origen + firma SHA-256 = atributo Sello
creator.add_sello(&csd)?;

// validaciones de un CFDI 4.0 sellado: estructura, Anexo 20, sumas, sello y certificado
let asserts = creator.validate();
for assert in asserts.errors().chain(asserts.warnings()) {
    eprintln!("{assert}");
}
assert!(!asserts.has_errors());

let xml = creator.as_xml();
assert!(xml.contains(r#"Total="2900.00""#));
// creator.save_xml("factura.xml")?;
# Ok::<(), cfdiutils::Error>(())
```

## El certificado y el emisor

`with_certificado` (o `put_certificado` sobre un *creator* ya construido) escribe:

- `NoCertificado`: el número de 20 dígitos del certificado;
- `Certificado`: el certificado en Base64;
- en `cfdi:Emisor`, el `Rfc` y el `Nombre` del certificado. En personas morales el nombre se
  escribe **sin el régimen de capital** (`ESCUELA KEMPER URGATE SA DE CV` →
  `ESCUELA KEMPER URGATE`), como lo exige CFDI 4.0.

Si no quieres que se modifique el emisor usa `put_certificado_with(&certificado, false)`.
Puedes leer el certificado y la llave por separado con `Certificado::from_file` y
`PrivateKey::from_file`; consulta [certificados](../componentes/certificado.md).

## Agregar nodos

`creator.comprobante_mut()` devuelve el elemento `cfdi40::Comprobante`, con un método para cada
nodo hijo definido en el XSD del SAT. Los nodos siempre quedan en el orden correcto, sin
importar en qué orden los agregues:

| Método | Resultado |
|---|---|
| `add_emisor(atributos)` | obtiene o crea `cfdi:Emisor` y le agrega los atributos |
| `add_receptor(atributos)` | obtiene o crea `cfdi:Receptor` |
| `add_informacion_global(atributos)` | obtiene o crea `cfdi:InformacionGlobal` |
| `add_cfdi_relacionados(atributos)` | agrega un nodo `cfdi:CfdiRelacionados` |
| `add_concepto(atributos)` | agrega un `cfdi:Concepto` (y crea `cfdi:Conceptos`) |
| `concepto.add_traslado(atributos)` | agrega un traslado al concepto (y crea `cfdi:Impuestos/cfdi:Traslados`) |
| `concepto.add_retencion(atributos)` | agrega una retención al concepto |
| `concepto.add_a_cuenta_terceros(atributos)` | obtiene o crea `cfdi:ACuentaTerceros` |
| `concepto.add_cuenta_predial(atributos)` | agrega una `cfdi:CuentaPredial` |
| `add_complemento(elemento)` | agrega un complemento dentro de `cfdi:Complemento` |
| `add_addenda(elemento)` | agrega un elemento dentro de `cfdi:Addenda` |

Los atributos se pasan con la macro `attrs!` o con cualquier colección de pares
`(nombre, valor)`; los valores pueden ser `&str`, `String`, enteros, `Decimal`, fechas de
[jiff](https://docs.rs/jiff) (`civil::DateTime`, `ZonedDateTime` y `civil::Date`, que se escriben
como `AAAA-MM-DDThh:mm:ss` o `AAAA-MM-DD`) u `Option` (con `None` no se escribe el atributo). Consulta [elementos](elementos.md) para todos los detalles.

## Complementos

Cada complemento vigente del SAT tiene su módulo en `cfdiutils::elements` (`pagos20`,
`nomina12`, `cartaporte31`, `cce20`, `implocal10`, `leyendasfisc10`, ...). Se crean igual que
el comprobante y se agregan con `add_complemento`:

```rust
use cfdiutils::attrs;
use cfdiutils::creator::CfdiCreator40;
use cfdiutils::elements::leyendasfisc10::LeyendasFiscales;

let mut creator = CfdiCreator40::new(attrs! {"TipoDeComprobante" => "I"});
let leyendas = creator.comprobante_mut().add_complemento(LeyendasFiscales::default());
leyendas.add_leyenda(attrs! {
    "disposicionFiscal" => "RESDERAUTH",
    "norma" => "Artículo 2. Fracción IV.",
    "textoLeyenda" => "El software desarrollado se entrega con licencia MIT",
});
creator.move_sat_definitions_to_comprobante();
assert_eq!(
    creator.comprobante().attr("xmlns:leyendasFisc"),
    "http://www.sat.gob.mx/leyendasFiscales"
);
```

La lista de complementos y ejemplos de cada uno (pagos, nómina, carta porte, comercio
exterior...) está en [complementos](complementos.md).

## Sumas de los conceptos

`add_sumas_conceptos(precision)` escribe `SubTotal`, `Descuento` (si aplica) y `Total`, y
reconstruye `cfdi:Impuestos` agrupando traslados, exentos y retenciones de los conceptos.
También actualiza el complemento de impuestos locales si existe. Devuelve las sumas por si
necesitas los importes:

```rust
# use cfdiutils::attrs;
# use cfdiutils::creator::CfdiCreator40;
let mut creator = CfdiCreator40::new(attrs! {"Moneda" => "MXN"});
creator.comprobante_mut().add_concepto(attrs! {"Importe" => "100.00"});
let sumas = creator.add_sumas_conceptos(2);
assert_eq!(sumas.total().to_string(), "100.00");
```

Los importes de cada concepto (`Importe`, `Base` e `Importe` de los impuestos) los calculas tú:
la librería no decide cómo redondear tus precios unitarios. Más detalles en
[sumas de los conceptos](../utilerias/sumas-conceptos.md).

## Sellar

`add_sello` genera la cadena de origen con las hojas XSLT oficiales del SAT (incluidas en la
librería, sin descargas), la firma con SHA-256 y escribe el atributo `Sello`. Acepta una
`Credential` o una `PrivateKey`; si el comprobante tiene certificado verifica que la llave le
corresponda y, si no, devuelve `CreatorError::KeyMismatch`.

Sella **al final**, después de agregar todos los nodos y de calcular las sumas: cualquier
cambio posterior invalida el sello. La cadena de origen está disponible con
`creator.build_cadena_de_origen()`.

## Validar

`creator.validate()` ejecuta las validaciones de un CFDI 4.0 sellado y pendiente de timbrar, sin
usar la red, y devuelve un `Asserts` con el resultado de cada comprobación (código, título,
estado y explicación). Revisa `has_errors()` antes de enviarlo a timbrar.

Para validar también contra los esquemas XSD del SAT (feature `xsd`) configura un resolvedor de
recursos:

```rust,no_run
# use cfdiutils::creator::CfdiCreator40;
# let creator = CfdiCreator40::default();
use cfdiutils::resolver::XmlResolver;
use cfdiutils::validate::CfdiValidator40;

let validator = CfdiValidator40::created().with_resolver(XmlResolver::default());
let asserts = creator.validate_with(&validator);
```

La lista de validaciones está en [validaciones de CFDI 4.0](../validar/validaciones-40.md).

## Obtener el XML

- `creator.as_xml()`: con declaración `<?xml ...?>` e indentación.
- `creator.as_xml_with(&XmlWriterOptions::compact())`: en una sola línea.
- `creator.save_xml("archivo.xml")`: guarda el archivo.
- `creator.into_comprobante()`: el elemento para seguir trabajando con él.

## Continuar con un comprobante existente

```rust
use cfdiutils::creator::CfdiCreator40;

let xml = std::fs::read_to_string("tests/assets/cfdi40-valid.xml")?;
let creator = CfdiCreator40::from_xml(&xml)?;
assert_eq!(creator.comprobante().attr("Version"), "4.0");
# Ok::<(), Box<dyn std::error::Error>>(())
```

También puedes partir de un elemento con `CfdiCreator40::from_comprobante(comprobante)`.
