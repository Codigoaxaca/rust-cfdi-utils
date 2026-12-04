# Sumas de los conceptos

`cfdiutils::sumas::SumasConceptos` calcula, a partir de los conceptos de un comprobante
(CFDI 3.3 o 4.0), los importes que van en el nodo raíz y en `cfdi:Impuestos`:

- `SubTotal`, `Descuento` y `Total`;
- `TotalImpuestosTrasladados` y `TotalImpuestosRetenidos`;
- los traslados agrupados por *impuesto + tipo de factor + tasa o cuota* (con su `Base`
  en CFDI 4.0), los exentos agrupados por impuesto y las retenciones agrupadas por impuesto;
- los totales del complemento de impuestos locales (`implocal:ImpuestosLocales`).

Todas las operaciones usan aritmética decimal exacta (`rust_decimal`), sin errores de
punto flotante, y redondean como lo hace el SAT (mitad hacia arriba, alejándose de cero).

```rust
use cfdiutils::nodes::Node;
use cfdiutils::sumas::SumasConceptos;
use rust_decimal_macros::dec;

let mut comprobante = Node::from_xml(r#"<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4" Version="4.0">
  <cfdi:Conceptos>
    <cfdi:Concepto Importe="100.00" Descuento="10.00">
      <cfdi:Impuestos><cfdi:Traslados>
        <cfdi:Traslado Base="90.00" Impuesto="002" TipoFactor="Tasa" TasaOCuota="0.160000" Importe="14.40"/>
      </cfdi:Traslados></cfdi:Impuestos>
    </cfdi:Concepto>
  </cfdi:Conceptos>
</cfdi:Comprobante>"#)?;

let sumas = SumasConceptos::new(&comprobante, 2);
assert_eq!(sumas.subtotal(), dec!(100.00));
assert_eq!(sumas.descuento(), dec!(10.00));
assert_eq!(sumas.impuestos_trasladados(), dec!(14.40));
assert_eq!(sumas.total(), dec!(104.40));

for traslado in sumas.traslados() {
    println!("{} {} {}: base {} importe {}",
        traslado.impuesto, traslado.tipo_factor, traslado.tasa_o_cuota,
        traslado.base, traslado.importe);
}

// escribe los atributos y el nodo cfdi:Impuestos en el comprobante
sumas.write_to(&mut comprobante);
assert_eq!(comprobante.attr("Total"), "104.40");
assert_eq!(comprobante.search_attribute(&["cfdi:Impuestos"], "TotalImpuestosTrasladados"), "14.40");
# Ok::<(), cfdiutils::Error>(())
```

Normalmente no necesitas usarlo directamente: `CfdiCreator40::add_sumas_conceptos` lo hace por
ti (ver [crear un CFDI 4.0](../crear/crear-cfdi-40.md)).

## Qué escribe `write_to`

- `SubTotal` y `Total` con la precisión indicada.
- `Descuento`, solo si algún concepto tiene descuento o si la suma es mayor a cero.
- Reconstruye `cfdi:Impuestos` (retenciones primero y luego traslados, como lo pide el XSD);
  si no hay impuestos, lo elimina.
- En CFDI 4.0 incluye la `Base` de cada traslado y los traslados exentos.
- Si existe el complemento de impuestos locales actualiza `TotaldeTraslados` y
  `TotaldeRetenciones`; si no tiene impuestos, lo elimina junto con un
  `cfdi:Complemento` que haya quedado vacío.

## Precisión

El segundo parámetro de `SumasConceptos::new` es el número de decimales. Para usar los
decimales de la moneda del comprobante:

```rust
use cfdiutils::utils::CurrencyDecimals;

let precision = CurrencyDecimals::known_decimals("MXN").unwrap_or(2);
assert_eq!(precision, 2);
assert_eq!(CurrencyDecimals::known_decimals("XXX"), Some(0));
assert_eq!(CurrencyDecimals::known_decimals("JPY"), None); // usa tu propio valor predeterminado
```
