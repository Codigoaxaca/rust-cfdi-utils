# Crear un CFDI de retenciones 2.0

`cfdiutils::creator::RetencionesCreator20` funciona igual que
[`CfdiCreator40`](crear-cfdi-40.md), pero para el CFDI de retenciones e información de pagos.

```rust
use cfdiutils::attrs;
use cfdiutils::certificado::Credential;
use cfdiutils::creator::RetencionesCreator20;
use cfdiutils::elements::dividendos10::Dividendos;

let csd = Credential::open_files(
    "tests/assets/certs/EKU9003173C9.cer",
    "tests/assets/certs/EKU9003173C9.key",
    "12345678a",
)?;

// el nodo raíz ya incluye xmlns:retenciones, xsi:schemaLocation y Version="2.0";
// with_certificado escribe NoCertificado, Certificado y RfcE y NomDenRazSocE del emisor
let mut creator = RetencionesCreator20::with_certificado(
    attrs! {
        "FechaExp" => "2022-01-13T14:15:16",
        "CveRetenc" => "14",                 // dividendos o utilidades distribuidas
        "LugarExpRetenc" => "45079",
    },
    csd.certificado(),
);

let retenciones = creator.retenciones_mut();
retenciones.add_emisor(attrs! {"RegimenFiscalE" => "601"});
retenciones
    .add_receptor(attrs! {"NacionalidadR" => "Nacional"})
    .add_nacional(attrs! {
        "RfcR" => "COSC8001137NA",
        "NomDenRazSocR" => "CARLOS CORTES SOTO",
        "DomicilioFiscalR" => "01000",
    });
retenciones.add_periodo(attrs! {"MesIni" => "05", "MesFin" => "05", "Ejercicio" => "2021"});
retenciones.add_totales(attrs! {
    "MontoTotOperacion" => "55578643",
    "MontoTotGrav" => "0",
    "MontoTotExent" => "55578643",
    "MontoTotRet" => "0",
});
retenciones.add_imp_retenidos(attrs! {
    "BaseRet" => "0",
    "ImpuestoRet" => "001",
    "MontoRet" => "0",
    "TipoPagoRet" => "01",
});

// complemento de dividendos
let dividendos = retenciones.add_complemento(Dividendos::default());
dividendos.add_divid_o_util(attrs! {
    "CveTipDivOUtil" => "06",
    "MontISRAcredRetMexico" => "0",
    "MontISRAcredRetExtranjero" => "0",
    "MontRetExtDivExt" => "0",
    "TipoSocDistrDiv" => "Sociedad Nacional",
    "MontISRAcredNal" => "0",
    "MontDivAcumNal" => "0",
    "MontDivAcumExt" => "0",
});

creator.move_sat_definitions_to_retenciones();
creator.add_sello(&csd)?;

let xml = creator.as_xml();
assert!(xml.contains("xmlns:dividendos="));
# Ok::<(), cfdiutils::Error>(())
```

Los complementos de retenciones disponibles (`dividendos10`, `enajenaciondeacciones10`,
`intereses10`, `planesderetiro11`, `pagosaextranjeros10`, `plataformastecnologicas10`, ...)
están en [complementos](complementos.md).
