# Complementos disponibles

Cada esquema del SAT tiene su propio módulo dentro de `cfdiutils::elements`, generado a partir
del XSD oficial. El nombre del módulo es el **prefijo del SAT en minúsculas más la versión**
(`pagos20`, `nomina12`, `cartaporte31`, `cce20`, `implocal10`...).

Cada módulo contiene:

- un tipo por cada nodo del esquema, con métodos para agregar y consultar sus hijos (ver
  [elementos.md](elementos.md));
- las constantes `NAMESPACE`, `PREFIX` y `XSD_LOCATION`;
- `SCHEMA`, con los metadatos del esquema (`cfdiutils::elements::SchemaSpec`).

El elemento raíz de cada complemento ya incluye al crearlo la declaración de su espacio de
nombres (`xmlns:prefijo`), `xsi:schemaLocation` y el atributo de versión. Solo agrégalo al
comprobante con `add_complemento` (o `add_complemento_concepto` en un concepto):

```rust
use cfdiutils::attrs;
use cfdiutils::elements::{cfdi40, leyendasfisc10};

let mut comprobante = cfdi40::Comprobante::default();
let leyendas = comprobante.add_complemento(leyendasfisc10::LeyendasFiscales::default());
leyendas.add_leyenda(attrs! {
    "disposicionFiscal" => "RESDERAUTH",
    "norma" => "Artículo 2. Fracción IV.",
    "textoLeyenda" => "El software se proporciona tal cual...",
});
assert_eq!(leyendas.attr("version"), "1.0");
assert_eq!(leyendas.attr("xmlns:leyendasFisc"), "http://www.sat.gob.mx/leyendasFiscales");
```

## Lista de módulos

