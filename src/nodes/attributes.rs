//! Colección ordenada de atributos de un nodo.

use std::borrow::Cow;
use std::fmt;

/// Conversión de un valor a valor de atributo.
///
/// Un valor `None` significa "sin valor": al establecerlo, el atributo se elimina
/// (mismo comportamiento que asignar `null` en la librería PHP).
///
/// Se implementa para cadenas, enteros, `bool`, [`rust_decimal::Decimal`] y `Option<T>`.
/// No se implementa para `f32`/`f64` a propósito: los importes de un CFDI deben
/// formatearse explícitamente para no perder precisión.
pub trait IntoAttributeValue {
    /// Convierte el valor; `None` elimina el atributo.
    fn into_attribute_value(self) -> Option<String>;
}

impl IntoAttributeValue for String {
    fn into_attribute_value(self) -> Option<String> {
        Some(self)
    }
}

impl IntoAttributeValue for &String {
    fn into_attribute_value(self) -> Option<String> {
        Some(self.clone())
    }
}

impl IntoAttributeValue for &str {
    fn into_attribute_value(self) -> Option<String> {
        Some(self.to_owned())
    }
}

impl IntoAttributeValue for Cow<'_, str> {
    fn into_attribute_value(self) -> Option<String> {
        Some(self.into_owned())
    }
}

impl IntoAttributeValue for char {
    fn into_attribute_value(self) -> Option<String> {
        Some(self.to_string())
    }
}

impl IntoAttributeValue for bool {
    fn into_attribute_value(self) -> Option<String> {
        Some(self.to_string())
    }
}

impl IntoAttributeValue for rust_decimal::Decimal {
    fn into_attribute_value(self) -> Option<String> {
        Some(self.to_string())
    }
}

impl IntoAttributeValue for &rust_decimal::Decimal {
    fn into_attribute_value(self) -> Option<String> {
        Some(self.to_string())
    }
}

/// Fecha y hora en el formato de los CFDI: `AAAA-MM-DDThh:mm:ss` (hora local, sin zona y sin
/// fracciones de segundo).
impl IntoAttributeValue for jiff::civil::DateTime {
    fn into_attribute_value(self) -> Option<String> {
        Some(format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
            self.year(),
            self.month(),
            self.day(),
            self.hour(),
            self.minute(),
            self.second()
        ))
    }
}

/// Fecha y hora **local de su zona horaria** en el formato de los CFDI
/// (`AAAA-MM-DDThh:mm:ss`). Por ejemplo, `Timestamp::now().in_tz("America/Cancun")`.
impl IntoAttributeValue for &jiff::ZonedDateTime {
    fn into_attribute_value(self) -> Option<String> {
        self.datetime().into_attribute_value()
    }
}

/// Igual que `&ZonedDateTime`: la fecha y hora local de su zona horaria.
impl IntoAttributeValue for jiff::ZonedDateTime {
    fn into_attribute_value(self) -> Option<String> {
        self.datetime().into_attribute_value()
    }
}

/// Fecha en el formato `AAAA-MM-DD`.
impl IntoAttributeValue for jiff::civil::Date {
    fn into_attribute_value(self) -> Option<String> {
        Some(format!(
            "{:04}-{:02}-{:02}",
            self.year(),
            self.month(),
            self.day()
        ))
    }
}

macro_rules! impl_into_attribute_value_int {
    ($($t:ty),*) => {
        $(
            impl IntoAttributeValue for $t {
                fn into_attribute_value(self) -> Option<String> {
                    Some(self.to_string())
                }
            }
        )*
    };
}

impl_into_attribute_value_int!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

impl<T: IntoAttributeValue> IntoAttributeValue for Option<T> {
    fn into_attribute_value(self) -> Option<String> {
        self.and_then(IntoAttributeValue::into_attribute_value)
    }
}

/// Cualquier colección de pares `(nombre, valor)` que se pueda usar como atributos.
///
/// Se implementa automáticamente para todo `IntoIterator<Item = (K, V)>` donde `K: Into<String>`
/// y `V:` [`IntoAttributeValue`]: arreglos de tuplas, `Vec`, `HashMap`, `BTreeMap`, el resultado
/// de la macro [`attrs!`](crate::attrs), etc.
///
/// ```
/// use cfdiutils::nodes::Node;
///
/// let mut node = Node::new("cfdi:Receptor");
/// node.add_attributes([("Rfc", "XAXX010101000"), ("UsoCFDI", "S01")]);
/// node.add_attributes(std::collections::BTreeMap::from([("Nombre", "PUBLICO EN GENERAL")]));
/// assert_eq!(node.attributes().len(), 3);
/// ```
pub trait IntoAttributes {
    /// Convierte la colección en pares `(nombre, valor)`; un valor `None` elimina el atributo.
    fn into_attributes(self) -> Vec<(String, Option<String>)>;
}

impl<I, K, V> IntoAttributes for I
where
    I: IntoIterator<Item = (K, V)>,
    K: Into<String>,
    V: IntoAttributeValue,
{
    fn into_attributes(self) -> Vec<(String, Option<String>)> {
        self.into_iter()
            .map(|(name, value)| (name.into(), value.into_attribute_value()))
            .collect()
    }
}

/// Atributos de un nodo XML, conservando el orden de inserción.
///
/// Los nombres se manejan tal como se escriben en el XML, incluyendo prefijos,
/// por ejemplo `xmlns:cfdi` o `xsi:schemaLocation`.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Attributes {
    items: Vec<(String, String)>,
}

impl Attributes {
    /// Crea una colección vacía.
    pub fn new() -> Self {
        Self::default()
    }

