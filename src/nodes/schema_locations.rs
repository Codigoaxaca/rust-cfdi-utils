//! Manejo del atributo `xsi:schemaLocation`.

/// Pares *namespace → ubicación del XSD* de un atributo `xsi:schemaLocation`, en orden.
///
/// ```
/// use cfdiutils::nodes::SchemaLocations;
///
/// let mut locations = SchemaLocations::parse(
///     "http://www.sat.gob.mx/cfd/4 http://www.sat.gob.mx/sitio_internet/cfd/4/cfdv40.xsd",
/// );
/// locations.append("urn:x", "x.xsd");
/// assert!(locations.has("urn:x"));
/// assert_eq!(
///     locations.to_string(),
///     "http://www.sat.gob.mx/cfd/4 http://www.sat.gob.mx/sitio_internet/cfd/4/cfdv40.xsd urn:x x.xsd"
/// );
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SchemaLocations {
    pairs: Vec<(String, String)>,
}

impl SchemaLocations {
    /// Crea una colección vacía.
    pub fn new() -> Self {
        Self::default()
    }

    /// Interpreta el valor como pares separados por espacios en blanco.
    /// Un último elemento sin pareja se ignora.
    pub fn parse(value: &str) -> Self {
        Self::parse_with(value, false)
    }

    /// Interpreta el valor como pares; si `include_unpaired` es verdadero, un último
    /// namespace sin ubicación se incluye con ubicación vacía.
    pub fn parse_with(value: &str, include_unpaired: bool) -> Self {
        let components: Vec<&str> = value.split_whitespace().collect();
        let mut locations = Self::new();
        for pair in components.chunks(2) {
            match pair {
                [namespace, location] => locations.append(*namespace, *location),
                [namespace] if include_unpaired => locations.append(*namespace, ""),
                _ => {}
            }
        }
        locations
    }

    /// Interpreta el valor de forma tolerante: un componente seguido de otro que termina en
    /// `.xsd` es un par; un componente que no va seguido de un `.xsd` es un namespace sin ubicación.
    pub fn parse_strict_xsd(value: &str) -> Self {
        let components: Vec<&str> = value.split_whitespace().collect();
        let mut locations = Self::new();
        let mut index = 0;
        while index < components.len() {
            let namespace = components[index];
            match components.get(index + 1) {
                Some(location) if location.ends_with(".xsd") => {
                    locations.append(namespace, *location);
                    index += 2;
                }
                _ => {
                    locations.append(namespace, "");
                    index += 1;
                }
            }
        }
        locations
    }

    /// Indica si no hay pares.
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }

    /// Cantidad de pares.
    pub fn len(&self) -> usize {
        self.pairs.len()
    }

    /// Indica si existe el namespace.
    pub fn has(&self, namespace: &str) -> bool {
        self.pairs.iter().any(|(ns, _)| ns == namespace)
    }

    /// Ubicación de un namespace.
    pub fn get(&self, namespace: &str) -> Option<&str> {
        self.pairs
            .iter()
            .find(|(ns, _)| ns == namespace)
            .map(|(_, location)| location.as_str())
    }

    /// Agrega o reemplaza la ubicación de un namespace.
    pub fn append(&mut self, namespace: impl Into<String>, location: impl Into<String>) {
        let namespace = namespace.into();
        let location = location.into();
        match self.pairs.iter_mut().find(|(ns, _)| *ns == namespace) {
            Some((_, current)) => *current = location,
            None => self.pairs.push((namespace, location)),
        }
    }

    /// Elimina un namespace.
    pub fn remove(&mut self, namespace: &str) {
        self.pairs.retain(|(ns, _)| ns != namespace);
    }

    /// Conserva solo los pares que cumplan con el predicado.
    pub fn retain(&mut self, mut predicate: impl FnMut(&str, &str) -> bool) {
        self.pairs.retain(|(ns, location)| predicate(ns, location));
    }

    /// Namespaces registrados sin ubicación.
    pub fn namespaces_without_location(&self) -> Vec<&str> {
        self.pairs
            .iter()
            .filter(|(_, location)| location.is_empty())
            .map(|(ns, _)| ns.as_str())
            .collect()
    }

    /// Itera sobre los pares `(namespace, ubicación)`.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.pairs
            .iter()
            .map(|(ns, location)| (ns.as_str(), location.as_str()))
    }
}

impl std::fmt::Display for SchemaLocations {
    /// Valor para el atributo `xsi:schemaLocation` (los pares sin ubicación se omiten).
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut first = true;
        for (namespace, location) in self.iter().filter(|(_, l)| !l.is_empty()) {
            if !first {
                f.write_str(" ")?;
            }
            first = false;
            write!(f, "{namespace} {location}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_variants() {
        let value = "  a a.xsd\n b   b.xsd c ";
        assert_eq!(SchemaLocations::parse(value).len(), 2);
        let with_unpaired = SchemaLocations::parse_with(value, true);
        assert_eq!(with_unpaired.namespaces_without_location(), ["c"]);
        assert_eq!(with_unpaired.to_string(), "a a.xsd b b.xsd");
        let strict = SchemaLocations::parse_strict_xsd("x a a.xsd y b b.xsd");
        assert_eq!(strict.namespaces_without_location(), ["x", "y"]);
        assert_eq!(strict.get("b"), Some("b.xsd"));
    }
}
