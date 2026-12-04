# Lectura de CFDI

Para leer un CFDI existente usa `cfdiutils::Cfdi`. Valida que el nodo raíz sea
`cfdi:Comprobante` con el namespace y la versión correctos (3.2, 3.3 o 4.0).

```rust
use cfdiutils::{Cfdi, CfdiVersion};

let cfdi = Cfdi::from_file("tests/assets/cfdi40-real.xml")?;
assert_eq!(cfdi.version(), CfdiVersion::V40);

// el contenido original
let xml: &str = cfdi.source();

// el nodo raíz cfdi:Comprobante
let comprobante = cfdi.node();
println!("Total: {}", comprobante.attr("Total"));

// datos del timbre
if let Some(uuid) = cfdi.uuid() {
    println!("UUID: {uuid}");
}
# let _ = xml;
# Ok::<(), cfdiutils::Error>(())
```

Con el nodo raíz puedes usar todas las funciones de [nodos](../componentes/nodos.md).

## Lector rápido

`QuickReader` es una forma de navegar el CFDI **sin prefijos** y **sin distinguir mayúsculas**,
ideal para exportar datos (a JSON, a una plantilla de PDF...). Nunca falla: si un elemento o
atributo no existe obtienes un lector vacío o una cadena vacía.

```rust
use cfdiutils::Cfdi;

let cfdi = Cfdi::from_file("tests/assets/cfdi40-real.xml")?;
let comprobante = cfdi.quick_reader();

// atributos: con attr() o con corchetes
println!("{}", comprobante.attr("version"));
println!("{}", &comprobante["Total"]);

// primer hijo con child(); rutas con path()
let tfd = comprobante.child("complemento").child("timbreFiscalDigital");
println!("UUID {}", tfd.attr("uuid"));
println!("Fecha {}", comprobante.path("Complemento/TimbreFiscalDigital").attr("FechaTimbrado"));

// todos los hijos con un nombre
for concepto in comprobante.child("conceptos").children("concepto") {
    println!("{} x {}", &concepto["Cantidad"], &concepto["Descripcion"]);
}

// encadenar elementos inexistentes no falla
assert_eq!(comprobante.child("no").child("existe").attr("x"), "");
assert!(!comprobante.child("no").exists());
# Ok::<(), cfdiutils::Error>(())
```

## CFDI con errores de XML

Muchos CFDI recibidos tienen addendas u otros datos ajenos al SAT que impiden validarlos.
Consulta la [limpieza de CFDI](limpieza-cfdi.md).