| Módulo | Esquema | Prefijo | Espacio de nombres | Raíz | Uso |
|---|---|---|---|---|---|
| `cfdi40` | CFDI 4.0 | `cfdi` | `http://www.sat.gob.mx/cfd/4` | `Comprobante` | Comprobante |
| `tfd11` | Timbre Fiscal Digital 1.1 | `tfd` | `http://www.sat.gob.mx/TimbreFiscalDigital` | `TimbreFiscalDigital` | Timbre (PAC) |
| `pagos20` | Recepción de pagos 2.0 | `pago20` | `http://www.sat.gob.mx/Pagos20` | `Pagos` | Complemento |
| `nomina12` | Nómina 1.2 | `nomina12` | `http://www.sat.gob.mx/nomina12` | `Nomina` | Complemento |
| `cartaporte31` | Carta Porte 3.1 | `cartaporte31` | `http://www.sat.gob.mx/CartaPorte31` | `CartaPorte` | Complemento |
| `cartaporte30` | Carta Porte 3.0 | `cartaporte30` | `http://www.sat.gob.mx/CartaPorte30` | `CartaPorte` | Complemento |
| `cce20` | Comercio Exterior 2.0 | `cce20` | `http://www.sat.gob.mx/ComercioExterior20` | `ComercioExterior` | Complemento |
| `implocal10` | Impuestos Locales 1.0 | `implocal` | `http://www.sat.gob.mx/implocal` | `ImpuestosLocales` | Complemento |
| `leyendasfisc10` | Leyendas Fiscales 1.0 | `leyendasFisc` | `http://www.sat.gob.mx/leyendasFiscales` | `LeyendasFiscales` | Complemento |
| `ine11` | INE 1.1 | `ine` | `http://www.sat.gob.mx/ine` | `Ine` | Complemento |
| `iedu10` | Instituciones Educativas Privadas 1.0 | `iedu` | `http://www.sat.gob.mx/iedu` | `InstEducativas` | Complemento de concepto |
| `donat11` | Donatarias 1.1 | `donat` | `http://www.sat.gob.mx/donat` | `Donatarias` | Complemento |
| `notariospublicos10` | Notarios Públicos 1.0 | `notariospublicos` | `http://www.sat.gob.mx/notariospublicos` | `NotariosPublicos` | Complemento |
| `servicioparcial10` | Servicios Parciales de Construcción 1.0 | `servicioparcial` | `http://www.sat.gob.mx/servicioparcialconstruccion` | `ParcialesConstruccion` | Complemento |
| `consumodecombustibles11` | Consumo de Combustibles 1.1 | `consumodecombustibles11` | `http://www.sat.gob.mx/ConsumoDeCombustibles11` | `ConsumoDeCombustibles` | Complemento |
| `ecc12` | Estado de Cuenta de Combustibles 1.2 | `ecc12` | `http://www.sat.gob.mx/EstadoDeCuentaCombustible12` | `EstadoDeCuentaCombustible` | Complemento |
| `divisas10` | Divisas 1.0 | `divisas` | `http://www.sat.gob.mx/divisas` | `Divisas` | Complemento |
| `aerolineas10` | Aerolíneas 1.0 | `aerolineas` | `http://www.sat.gob.mx/aerolineas` | `Aerolineas` | Complemento |
| `vehiculousado10` | Vehículo Usado 1.0 | `vehiculousado` | `http://www.sat.gob.mx/vehiculousado` | `VehiculoUsado` | Complemento |
| `ventavehiculos11` | Venta de Vehículos 1.1 | `ventavehiculos` | `http://www.sat.gob.mx/ventavehiculos` | `VentaVehiculos` | Complemento de concepto |
| `decreto10` | Renovación y Sustitución de Vehículos 1.0 | `decreto` | `http://www.sat.gob.mx/renovacionysustitucionvehiculos` | `Renovacionysustitucionvehiculos` | Complemento |
| `destruccion10` | Certificado de Destrucción 1.0 | `destruccion` | `http://www.sat.gob.mx/certificadodestruccion` | `Certificadodedestruccion` | Complemento |
| `obrasarte10` | Obras de Arte Plásticas y Antigüedades 1.0 | `obrasarte` | `http://www.sat.gob.mx/arteantiguedades` | `Obrasarteantiguedades` | Complemento |
| `pagoenespecie10` | Pago en Especie 1.0 | `pagoenespecie` | `http://www.sat.gob.mx/pagoenespecie` | `PagoEnEspecie` | Complemento |
| `valesdedespensa10` | Vales de Despensa 1.0 | `valesdedespensa` | `http://www.sat.gob.mx/valesdedespensa` | `ValesDeDespensa` | Complemento |
| `tpe10` | Turista Pasajero Extranjero 1.0 | `tpe` | `http://www.sat.gob.mx/TuristaPasajeroExtranjero` | `TuristaPasajeroExtranjero` | Complemento |
| `gceh10` | Gastos de Hidrocarburos 1.0 | `gceh` | `http://www.sat.gob.mx/GastosHidrocarburos10` | `GastosHidrocarburos` | Complemento |
| `ieeh10` | Ingresos de Hidrocarburos 1.0 | `ieeh` | `http://www.sat.gob.mx/IngresosHidrocarburos10` | `IngresosHidrocarburos` | Complemento |
| `hidrocarburospetroliferos10` | Hidrocarburos y Petrolíferos 1.0 | `hidrocarburospetroliferos` | `http://www.sat.gob.mx/hidrocarburospetroliferos` | `HidroYPetro` | Complemento |
| `registrofiscal10` | CFDI Registro Fiscal 1.0 | `registrofiscal` | `http://www.sat.gob.mx/registrofiscal` | `CFDIRegistroFiscal` | Complemento |
| `detallista10` | Detallista 1.0 | `detallista` | `http://www.sat.gob.mx/detallista` | `Detallista` | Complemento |
| `pfic10` | Persona Física Integrante de Coordinado 1.0 | `pfic` | `http://www.sat.gob.mx/pfic` | `PFintegranteCoordinado` | Complemento |
| `aieps10` | Acreditamiento del IEPS 1.0 | `aieps` | `http://www.sat.gob.mx/acreditamiento` | `AcreditamientoIEPS` | Complemento de concepto |
| `spei10` | Comprobante de operación SPEI de terceros 1.0 | `spei` | `http://www.sat.gob.mx/spei` | `ComplementoSPEI` | Complemento |
| `retenciones20` | CFDI de Retenciones e Información de Pagos 2.0 | `retenciones` | `http://www.sat.gob.mx/esquemas/retencionpago/2` | `Retenciones` | Retenciones |
| `dividendos10` | Dividendos 1.0 | `dividendos` | `http://www.sat.gob.mx/esquemas/retencionpago/1/dividendos` | `Dividendos` | Complemento de retenciones |
| `pagosaextranjeros10` | Pagos a Extranjeros 1.0 | `pagosaextranjeros` | `http://www.sat.gob.mx/esquemas/retencionpago/1/pagosaextranjeros` | `Pagosaextranjeros` | Complemento de retenciones |
| `plataformastecnologicas10` | Servicios de Plataformas Tecnológicas 1.0 | `plataformasTecnologicas` | `http://www.sat.gob.mx/esquemas/retencionpago/1/PlataformasTecnologicas10` | `ServiciosPlataformasTecnologicas` | Complemento de retenciones |
| `intereses10` | Intereses 1.0 | `intereses` | `http://www.sat.gob.mx/esquemas/retencionpago/1/intereses` | `Intereses` | Complemento de retenciones |
| `arrendamientoenfideicomiso10` | Arrendamiento en Fideicomiso 1.0 | `arrendamientoenfideicomiso` | `http://www.sat.gob.mx/esquemas/retencionpago/1/arrendamientoenfideicomiso` | `Arrendamientoenfideicomiso` | Complemento de retenciones |
| `enajenaciondeacciones10` | Enajenación de Acciones 1.0 | `enajenaciondeacciones` | `http://www.sat.gob.mx/esquemas/retencionpago/1/enajenaciondeacciones` | `EnajenaciondeAcciones` | Complemento de retenciones |
| `fideicomisonoempresarial10` | Fideicomiso No Empresarial 1.0 | `fideicomisonoempresarial` | `http://www.sat.gob.mx/esquemas/retencionpago/1/fideicomisonoempresarial` | `Fideicomisonoempresarial` | Complemento de retenciones |
| `intereseshipotecarios10` | Intereses Hipotecarios 1.0 | `intereseshipotecarios` | `http://www.sat.gob.mx/esquemas/retencionpago/1/intereseshipotecarios` | `Intereseshipotecarios` | Complemento de retenciones |
| `operacionesconderivados10` | Operaciones con Derivados 1.0 | `operacionesconderivados` | `http://www.sat.gob.mx/esquemas/retencionpago/1/operacionesconderivados` | `Operacionesconderivados` | Complemento de retenciones |
| `planesderetiro11` | Planes de Retiro 1.1 | `planesderetiro11` | `http://www.sat.gob.mx/esquemas/retencionpago/1/planesderetiro11` | `Planesderetiro` | Complemento de retenciones |
| `premios10` | Premios 1.0 | `premios` | `http://www.sat.gob.mx/esquemas/retencionpago/1/premios` | `Premios` | Complemento de retenciones |
| `sectorfinanciero10` | Sector Financiero 1.0 | `sectorfinanciero` | `http://www.sat.gob.mx/esquemas/retencionpago/1/sectorfinanciero` | `SectorFinanciero` | Complemento de retenciones |