    /// Obtiene el valor de un atributo si existe.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.items
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    /// Obtiene el valor de un atributo o una cadena vacía si no existe.
    pub fn value(&self, name: &str) -> &str {
        self.get(name).unwrap_or("")
    }

    /// Indica si el atributo existe.
    pub fn contains(&self, name: &str) -> bool {
        self.items.iter().any(|(key, _)| key == name)
    }

    /// Establece un atributo. Si ya existía, conserva su posición y reemplaza el valor.
    /// Si el valor es `None` el atributo se elimina.
    ///
    /// # Panics
    ///
    /// Si el nombre no es un nombre XML válido: escribirlo permitiría inyectar contenido en
    /// el XML. Verifica los nombres que provienen de datos externos con
    /// [`is_valid_xml_name`](super::is_valid_xml_name).
    pub fn set(&mut self, name: impl Into<String>, value: impl IntoAttributeValue) -> &mut Self {
        let name = name.into();
        match value.into_attribute_value() {
            None => {
                self.remove(&name);
            }
            Some(value) => {
                assert!(
                    super::is_valid_xml_name(&name),
                    "nombre de atributo XML inválido: {name:?}"
                );
                match self.items.iter_mut().find(|(key, _)| *key == name) {
                    Some((_, current)) => *current = value,
                    None => self.items.push((name, value)),
                }
            }
        }
        self
    }

    /// Agrega o reemplaza varios atributos.
    pub fn extend(&mut self, attributes: impl IntoAttributes) -> &mut Self {
        for (name, value) in attributes.into_attributes() {
            self.set(name, value);
        }
        self
    }

    /// Elimina un atributo y devuelve su valor si existía.
    pub fn remove(&mut self, name: &str) -> Option<String> {
        let index = self.items.iter().position(|(key, _)| key == name)?;
        Some(self.items.remove(index).1)
    }

    /// Elimina todos los atributos.
    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// Conserva solo los atributos que cumplan con el predicado.
    pub fn retain(&mut self, mut predicate: impl FnMut(&str, &str) -> bool) {
        self.items.retain(|(key, value)| predicate(key, value));
    }

    /// Cantidad de atributos.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Indica si no hay atributos.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Itera sobre los pares `(nombre, valor)` en orden de inserción.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (&str, &str)> + DoubleEndedIterator {
        self.items
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
    }

    /// Itera sobre los nombres de los atributos.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.items.iter().map(|(key, _)| key.as_str())
    }
}

impl fmt::Debug for Attributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

impl<K, V> FromIterator<(K, V)> for Attributes
where
    K: Into<String>,
    V: IntoAttributeValue,
{
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        let mut attributes = Attributes::new();
        attributes.extend(iter);
        attributes
    }
}

impl<'a> IntoIterator for &'a Attributes {
    type Item = (&'a str, &'a str);
    type IntoIter = std::iter::Map<
        std::slice::Iter<'a, (String, String)>,
        fn(&'a (String, String)) -> (&'a str, &'a str),
    >;

    fn into_iter(self) -> Self::IntoIter {
        fn as_pair(item: &(String, String)) -> (&str, &str) {
            (item.0.as_str(), item.1.as_str())
        }
        self.items.iter().map(as_pair)
    }
}

impl std::ops::Index<&str> for Attributes {
    type Output = str;

    /// Devuelve el valor del atributo o una cadena vacía si no existe.
    fn index(&self, name: &str) -> &str {
        self.value(name)
    }
}

/// Construye una lista de atributos con valores heterogéneos.
///
/// Cada valor puede ser cualquier tipo que implemente
/// [`IntoAttributeValue`](crate::nodes::IntoAttributeValue): `&str`, `String`, enteros,
/// `Decimal` u `Option<T>` (un `None` hace que el atributo no se establezca).
///
/// ```
/// use cfdiutils::attrs;
/// use cfdiutils::nodes::Node;
///
/// let folio = String::from("123");
/// let descuento: Option<&str> = None;
/// let node = Node::with_attributes("cfdi:Comprobante", attrs! {
///     "Serie" => "A",
///     "Folio" => folio,
///     "Descuento" => descuento,
/// });
/// assert_eq!(node.attr("Folio"), "123");
/// assert!(!node.has_attribute("Descuento"));
/// ```
#[macro_export]
macro_rules! attrs {
    () => {
        ::std::vec::Vec::<(::std::string::String, ::std::option::Option<::std::string::String>)>::new()
    };
    ($($name:expr => $value:expr),+ $(,)?) => {
        ::std::vec![
            $((
                ::std::string::String::from($name),
                $crate::nodes::IntoAttributeValue::into_attribute_value($value),
            )),+
        ]
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_preserves_position_and_none_removes() {
        let mut attrs = Attributes::new();
        attrs.set("a", "1").set("b", "2").set("c", "3");
        attrs.set("b", "x");
        assert_eq!(attrs.names().collect::<Vec<_>>(), ["a", "b", "c"]);
        assert_eq!(attrs.value("b"), "x");
        attrs.set("a", None::<&str>);
        assert_eq!(attrs.names().collect::<Vec<_>>(), ["b", "c"]);
        assert_eq!(&attrs["missing"], "");
    }

    #[test]
    fn macro_accepts_mixed_values() {
        let total = rust_decimal::Decimal::new(11600, 2);
        let list = attrs! {"Total" => total, "Folio" => 15u32, "Serie" => String::from("A")};
        let attrs: Attributes = list.into_iter().collect();
        assert_eq!(attrs.value("Total"), "116.00");
        assert_eq!(attrs.value("Folio"), "15");
        assert_eq!(attrs.value("Serie"), "A");
    }
}
