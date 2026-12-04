# Validaciones de CFDI 4.0

Los perfiles para CFDI recibidos y CFDI creados y sellados ejecutan los controles documentales, de importes y de Pagos 2.0. El perfil para recibidos agrega los dos controles del Timbre Fiscal Digital. Se conservan los códigos de la biblioteca PHP cuando existe una comprobación equivalente. Los códigos `CFDI…` y `CRP…` identifican comprobaciones tomadas de las matrices del SAT y pueden cubrir una parte de la regla indicada. El catálogo enumera las comprobaciones implementadas.

Documentación de referencia. [SAT — Anexo 20, CFDI 4.0 y complementos](https://wwwmat.sat.gob.mx/cs/Satellite?c=ConsultaInfo&childpagename=SatTyR%2FConsultaInfo%2FSAT_LandingConsultaInformacion&cid=1462241943074&packedargs=d%3DTouch&pagename=TySWrapper), [matriz CFDI 4.0](https://www.gasmanager.com/docs/cfdi_4_0/matriz-de-errores-cfdi-4_0.html), [actualizaciones de la matriz CFDI](https://docs.fiscalapi.com/errors/cfdi-40), [matriz Pagos 2.0](https://cdn.taecel.com/src/fiscal/descargas/matriz-errores-complemento-recepcion-de-pagos.pdf), [matriz Pagos 2.0 revisión B](https://fiscalcloud.mx/matriz-de-errores/recepcion-de-pagos-2-0/).

## Documento, sello y timbre

| Código | Comprobación |
| --- | --- |
| `XML01` | La raíz declara `xmlns:cfdi="http://www.sat.gob.mx/cfd/4"`. |
| `XML02` | La raíz se llama `cfdi:Comprobante`. |
| `XML03` | El atributo `Version` de la raíz es `4.0`. |
| `XSD01` | El XML satisface los esquemas indicados por el documento. Requiere la feature `xsd` y un resolver. |
| `SELLO01` | El atributo `Certificado` se puede leer como certificado X.509 en Base64. |
| `SELLO02` | `NoCertificado` coincide con el número de serie del certificado. |
| `SELLO03` | El RFC del certificado coincide con `Emisor@Rfc`. |
| `SELLO04` | El nombre del certificado coincide literalmente con `Emisor@Nombre` después de quitar el régimen de capital del certificado para personas morales. |
| `SELLO05` | La fecha de emisión está en el inicio de la vigencia del certificado o después. |
| `SELLO06` | La fecha de emisión está en el fin de la vigencia del certificado o antes. |
| `SELLO07` | `Sello` contiene una firma decodificable en Base64. |
| `SELLO08` | La firma SHA-256 corresponde a la cadena de origen y a la llave pública del certificado. Corresponde a `CFDI40102`. |
| `TFDVERSION01` | El Timbre Fiscal Digital, si existe, aparece una sola vez y tiene versión `1.1`. Solo en recibidos. |
| `TFDSELLO01` | `SelloCFD` coincide con `Sello`, el certificado coincide con `NoCertificadoSAT` y `SelloSAT` verifica la cadena de origen del timbre. Solo en recibidos. |

Un error `XML01`, `XML02`, `XML03` o `XSD01` detiene la secuencia. Para el complemento de Registro Fiscal se omiten `SELLO03` y `SELLO04` cuando el número de serie coincide tanto con `NoCertificado` como con `NoCertificadoSAT`, de acuerdo con la validación PHP. Los sellos comprueban integridad y correspondencia con la llave pública indicada.

## Comprobante

| Código | Comprobación |
| --- | --- |
| `FECHA01` | `Fecha` es una fecha real con formato `AAAA-MM-DDThh:mm:ss`. `CFDI40101`. |
| `FECHA02` | La fecha local es de 2022 o posterior y cabe en la tolerancia futura configurada. |
| `MONDEC01` | `SubTotal` usa los decimales de la moneda. `CFDI40107`. |
| `MONDEC02` | `Descuento` usa los decimales de la moneda. `CFDI40112`. |
| `MONDEC03` | `Total` usa los decimales de la moneda. |
| `MONDEC04` | `TotalImpuestosTrasladados` usa los decimales de la moneda. `CFDI40204`. |
| `MONDEC05` | `TotalImpuestosRetenidos` usa los decimales de la moneda. `CFDI40202`. |
| `FORMAPAGO01` | Si existe Pagos 2.0, se omite `FormaPago`. `CRP20105`. |
| `CFDI40104` | Cuando se registra `FormaPago`, la clave pertenece a `c_FormaPago`. |
| `CFDI40105` | Si `MetodoPago` es `PPD`, `FormaPago` es `99`. |
| `TIPOCAMBIO01` | El atributo `Moneda` está presente y tiene valor. |
| `TIPOCAMBIO02` | Con `MXN`, `TipoCambio` puede omitirse. Si está presente, equivale a uno. `CFDI40114`. |
| `TIPOCAMBIO03` | Con `XXX` se omite `TipoCambio`. `CFDI40116`. |
| `TIPOCAMBIO04` | Con otras monedas, `TipoCambio` es positivo y tiene hasta seis decimales. |
| `CFDI40121` | `TipoDeComprobante` es `I`, `E`, `T`, `N` o `P`. |
| `TIPOCOMP01` | En `T`, `P` y `N` se omite `CondicionesDePago`. |
| `TIPOCOMP02` | En `T`, `P` y `N` se omite `Impuestos` global. |
| `TIPOCOMP03` | En `T`, `P` y `N` se omite `FormaPago`. `CFDI40103`. |
| `TIPOCOMP04` | En `T` y `P` se omite `MetodoPago`. `CFDI40125`. |
| `TIPOCOMP05` | En `T` y `P` se omite `Descuento` global. |
| `TIPOCOMP06` | En `T` y `P` se omite `Descuento` de los conceptos. `CFDI40111`. |
| `TIPOCOMP07` | En `T` y `P`, `SubTotal` es cero. `CFDI40109`. |
| `TIPOCOMP08` | En `T` y `P`, `Total` es cero. |
| `TIPOCOMP09` | En `I`, `E` y `N`, `ValorUnitario` es positivo. `CFDI40166`. |
| `TIPOCOMP10` | En `N`, `Moneda` es `MXN`. |
| `CFDI40122` | `Exportacion="02"` exige el complemento de Comercio Exterior. |
| `CFDI40123` | `Exportacion` es `01`, `02`, `03` o `04`. |
| `CFDI40222` | Con `Exportacion` `01` o `03` se omite Comercio Exterior. |
| `DESCUENTO01` | El descuento global es un importe entre cero y `SubTotal`. `CFDI40110`. |
| `TOTAL01` | `Total` está presente y se puede leer como importe decimal no negativo. |

Los controles de decimales admiten también `SubTotal` y `Total` expresados como cero con decimales en comprobantes `T` y `P`.

## Emisor, receptor e información global

| Código | Comprobación |
| --- | --- |
| `REGFIS01` | El régimen fiscal del emisor corresponde a su tipo de persona, determinado por la longitud de su RFC. `CFDI40140` y `CFDI40141`. |
| `CFDI40130` | El nodo `InformacionGlobal` corresponde al receptor `XAXX010101000` con nombre `PUBLICO EN GENERAL`. |
| `CFDI40146` | El nombre `PUBLICO EN GENERAL` exige `XAXX010101000`. |
| `CFDI40131` | `Periodicidad` es una clave de `01` a `05`. |
| `CFDI40132` | La periodicidad bimestral requiere el régimen del emisor `621`. |
| `CFDI40134` | Para periodicidades `01` a `04`, `Meses` es una clave de `01` a `12`. |
| `CFDI40135` | Para periodicidad `05`, `Meses` es una clave de `13` a `18`. |
| `CFDI40136` | `Año` es el año de emisión o el inmediato anterior. |
| `CFDI40149` | Con RFC genérico nacional o extranjero, `DomicilioFiscalReceptor` coincide con `LugarExpedicion`. |
| `CFDI40159` | Con RFC genérico nacional o extranjero, `RegimenFiscalReceptor` es `616`. |
| `RESFISC01` | Con RFC nacional se omite `ResidenciaFiscal`. `CFDI40151`. |
| `RESFISC02` | Comercio Exterior con RFC genérico extranjero exige `ResidenciaFiscal` distinta de `MEX`. Parte de `CFDI40153`. |
| `RESFISC03` | `NumRegIdTrib` con RFC genérico extranjero exige `ResidenciaFiscal` distinta de `MEX`. Parte de `CFDI40153`. |
| `CFDI40152` | Con RFC genérico extranjero, si se registra `ResidenciaFiscal`, su valor es distinto de `MEX`. |
| `CFDI40154` | Con RFC nacional se omite `NumRegIdTrib`. |
| `CFDI40155` | Comercio Exterior con RFC genérico extranjero exige `NumRegIdTrib`. |

## Conceptos e impuestos

| Código | Comprobación |
| --- | --- |
| `CONCEPDESC01` | El descuento del concepto es un importe entre cero y su `Importe`. `CFDI40169`. |
| `CFDI40168` | El número de decimales del descuento del concepto no excede el de su `Importe`. |
| `CFDI40170` | `ObjetoImp` contiene una clave de `01` a `08`. |
| `CFDI40171` | Con `ObjetoImp="02"`, el concepto incluye `Impuestos`. |
| `CFDI40172` | Con `ObjetoImp` `01`, `03`, `04` o `05`, el concepto omite `Impuestos`. |
| `CFDI140226` | Con `ObjetoImp` `06` u `08` se omiten IVA e IEPS en los impuestos del concepto. |
| `CFDI140227` | Con `ObjetoImp="07"` se omite IVA y se registra un traslado de IEPS. |
| `CONCEPIMPC01` | Si existe `Impuestos` del concepto, contiene al menos un traslado o una retención. `CFDI40173`. |
| `CONCEPIMPC02` | La base de cada traslado del concepto es mayor que cero. `CFDI40174`. |
| `CONCEPIMPC03` | Los traslados exentos del concepto omiten `TasaOCuota` e `Importe`. `CFDI40177`. |
| `CONCEPIMPC04` | Los traslados del concepto con tasa o cuota incluyen `TasaOCuota` e `Importe`. `CFDI40178`. |
| `CONCEPIMPC05` | La base de cada retención del concepto es mayor que cero. `CFDI40181`. |
| `CONCEPIMPC06` | Cada retención del concepto usa `TipoFactor` `Tasa` o `Cuota`. `CFDI40183` y `CFDI40184`. |
| `COMPIMPUESTOSC01` | Si existe `Impuestos` global, contiene al menos un traslado o una retención. |
| `COMPIMPUESTOSC02` | Si hay traslados globales gravados, se declara `TotalImpuestosTrasladados`. `CFDI40212`. |
| `COMPIMPUESTOSC03` | Si hay retenciones globales, se declara `TotalImpuestosRetenidos`. `CFDI40206`. |
| `CFDI40213` | Cada traslado global tiene `Base`, `Impuesto` y `TipoFactor`. El exento omite `TasaOCuota` e `Importe` y el gravado los incluye. |
| `CFDI40210` | El importe de cada retención global usa los decimales de la moneda. |
| `CFDI40214` | La base de cada traslado global usa los decimales de la moneda. |
| `CFDI40220` | El importe de cada traslado global gravado usa los decimales de la moneda. |

## Conciliación de importes

Las sumas se calculan con `SumasConceptos` y los decimales de la moneda. En comprobantes `T` y `P`, los códigos `TIPOCOMP` controlan el subtotal y el total de valor cero.

| Código | Comprobación |
| --- | --- |
| `SUMAS01` | `SubTotal` coincide con la suma redondeada de los importes de los conceptos. `CFDI40108`. |
| `SUMAS02` | `Descuento` coincide con la suma redondeada de los descuentos de los conceptos. El atributo se declara si algún concepto tiene descuento y se omite en los demás casos. `CFDI40111`. |
| `SUMAS03` | `Total` coincide con el subtotal menos descuentos, más traslados y menos retenciones, incluidos los impuestos locales cuando existen. `CFDI40119`. |
| `SUMAS04` | `TotalImpuestosTrasladados` coincide con los traslados agrupados. `CFDI40205`. |
| `SUMAS05` | Se declaran todos los grupos de traslados, incluidos los exentos. |
| `SUMAS06`, `SUMAS06:nnn` | Las bases e importes de los grupos de traslados coinciden con los de los conceptos. Los exentos se concilian por base. `CFDI40215`, `CFDI40216` y `CFDI40221`. |
| `SUMAS07` | Cada grupo de traslados corresponde a los conceptos y aparece una sola vez. `CFDI40218`. |
| `SUMAS08` | `TotalImpuestosRetenidos` coincide con las retenciones agrupadas. `CFDI40203`. |
| `SUMAS09` | Se declaran todos los grupos de retenciones. |
| `SUMAS10`, `SUMAS10:nnn` | Los importes de los grupos de retenciones coinciden con los conceptos. `CFDI40211`. |
| `SUMAS11` | Cada grupo de retenciones corresponde a los conceptos y aparece una sola vez. `CFDI40208`. |
| `SUMAS12` | El descuento calculado no excede el subtotal calculado. |

## Pagos 2.0

Los totales convierten cada `Monto`, base o impuesto declarado a MXN con `TipoCambioP`, suman los valores correspondientes y redondean a dos decimales al final. Para documentos en otra moneda, `PAGOS20MONTO01` estima el mínimo con `ImpPagado / EquivalenciaDR` y trunca la suma a los decimales de `MonedaP`, siguiendo `SumasPagos20` de PHP. Una diferencia en esa estimación genera un aviso. Los límites de variación cambiaria, el cálculo de intervalos de redondeo del SAT y la conciliación de `ImpuestosDR` con `ImpuestosP` quedan fuera de este control.

| Código | Comprobación |
| --- | --- |
| `PAGOS20XML01` | Un comprobante `P` incluye Pagos 2.0. Si el complemento existe, debe ser único, con versión `2.0`, un `Totales` y al menos un `Pago`. |
| `CRP20101` | El comprobante con Pagos 2.0 es de tipo `P`. |
| `CRP20102` | `Exportacion` es `01`. |
| `CRP20104` | `Moneda` del comprobante es `XXX`. |
| `CRP20111` | El comprobante contiene un solo concepto. |
| `CRP20112` | El concepto de pago omite nodos hijos. |
| `CRP20113` | `ClaveProdServ` del concepto es `84111506`. |
| `CRP20115` | `Cantidad` del concepto es uno. |
| `CRP20116` | `ClaveUnidad` del concepto es `ACT`. |
| `CRP20119` | `ValorUnitario` del concepto es cero. |
| `CRP20120` | `Importe` del concepto es cero. |
| `CRP20122` | `ObjetoImp` del concepto es `01`. |
| `CRP20201` | `TotalRetencionesIVA` coincide con la suma de retenciones de IVA en MXN. |
| `CRP20202` | `TotalRetencionesISR` coincide con la suma de retenciones de ISR en MXN. |
| `CRP20203` | `TotalRetencionesIEPS` coincide con la suma de retenciones de IEPS en MXN. |
| `CRP20204` | `TotalTrasladosBaseIVA16` coincide con la suma de bases de IVA al 16% en MXN. |
| `CRP20205` | `TotalTrasladosImpuestoIVA16` coincide con la suma de importes de IVA al 16% en MXN. |
| `CRP20206` | `TotalTrasladosBaseIVA8` coincide con la suma de bases de IVA al 8% en MXN. |
| `CRP20207` | `TotalTrasladosImpuestoIVA8` coincide con la suma de importes de IVA al 8% en MXN. |
| `CRP20208` | `TotalTrasladosBaseIVA0` coincide con la suma de bases de IVA al 0% en MXN. |
| `CRP20209` | `TotalTrasladosImpuestoIVA0` coincide con la suma de importes de IVA al 0% en MXN. |
| `CRP20210` | `TotalTrasladosBaseExento` coincide con la suma de bases exentas de IVA en MXN. |
| `CRP20211` | `MontoTotalPagos` coincide con la suma de `Monto` en MXN. |
| `CRP20212` | Se registra `FormaDePagoP` y su clave difiere de `99`. |
| `CRP20213` | Se registra `MonedaP` y su clave difiere de `XXX`. |
| `CRP20214` | `TipoCambioP` es positivo para monedas distintas de MXN. |
| `CRP20215` | `TipoCambioP` es uno para MXN. |
| `CRP20217` | La suma de los importes pagados de documentos en la moneda del pago no excede `Monto`. |
| `CRP20218` | `Monto` es positivo. |
| `CRP20219` | `Monto` usa los decimales de `MonedaP`. |
| `CRP20237` | `EquivalenciaDR` es positiva cuando las monedas del pago y del documento difieren. |
| `CRP20238` | `EquivalenciaDR` es uno cuando las monedas del pago y del documento coinciden. |
| `CRP20239` | `ImpSaldoAnt` es positivo. |
| `CRP20241` | `ImpPagado` es positivo. |
| `CRP20244` | `ImpSaldoInsoluto` es no negativo e igual al saldo anterior menos el importe pagado. |
| `PAGOS20MONTO01` | `Monto` cubre el mínimo estimado cuando hay documentos en otra moneda. |
