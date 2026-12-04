# Documentación de cfdiutils

Guías de uso en español. La referencia completa de la API (con la descripción de cada atributo
de cada nodo del SAT) está en [docs.rs/cfdiutils](https://docs.rs/cfdiutils).

## Crear comprobantes

- [Crear un CFDI 4.0](crear/crear-cfdi-40.md): agregar nodos, calcular sumas, sellar y validar.
- [Crear un CFDI de retenciones 2.0](crear/crear-retenciones-20.md).
- [Elementos](crear/elementos.md): cómo funcionan los nodos tipados generados de los XSD del SAT.
- [Complementos](crear/complementos.md): lista de complementos y ejemplos de pagos, nómina,
  carta porte, comercio exterior, impuestos locales y más.

## Leer comprobantes

- [Lectura de CFDI](leer/leer-cfdi.md): `Cfdi`, nodos y el lector rápido `QuickReader`.
- [Limpieza de CFDI](leer/limpieza-cfdi.md): quitar addendas y datos ajenos al SAT sin alterar
  la cadena de origen.

## Validar comprobantes

- [Validación de CFDI](validar/validacion-cfdi.md): validar CFDI 4.0 recibidos o creados.
- [Validaciones de CFDI 4.0](validar/validaciones-40.md): catálogo de comprobaciones.
- [Validación XSD](validar/validacion-xsd.md): validar contra los esquemas del SAT (feature `xsd`).

## Componentes

- [Certificados y llaves](componentes/certificado.md): CSD y FIEL, firmar y verificar.
- [Cadena de origen](componentes/cadena-de-origen.md): generación con las hojas XSLT del SAT.
- [Estado de un CFDI en el SAT](componentes/estado-sat.md): vigente, cancelado, EFOS.
- [Nodos XML](componentes/nodos.md): leer, crear y escribir XML.
- [Recursos del SAT](componentes/xml-resolver.md): caché local de XSD, XSLT y certificados.

## Utilerías

- [Sumas de los conceptos](utilerias/sumas-conceptos.md).
- [RFC, régimen de capital, importes y monedas](utilerias/utilerias.md).

## Ejemplos ejecutables

En la carpeta [`examples/`](../examples) del repositorio:

```sh
cargo run --example crear_cfdi40          # crea y sella un CFDI 4.0 con el CSD de pruebas
cargo run --example certificado           # lee un certificado y firma
cargo run --example validar -- archivo.xml
cargo run --example estado_sat -- archivo.xml
```
