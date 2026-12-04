# Limpieza de un CFDI

Después de que un CFDI fue sellado y timbrado, es común que se le agregue información que
no forma parte de la cadena de origen (el SAT lo permite). El caso típico es la `cfdi:Addenda`.
Si esa información tiene errores de XML o hace referencia a esquemas que no se pueden obtener,
la validación del CFDI falla aunque el sello sea correcto.

`cfdiutils::cleaner::Cleaner` limpia el CFDI **sin alterar la cadena de origen**:

1. Cambia `xmlns:schemaLocation` (error común) por `xsi:schemaLocation`.
2. Quita `xmlns="http://www.sat.gob.mx/cfd/3"` cuando también existe con prefijo `cfdi`.
3. Quita el nodo `cfdi:Addenda`.
4. Quita de `xsi:schemaLocation` los namespaces que no van seguidos de un archivo `.xsd`.
5. Quita los nodos cuyo namespace no es del SAT (`http://www.sat.gob.mx/`) ni del W3C.
6. Quita de `xsi:schemaLocation` los pares que no son del SAT ni del W3C.
7. Quita las declaraciones de namespaces ajenos al SAT que ya no se usan.
8. Une varios `cfdi:Complemento` en uno solo, conservando el orden.
9. Corrige las URL conocidas de los XSD del SAT (mayúsculas, rutas antiguas del TFD).

## Uso

```rust
use cfdiutils::cleaner::Cleaner;

let sucio = std::fs::read_to_string("tests/assets/cleaner/v32-dirty.xml")?;

// forma rápida: XML limpio como texto
let limpio: String = Cleaner::clean_xml(&sucio)?;

// o el nodo limpio para seguir trabajando con él
let comprobante = Cleaner::new().clean(&sucio)?;
assert!(comprobante.first_child("cfdi:Addenda").is_none());

// sin las correcciones de texto previas a la lectura (pasos 1 y 2)
let comprobante = Cleaner::without_before_load().clean(&sucio)?;
# let _ = (limpio, comprobante);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Cada paso también está disponible como función pública (`remove_addenda`,
`remove_non_sat_ns_nodes`, `collapse_comprobante_complemento`, ...) por si quieres
armar tu propio proceso.

## Consideraciones

- El resultado se vuelve a escribir con indentación: los espacios entre elementos pueden
  cambiar, lo cual no altera la cadena de origen de los nodos que define el SAT.
- Hay una prueba automática que verifica que la cadena de origen sea idéntica antes y
  después de limpiar varios CFDI reales.
