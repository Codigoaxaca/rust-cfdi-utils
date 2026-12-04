# Cómo contribuir

¡Gracias por tu interés! Los reportes de errores, las sugerencias y los *pull requests* son
bienvenidos. Escribe los mensajes, la documentación y los comentarios en español.

Al enviar una contribución aceptas que se distribuya bajo la
[Mozilla Public License 2.0](LICENSE), la licencia del proyecto.

## Preparar el entorno

```sh
git clone git@github.com:Codigoaxaca/rust-cfdi-utils.git
cd rust-cfdi-utils
cargo test
```

Varias pruebas (XSD y elementos generados) usan una copia local de los recursos del SAT. Clona
el espejo de dominio público y define la variable de entorno:

```sh
git clone https://github.com/phpcfdi/resources-sat-xml.git ../resources-sat-xml
export CFDIUTILS_TEST_SAT_RESOURCES="$PWD/../resources-sat-xml/resources"
cargo test --all-features
```

Las pruebas que acceden a servicios del SAT están marcadas con `#[ignore]`; ejecútalas con
`cargo test --all-features -- --ignored`.

## Antes de enviar un cambio

```sh
cargo fmt --all
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo clippy --all-targets --no-default-features -- -D warnings
cargo test --all-features
```

- Agrega pruebas para todo cambio de comportamiento.
- Los ejemplos de `docs/` se compilan como doctests: mantenlos correctos.
- Registra el cambio en `CHANGELOG.md`, en la sección *Sin publicar*.
- Usa commits pequeños y atómicos con mensajes del tipo `feat(modulo): descripción`.

## Elementos generados

El código de `src/elements/generated/` se genera a partir de los XSD del SAT; no lo edites a mano.
Para agregar un complemento o actualizar uno existente, modifica la tabla de
`xtask/src/elements/config.rs` y regenera:

```sh
cargo run -p xtask -- elements "$CFDIUTILS_TEST_SAT_RESOURCES"
cargo run -p xtask -- elements --check "$CFDIUTILS_TEST_SAT_RESOURCES"   # lo que revisa CI
```

Los métodos de ayuda escritos a mano van en `src/elements/extra/`.
