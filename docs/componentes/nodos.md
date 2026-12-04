# Nodos

El módulo `cfdiutils::nodes` contiene la estructura base de toda la librería: [`Node`],
un elemento XML con:

- **nombre** tal como se escribe en el XML, incluyendo el prefijo (`cfdi:Concepto`);
- **atributos** en el orden en que se agregaron (las declaraciones `xmlns:*` y
  `xsi:schemaLocation` son atributos normales);
- **hijos**, con un *orden de hijos* opcional que hace que cada nuevo hijo se inserte en
  el lugar correcto;
- **valor**, el contenido de texto del elemento.

Los [elementos](../crear/elementos.md) (`cfdi40::Comprobante`, `pagos20::Pago`, ...) son
nodos con métodos de ayuda, por lo que todo lo que se explica aquí también aplica a ellos.

## Leer un XML

```rust
use cfdiutils::nodes::Node;

let xml = r#"<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4" Version="4.0" Total="116.00">
    <cfdi:Emisor Rfc="EKU9003173C9" Nombre="ESCUELA KEMPER URGATE"/>
    <cfdi:Conceptos>
        <cfdi:Concepto Importe="50.00"/>
        <cfdi:Concepto Importe="50.00"/>
    </cfdi:Conceptos>
</cfdi:Comprobante>"#;

let comprobante = Node::from_xml(xml)?;

// atributos: cadena vacía si no existe
assert_eq!(comprobante.attr("Total"), "116.00");
assert_eq!(&comprobante["Total"], "116.00");
assert_eq!(comprobante.get_attribute("Descuento"), None);

// búsqueda por ruta de nombres de hijos
let emisor = comprobante.search_node(&["cfdi:Emisor"]).unwrap();
assert_eq!(emisor.attr("Rfc"), "EKU9003173C9");
assert_eq!(comprobante.search_attribute(&["cfdi:Emisor"], "Nombre"), "ESCUELA KEMPER URGATE");
assert_eq!(comprobante.search_nodes(&["cfdi:Conceptos", "cfdi:Concepto"]).len(), 2);

// recorrido de todos los descendientes en orden de documento
let total_nodos = comprobante.descendants().count();
assert_eq!(total_nodos, 5);
# Ok::<(), cfdiutils::Error>(())
```

## Crear y modificar nodos

```rust
use cfdiutils::attrs;
use cfdiutils::nodes::Node;

let mut root = Node::with_attributes("cfdi:Comprobante", attrs! {
    "xmlns:cfdi" => "http://www.sat.gob.mx/cfd/4",
    "Version" => "4.0",
});
root.add_child(Node::with_attributes("cfdi:Emisor", [("Rfc", "EKU9003173C9")]));
root.set_attribute("Folio", 123);
root.set_attribute("Serie", None::<&str>); // None elimina el atributo

println!("{}", root.to_xml());
```

### La macro `attrs!`

Los atributos se pueden pasar como cualquier colección de pares `(nombre, valor)`:
arreglos de tuplas, `Vec`, `HashMap`, `BTreeMap`... Para mezclar tipos de valores
(`&str`, `String`, enteros, `Decimal`, fechas de jiff, `Option`) usa la macro `attrs!`:

```rust
use cfdiutils::attrs;
use rust_decimal::Decimal;

let folio = String::from("A-15");
let descuento: Option<Decimal> = None;
let atributos = attrs! {
    "Folio" => folio,
    "SubTotal" => Decimal::new(10000, 2),
    "Descuento" => descuento,   // None: no se agrega
    "Exportacion" => "01",
};
# let _ = atributos;
```

No se aceptan `f32`/`f64` a propósito: los importes de un CFDI deben formatearse
explícitamente (`cfdiutils::utils::format_decimal`) para no perder precisión.

## Orden de los hijos

El SAT define en sus XSD el orden en que deben aparecer los nodos. Si un nodo tiene un orden de
hijos, `add_child` inserta cada hijo en su lugar; los nombres desconocidos van al final.

```rust
use cfdiutils::nodes::{Node, XmlWriterOptions};

let mut comprobante = Node::new("cfdi:Comprobante");
comprobante.set_children_order(&["cfdi:Emisor", "cfdi:Receptor", "cfdi:Conceptos"]);
comprobante.add_child(Node::new("cfdi:Conceptos"));
comprobante.add_child(Node::new("cfdi:Receptor"));
comprobante.add_child(Node::new("cfdi:Emisor"));

assert_eq!(
    comprobante.to_xml_with(&XmlWriterOptions::compact()),
    "<cfdi:Comprobante><cfdi:Emisor/><cfdi:Receptor/><cfdi:Conceptos/></cfdi:Comprobante>"
);
```

Los elementos tipados ya traen su orden de hijos, por lo que normalmente no necesitas hacer esto.

## Exportar a XML

- `node.to_xml()`: con declaración `<?xml ...?>` e indentación de dos espacios.
- `node.to_xml_with(&XmlWriterOptions::compact())`: en una sola línea y sin declaración.
- `XmlWriterOptions::pretty().with_indent(Some("\t"))`: indentación personalizada.

Los saltos de línea y tabuladores dentro de los atributos se escriben como referencias de
carácter (`&#10;`) para que no se pierdan con la normalización de XML.

## Mover definiciones de espacios de nombres

El Anexo 20 pide que las declaraciones `xmlns:*` y los `xsi:schemaLocation` de los complementos
estén en el nodo raíz. `NsDefinitionsMover::sat()` las mueve (solo las del SAT). Hacerlo no altera
la cadena de origen.

```rust
use cfdiutils::nodes::{Node, NsDefinitionsMover};

let mut comprobante = Node::from_xml(r#"<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4">
  <cfdi:Complemento>
    <leyendasFisc:LeyendasFiscales xmlns:leyendasFisc="http://www.sat.gob.mx/leyendasFiscales" version="1.0"/>
  </cfdi:Complemento>
</cfdi:Comprobante>"#)?;
NsDefinitionsMover::sat().process(&mut comprobante);
assert_eq!(comprobante.attr("xmlns:leyendasFisc"), "http://www.sat.gob.mx/leyendasFiscales");
# Ok::<(), cfdiutils::Error>(())
```

## Limitaciones

`Node` guarda un solo valor de texto por elemento: no conserva comentarios, instrucciones de
proceso ni la posición exacta del texto en contenido mixto. Es suficiente para CFDI, cuyos
elementos solo contienen atributos e hijos.

[`Node`]: https://docs.rs/cfdiutils/latest/cfdiutils/nodes/struct.Node.html