Notas:

- `tfd11` es el timbre fiscal digital que agrega el PAC; normalmente solo se lee.
- Los complementos de concepto (`iedu10`, `ventavehiculos11`, `aieps10`) van dentro de
  `cfdi:ComplementoConcepto` de un concepto.
- Los complementos de retenciones van dentro de `retenciones:Complemento`.
- `cartaporte30` se incluye por compatibilidad con documentos existentes; para documentos nuevos
  usa `cartaporte31`.

Cuando un mismo nodo tiene estructuras distintas dentro de un esquema se usan nombres
distintos, siguiendo a la librería PHP cuando existe un equivalente:

| Módulo | Nodo XML | Tipos |
|---|---|---|
| `cfdi40` | `cfdi:Impuestos`, `cfdi:Traslados`, `cfdi:Traslado`, `cfdi:Retenciones`, `cfdi:Retencion` | `Impuestos`, `Traslado`... (comprobante) y `ConceptoImpuestos`, `ConceptoTraslado`... (concepto) |
| `cartaporte31`, `cartaporte30` | `Contenedor` | `ContenedorMaritimo` y `ContenedorFerroviario` |
| `cce20` | `cce20:Domicilio` | `EmisorDomicilio` (emisor) y `Domicilio` (receptor y destinatario) |

