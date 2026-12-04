# Elementos: crear el XML de un CFDI y sus complementos

El módulo `cfdiutils::elements` permite construir el XML de un CFDI 4.0, de sus complementos
y del CFDI de retenciones con métodos específicos para cada nodo, sin preocuparse por los
espacios de nombres, la ubicación de los esquemas, la versión ni el orden de los nodos.

Los elementos se **generan automáticamente a partir de los XSD oficiales del SAT**, por lo que
cada uno tiene en su documentación (la que muestra tu editor al pasar el cursor) la descripción
del nodo, la tabla de atributos con su uso (requerido u opcional), tipo y restricciones, y la
lista de nodos hijos con su multiplicidad.

## Nodos y elementos

- Un **nodo** (`cfdiutils::nodes::Node`) es un nodo XML genérico: nombre con prefijo
  (`cfdi:Concepto`), atributos en el orden en que se agregan, hijos y texto.
- Un **elemento** (por ejemplo `cfdiutils::elements::cfdi40::Concepto`) es un nodo con
  nombre propio que además conoce:
  - sus atributos fijos (`xmlns:cfdi`, `xmlns:xsi`, `xsi:schemaLocation`, `Version`), que se
    agregan al crearlo;
  - el orden de sus hijos según el XSD, que se respeta siempre sin importar en qué orden se
    agreguen;
  - métodos de ayuda para agregar y consultar sus hijos.

Todo elemento se puede usar como un `Node` (implementa `Deref<Target = Node>`), así que
también tienes disponibles `attr`, `set_attribute`, `children`, `add_child`, `to_xml`, etc.

## Crear un CFDI 4.0

```rust
use cfdiutils::attrs;
use cfdiutils::elements::cfdi40::Comprobante;
use rust_decimal_macros::dec;

let mut comprobante = Comprobante::new(attrs! {
    "Serie" => "XXX",
    "Folio" => "0000123456",
    "Fecha" => "2024-01-13T14:15:16",
    "FormaPago" => "01",
    "Moneda" => "MXN",
    "TipoDeComprobante" => "I",
    "Exportacion" => "01",
    "MetodoPago" => "PUE",
    "LugarExpedicion" => "52000",
});

comprobante.add_emisor(attrs! {
    "Rfc" => "EKU9003173C9",
    "Nombre" => "ESCUELA KEMPER URGATE",
    "RegimenFiscal" => "601",
});
comprobante.add_receptor(attrs! {
    "Rfc" => "COSC8001137NA",
    "Nombre" => "CARLOS CORTES SOTO",
    "DomicilioFiscalReceptor" => "52000",
    "RegimenFiscalReceptor" => "605",
    "UsoCFDI" => "S01",
});

// add_concepto crea el nodo cfdi:Conceptos si no existe
let concepto = comprobante.add_concepto(attrs! {
    "ClaveProdServ" => "52161557",
    "NoIdentificacion" => "2084",
    "Cantidad" => 2,
    "ClaveUnidad" => "H87",
    "Unidad" => "PIEZA",
    "Descripcion" => "Consola portátil",
    "ValorUnitario" => dec!(50.00),
    "Importe" => dec!(100.00),
    "ObjetoImp" => "02",
});
// add_traslado crea cfdi:Impuestos y cfdi:Traslados dentro del concepto
concepto.add_traslado(attrs! {
    "Base" => dec!(100.00),
    "Impuesto" => "002",
    "TipoFactor" => "Tasa",
    "TasaOCuota" => "0.160000",
    "Importe" => dec!(16.00),
});

let xml = comprobante.to_xml();
assert!(xml.starts_with(r#"<?xml version="1.0" encoding="UTF-8"?>"#));
assert!(xml.contains(r#"<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4""#));
```

Los atributos que dependen de los conceptos (`SubTotal`, `Total`, `cfdi:Impuestos` del
comprobante), el certificado y el sello se calculan y agregan al crear y sellar el comprobante;
este documento solo trata de la estructura del XML.

## Atributos con `attrs!`

La macro `attrs!` construye una lista de atributos con valores de distintos tipos:

- `&str` y `String`;
- números enteros (`2`, `15u32`);
- `rust_decimal::Decimal`, que se escribe tal cual (`dec!(16.00)` → `16.00`);
- `bool` (`true`/`false`);
- fechas de [jiff](https://docs.rs/jiff): `jiff::civil::DateTime` se escribe como
  `AAAA-MM-DDThh:mm:ss` (sin fracciones de segundo), `jiff::ZonedDateTime` escribe la hora local
  de su zona horaria y `jiff::civil::Date` se escribe como `AAAA-MM-DD`;
- `Option<T>`: un `None` hace que el atributo **no** se escriba (o que se elimine si ya existía).

```rust
use cfdiutils::attrs;
use cfdiutils::elements::cfdi40::Comprobante;

let descuento: Option<&str> = None;
let mut comprobante = Comprobante::new(attrs! {"Serie" => "A", "Descuento" => descuento});
assert!(!comprobante.has_attribute("Descuento"));

// add_attributes agrega o reemplaza atributos; set_attribute establece uno solo
comprobante.add_attributes(attrs! {"Folio" => 15u32});
comprobante.set_attribute("Serie", "B");
assert_eq!(comprobante.attr("Serie"), "B");
assert_eq!(comprobante.attr("Folio"), "15");
```

Para la fecha del comprobante conviene la hora local del lugar de expedición:

```rust
use cfdiutils::attrs;
use cfdiutils::elements::cfdi40::Comprobante;

let instante: jiff::Timestamp = "2024-01-13T20:15:16Z".parse().unwrap();
let fecha = instante.in_tz("America/Mexico_City").unwrap();
let comprobante = Comprobante::new(attrs! {"Fecha" => &fecha});
assert_eq!(comprobante.attr("Fecha"), "2024-01-13T14:15:16");

// también se puede usar una fecha civil sin zona horaria
let fecha = jiff::civil::date(2024, 1, 13).at(14, 15, 16, 0);
let comprobante = Comprobante::new(attrs! {"Fecha" => fecha});
assert_eq!(comprobante.attr("Fecha"), "2024-01-13T14:15:16");
```

También se acepta cualquier colección de pares `(nombre, valor)`, por ejemplo
`[("Rfc", "XAXX010101000")]` o un `BTreeMap`.

## Métodos para agregar hijos

Para cada nodo hijo `X` (con nombre en `snake_case`, por ejemplo `CfdiRelacionados` →
`cfdi_relacionados`, `ImpuestosDR` → `impuestos_dr`), el elemento padre tiene:

| Tipo de hijo | Métodos |
|---|---|
| De una sola aparición | `x()` → `Option<&X>`; `x_mut()` → `&mut X` (lo crea si no existe); `add_x(atributos)` → `&mut X` (lo crea si no existe y le agrega los atributos) |
| De múltiples apariciones | `add_x(atributos)` → `&mut X` (siempre agrega uno nuevo); `multi_x(lista)` → `&mut Self`; `iter_x()` → iterador de `&X` |
| Contenedor de cualquier elemento (`Complemento`, `ComplementoConcepto`, `Addenda`) | `x()`, `x_mut()` y `add_x(elemento)` → `&mut E` (agrega el elemento dentro del contenedor, creándolo si no existe) |
| Con solo contenido de texto | `add_x(texto)` |

Si el nombre del hijo coincide con un método de `Node` (por ejemplo `name` o `value` en el
complemento Detallista), el método de lectura se llama `get_x()`.

Además hay atajos escritos a mano, equivalentes a los de la librería PHP:

| Elemento | Atajos |
|---|---|
| `cfdi40::Comprobante` | `add_concepto`, `multi_concepto`, `add_traslado`, `multi_traslado`, `add_retencion`, `multi_retencion` |
| `cfdi40::Concepto` | `add_traslado`, `multi_traslado`, `add_retencion`, `multi_retencion` |
| `pagos20::Pago` | `add_traslado_p`, `add_retencion_p` |
| `pagos20::DoctoRelacionado` | `add_traslado_dr`, `add_retencion_dr` |
| `nomina12::Nomina` | `add_percepcion`, `add_deduccion`, `add_otro_pago`, `add_incapacidad` |
| `retenciones20::Retenciones` | `add_imp_retenidos`, `multi_imp_retenidos` |
| `implocal10::ImpuestosLocales` | `add_retencion_local`, `add_traslado_local` |

```rust
use cfdiutils::attrs;
use cfdiutils::elements::cfdi40::Comprobante;

let mut comprobante = Comprobante::default();
comprobante
    .add_cfdi_relacionados(attrs! {"TipoRelacion" => "04"})
    .multi_cfdi_relacionado([
        attrs! {"UUID" => "11111111-2222-3333-4444-000000000001"},
        attrs! {"UUID" => "11111111-2222-3333-4444-000000000002"},
    ]);
comprobante.emisor_mut().set_attribute("Rfc", "EKU9003173C9");
assert_eq!(comprobante.emisor().unwrap().attr("Rfc"), "EKU9003173C9");
let relacionados = comprobante.iter_cfdi_relacionados().next().unwrap();
assert_eq!(relacionados.iter_cfdi_relacionado().count(), 2);
```

## El orden de los nodos es automático

Cada elemento conoce el orden de sus hijos según el XSD, así que puedes agregarlos en el orden
que quieras:

```rust
use cfdiutils::attrs;
use cfdiutils::elements::cfdi40::Comprobante;
use cfdiutils::nodes::Node;

let mut comprobante = Comprobante::default();
comprobante.add_addenda(Node::new("mi:Addenda"));
comprobante.add_concepto(attrs! {"ClaveProdServ" => "01010101"});
comprobante.add_receptor(attrs! {"Rfc" => "XAXX010101000"});
comprobante.add_emisor(attrs! {"Rfc" => "EKU9003173C9"});

let names: Vec<&str> = comprobante.children().iter().map(|c| c.name()).collect();
assert_eq!(names, ["cfdi:Emisor", "cfdi:Receptor", "cfdi:Conceptos", "cfdi:Addenda"]);
```

Ten en cuenta que el orden de los impuestos es distinto en el comprobante (`Retenciones`
y luego `Traslados`) y en el concepto (`Traslados` y luego `Retenciones`); los elementos ya lo
saben.

## Agregar complementos

`add_complemento` recibe cualquier elemento (o `Node`) y devuelve una referencia mutable a él,
con su tipo, para seguir agregando hijos:

```rust
use cfdiutils::attrs;
use cfdiutils::elements::{cfdi40, iedu10, pagos20};

let mut comprobante = cfdi40::Comprobante::new(attrs! {"TipoDeComprobante" => "P"});
let pagos = comprobante.add_complemento(pagos20::Pagos::default());
pagos.add_totales(attrs! {"MontoTotalPagos" => "116.00"});
let pago = pagos.add_pago(attrs! {
    "FechaPago" => "2024-01-15T12:00:00",
    "FormaDePagoP" => "03",
    "MonedaP" => "MXN",
    "TipoCambioP" => "1",
    "Monto" => "116.00",
});
pago.add_docto_relacionado(attrs! {
    "IdDocumento" => "11111111-2222-3333-4444-000000000001",
    "MonedaDR" => "MXN",
    "EquivalenciaDR" => "1",
    "NumParcialidad" => "1",
    "ImpSaldoAnt" => "116.00",
    "ImpPagado" => "116.00",
    "ImpSaldoInsoluto" => "0.00",
    "ObjetoImpDR" => "02",
})
.add_traslado_dr(attrs! {
    "BaseDR" => "100.00",
    "ImpuestoDR" => "002",
    "TipoFactorDR" => "Tasa",
    "TasaOCuotaDR" => "0.160000",
    "ImporteDR" => "16.00",
});
pago.add_traslado_p(attrs! {
    "BaseP" => "100.00",
    "ImpuestoP" => "002",
    "TipoFactorP" => "Tasa",
    "TasaOCuotaP" => "0.160000",
    "ImporteP" => "16.00",
});

// los complementos de concepto van en cfdi:ComplementoConcepto
let concepto = comprobante.add_concepto(attrs! {"ClaveProdServ" => "86121500"});
concepto.add_complemento_concepto(iedu10::InstEducativas::new(attrs! {
    "nombreAlumno" => "JUAN PÉREZ",
    "CURP" => "PEMJ000101HDFRRN09",
    "nivelEducativo" => "Primaria",
    "autRVOE" => "1234",
}));

let xml = comprobante.to_xml();
assert!(xml.contains(r#"<pago20:Pagos xmlns:pago20="http://www.sat.gob.mx/Pagos20""#));
assert!(xml.contains(r#"<iedu:instEducativas xmlns:iedu="http://www.sat.gob.mx/iedu""#));
```

La lista completa de complementos disponibles está en [complementos.md](complementos.md).

## Ejemplo: Nómina 1.2

```rust
use cfdiutils::attrs;
use cfdiutils::elements::{cfdi40, nomina12};

let mut nomina = nomina12::Nomina::new(attrs! {
    "TipoNomina" => "O",
    "FechaPago" => "2024-01-15",
    "FechaInicialPago" => "2024-01-01",
    "FechaFinalPago" => "2024-01-15",
    "NumDiasPagados" => "15",
    "TotalPercepciones" => "5000.00",
    "TotalDeducciones" => "500.00",
});
nomina.add_emisor(attrs! {"RegistroPatronal" => "B5510768108"});
nomina.add_receptor(attrs! {
    "Curp" => "XEXX010101HNEXXXA4",
    "TipoContrato" => "01",
    "TipoRegimen" => "02",
    "NumEmpleado" => "120",
    "PeriodicidadPago" => "04",
    "ClaveEntFed" => "JAL",
});
nomina.add_percepciones(attrs! {"TotalSueldos" => "5000.00", "TotalGravado" => "5000.00", "TotalExento" => "0.00"});
nomina.add_percepcion(attrs! {
    "TipoPercepcion" => "001",
    "Clave" => "001",
    "Concepto" => "Sueldo",
    "ImporteGravado" => "5000.00",
    "ImporteExento" => "0.00",
});
nomina.add_deducciones(attrs! {"TotalImpuestosRetenidos" => "500.00"});
nomina.add_deduccion(attrs! {
    "TipoDeduccion" => "002",
    "Clave" => "002",
    "Concepto" => "ISR",
    "Importe" => "500.00",
});

let mut comprobante = cfdi40::Comprobante::new(attrs! {"TipoDeComprobante" => "N"});
comprobante.add_complemento(nomina);
let nomina = comprobante
    .complemento()
    .and_then(|complemento| complemento.find_element::<nomina12::Nomina>())
    .unwrap();
let names: Vec<&str> = nomina.children().iter().map(|c| c.name()).collect();
assert_eq!(
    names,
    ["nomina12:Emisor", "nomina12:Receptor", "nomina12:Percepciones", "nomina12:Deducciones"]
);
```

## Ejemplo: Carta Porte 3.1

En Carta Porte el nodo `Contenedor` tiene una estructura distinta en el transporte marítimo y
en el ferroviario, por eso hay dos tipos: `ContenedorMaritimo` y `ContenedorFerroviario` (los
dos se escriben como `cartaporte31:Contenedor`). El `Domicilio` de una ubicación y el de una
figura de transporte son iguales y comparten el tipo `Domicilio`.

```rust
use cfdiutils::attrs;
use cfdiutils::elements::cartaporte31::CartaPorte;

let mut carta_porte = CartaPorte::new(attrs! {
    "IdCCP" => "CCC12345-1234-1234-1234-123456789012",
    "TranspInternac" => "No",
    "TotalDistRec" => "100",
});
let ubicaciones = carta_porte.ubicaciones_mut();
ubicaciones
    .add_ubicacion(attrs! {"TipoUbicacion" => "Origen", "RFCRemitenteDestinatario" => "EKU9003173C9"})
    .add_domicilio(attrs! {"Estado" => "JAL", "Pais" => "MEX", "CodigoPostal" => "45079"});
ubicaciones
    .add_ubicacion(attrs! {"TipoUbicacion" => "Destino", "DistanciaRecorrida" => "100"})
    .add_domicilio(attrs! {"Estado" => "JAL", "Pais" => "MEX", "CodigoPostal" => "44100"});

let mercancias = carta_porte.add_mercancias(attrs! {
    "PesoBrutoTotal" => "1.0",
    "UnidadPeso" => "KGM",
    "NumTotalMercancias" => "1",
});
mercancias.add_mercancia(attrs! {
    "BienesTransp" => "10101500",
    "Descripcion" => "Animales vivos de granja",
    "Cantidad" => "1",
    "ClaveUnidad" => "H87",
    "PesoEnKg" => "1.0",
});
let autotransporte = mercancias.add_autotransporte(attrs! {"PermSCT" => "TPAF01", "NumPermisoSCT" => "0X2XTXZ0X5X0X3X2X1X0"});
autotransporte.add_identificacion_vehicular(attrs! {"ConfigVehicular" => "VL", "PesoBrutoVehicular" => "1", "PlacaVM" => "plac892", "AnioModeloVM" => "2020"});
autotransporte.add_seguros(attrs! {"AseguraRespCivil" => "SW Seguros", "PolizaRespCivil" => "123456789"});

carta_porte
    .figura_transporte_mut()
    .add_tipos_figura(attrs! {"TipoFigura" => "01", "RFCFigura" => "VAAM130719H60", "NumLicencia" => "a234567890"});

let names: Vec<&str> = carta_porte.children().iter().map(|c| c.name()).collect();
assert_eq!(
    names,
    ["cartaporte31:Ubicaciones", "cartaporte31:Mercancias", "cartaporte31:FiguraTransporte"]
);
```

## Exportar el XML

- `to_xml()` devuelve el XML con declaración e indentación.
- `to_xml_with(&opciones)` permite elegir (`XmlWriterOptions::compact()` sin indentación,
  `with_declaration(false)` sin declaración, etc.).

```rust
use cfdiutils::attrs;
use cfdiutils::elements::tfd11::TimbreFiscalDigital;
use cfdiutils::nodes::XmlWriterOptions;

let tfd = TimbreFiscalDigital::new(attrs! {"UUID" => "11111111-2222-3333-4444-000000000001"});
let options = XmlWriterOptions::compact().with_declaration(false);
assert_eq!(
    tfd.to_xml_with(&options),
    concat!(
        r#"<tfd:TimbreFiscalDigital xmlns:tfd="http://www.sat.gob.mx/TimbreFiscalDigital" "#,
        r#"xsi:schemaLocation="http://www.sat.gob.mx/TimbreFiscalDigital "#,
        r#"http://www.sat.gob.mx/sitio_internet/cfd/TimbreFiscalDigital/TimbreFiscalDigitalv11.xsd" "#,
        r#"Version="1.1" UUID="11111111-2222-3333-4444-000000000001"/>"#
    )
);
```

## Trabajar con un XML existente

Un `Node` leído de un XML se puede envolver en el elemento que corresponda; a partir de ese
momento los hijos que agregues respetan el orden del XSD:

```rust
use cfdiutils::attrs;
use cfdiutils::elements::{NodeWrapper, cfdi40};
use cfdiutils::nodes::Node;

let node = Node::from_xml(
    r#"<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4" Version="4.0">
        <cfdi:Conceptos/>
    </cfdi:Comprobante>"#,
).unwrap();
let mut comprobante = cfdi40::Comprobante::from_node(node);
comprobante.add_emisor(attrs! {"Rfc" => "EKU9003173C9"});
assert_eq!(comprobante.children()[0].name(), "cfdi:Emisor");

// también se pueden obtener referencias tipadas a los hijos de un Node genérico
let conceptos = comprobante.find_element::<cfdi40::Conceptos>();
assert!(conceptos.is_some());
```

## Metadatos del XSD

Cada elemento expone la especificación tomada del XSD (atributos, tipos, restricciones e
hijos), útil para validar o para construir interfaces:

```rust
use cfdiutils::elements::{Element, cfdi40};

let spec = cfdi40::Concepto::SPEC.unwrap();
let descripcion = spec.attribute("Descripcion").unwrap();
assert!(descripcion.required);
assert_eq!(descripcion.value.max_length, Some(1000));
for child in cfdi40::Concepto::CHILDREN {
    println!("{} ({}..{:?})", child.name, child.min_occurs, child.max_occurs);
}
```

`cfdiutils::elements::SCHEMAS` contiene los metadatos de todos los esquemas y
`cfdiutils::elements::find_schema(namespace)` busca uno por su espacio de nombres.

## Para mantenedores: regenerar los elementos

El código de `src/elements/generated/` se genera con:

```shell
cargo run -p xtask -- elements [ruta-a/resources]
```

La ruta es la carpeta `resources` del espejo <https://github.com/phpcfdi/resources-sat-xml>
(también se puede indicar con la variable de entorno `SAT_RESOURCES`). Para verificar en CI
que el código generado está al día:

```shell
cargo run -p xtask -- elements --check
```

La tabla de módulos (XSD, roots y nombres forzados de tipos) está en
`xtask/src/elements/config.rs`. Cuando un mismo nombre de nodo tiene definiciones distintas en
un esquema, la definición menos profunda conserva el nombre simple y a las demás el generador
les antepone el nombre del ancestro que las distingue (`Impuestos` y `ConceptoImpuestos` en
CFDI 4.0); si hace falta, se puede forzar un nombre en la configuración (`ContenedorMaritimo`
y `ContenedorFerroviario` en Carta Porte, `EmisorDomicilio` en Comercio Exterior).