## Pagos 2.0

Ver el ejemplo completo en [elementos.md](elementos.md#agregar-complementos).

## Nómina 1.2

Ver el ejemplo completo en [elementos.md](elementos.md#ejemplo-nómina-12).

## Carta Porte 3.1

Ver el ejemplo completo en [elementos.md](elementos.md#ejemplo-carta-porte-31).

## Comercio Exterior 2.0

```rust
use cfdiutils::attrs;
use cfdiutils::elements::{cce20, cfdi40};

let mut cce = cce20::ComercioExterior::new(attrs! {
    "ClaveDePedimento" => "A1",
    "CertificadoOrigen" => "0",
    "Incoterm" => "FOB",
    "TipoCambioUSD" => "17.1234",
    "TotalUSD" => "100.00",
});
cce.add_emisor(attrs! {}).add_domicilio(attrs! {
    "Calle" => "Av. Principal",
    "Estado" => "JAL",
    "Pais" => "MEX",
    "CodigoPostal" => "45079",
});
cce.add_receptor(attrs! {"NumRegIdTrib" => "123456789"}).add_domicilio(attrs! {
    "Calle" => "Main St.",
    "Estado" => "TX",
    "Pais" => "USA",
    "CodigoPostal" => "75001",
});
cce.add_mercancias(attrs! {}).add_mercancia(attrs! {
    "NoIdentificacion" => "2084",
    "FraccionArancelaria" => "9504500300",
    "ValorDolares" => "100.00",
});

let mut comprobante = cfdi40::Comprobante::default();
comprobante.add_complemento(cce);
```

## Impuestos locales 1.0

```rust
use cfdiutils::attrs;
use cfdiutils::elements::{cfdi40, implocal10};

let mut implocal = implocal10::ImpuestosLocales::new(attrs! {
    "TotaldeRetenciones" => "0.00",
    "TotaldeTraslados" => "3.00",
});
implocal.add_traslado_local(attrs! {
    "ImpLocTrasladado" => "ISH",
    "TasadeTraslado" => "3.00",
    "Importe" => "3.00",
});
let mut comprobante = cfdi40::Comprobante::default();
comprobante.add_complemento(implocal);
```

## INE 1.1

```rust
use cfdiutils::attrs;
use cfdiutils::elements::ine11;

let mut ine = ine11::Ine::new(attrs! {"TipoProceso" => "Ordinario", "TipoComite" => "Ejecutivo Nacional"});
ine.add_entidad(attrs! {"ClaveEntidad" => "JAL", "Ambito" => "Local"})
    .add_contabilidad(attrs! {"IdContabilidad" => "123456"});
assert_eq!(ine.name(), "ine:INE");
```

## Donatarias 1.1

```rust
use cfdiutils::attrs;
use cfdiutils::elements::donat11;

let donatarias = donat11::Donatarias::new(attrs! {
    "noAutorizacion" => "123",
    "fechaAutorizacion" => "2024-01-01",
    "leyenda" => "Este comprobante ampara un donativo...",
});
assert_eq!(donatarias.attr("version"), "1.1");
```

## Instituciones educativas privadas (complemento de concepto)

```rust
use cfdiutils::attrs;
use cfdiutils::elements::{cfdi40, iedu10};

let mut comprobante = cfdi40::Comprobante::default();
comprobante
    .add_concepto(attrs! {"ClaveProdServ" => "86121500"})
    .add_complemento_concepto(iedu10::InstEducativas::new(attrs! {
        "nombreAlumno" => "JUAN PÉREZ",
        "CURP" => "PEMJ000101HDFRRN09",
        "nivelEducativo" => "Primaria",
        "autRVOE" => "1234",
    }));
```

## CFDI de retenciones 2.0 y sus complementos

```rust
use cfdiutils::attrs;
use cfdiutils::elements::{dividendos10, retenciones20};

let mut retenciones = retenciones20::Retenciones::new(attrs! {
    "FechaExp" => "2024-01-15T12:00:00",
    "LugarExpRetenc" => "42501",
    "CveRetenc" => "14",
});
retenciones.add_emisor(attrs! {
    "RfcE" => "EKU9003173C9",
    "NomDenRazSocE" => "ESCUELA KEMPER URGATE",
    "RegimenFiscalE" => "601",
});
retenciones
    .add_receptor(attrs! {"NacionalidadR" => "Nacional"})
    .add_nacional(attrs! {
        "RfcR" => "XAXX010101000",
        "NomDenRazSocR" => "PUBLICO EN GENERAL",
        "DomicilioFiscalR" => "42501",
    });
retenciones.add_periodo(attrs! {"MesIni" => "01", "MesFin" => "01", "Ejercicio" => "2024"});
retenciones.add_totales(attrs! {
    "MontoTotOperacion" => "100",
    "MontoTotGrav" => "100",
    "MontoTotExent" => "0",
    "MontoTotRet" => "10",
});
// add_imp_retenidos agrega el impuesto dentro de retenciones:Totales
retenciones.add_imp_retenidos(attrs! {
    "BaseRet" => "100",
    "ImpuestoRet" => "001",
    "MontoRet" => "10",
    "TipoPagoRet" => "01",
});
let dividendos = retenciones.add_complemento(dividendos10::Dividendos::default());
dividendos.add_divid_o_util(attrs! {
    "CveTipDivOUtil" => "01",
    "MontISRAcredRetMexico" => "0",
    "MontISRAcredRetExtranjero" => "0",
    "TipoSocDistrDiv" => "Sociedad Nacional",
});
assert_eq!(retenciones.attr("Version"), "2.0");
```

## Buscar un esquema por espacio de nombres

```rust
use cfdiutils::elements::{SCHEMAS, SchemaKind, find_schema};

let schema = find_schema("http://www.sat.gob.mx/nomina12").unwrap();
assert_eq!(schema.module, "nomina12");
assert_eq!(schema.prefix, "nomina12");
assert_eq!(schema.kind, SchemaKind::Complemento);

let complementos_de_retenciones = SCHEMAS
    .iter()
    .filter(|schema| schema.kind == SchemaKind::ComplementoRetenciones)
    .count();
assert_eq!(complementos_de_retenciones, 12);
```

## Complementos que no están en la lista

Cualquier nodo se puede agregar como complemento usando `Node` directamente:

```rust
use cfdiutils::attrs;
use cfdiutils::elements::cfdi40;
use cfdiutils::nodes::Node;

let mut comprobante = cfdi40::Comprobante::default();
let complemento = comprobante.add_complemento(Node::with_attributes(
    "otro:Complemento",
    attrs! {"xmlns:otro" => "http://example.com/otro", "Version" => "1.0"},
));
complemento.add_child(Node::with_attributes("otro:Dato", attrs! {"Valor" => "1"}));
```
