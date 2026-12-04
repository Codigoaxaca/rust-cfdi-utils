use std::fmt;

/// Estado de una comprobación.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Status {
    /// La comprobación encontró un incumplimiento.
    Error,
    /// La comprobación encontró un problema que requiere revisión.
    Warning,
    /// La comprobación quedó sin ejecutar o no aplica.
    #[default]
    None,
    /// La comprobación se completó correctamente.
    Ok,
}

impl Status {
    /// Devuelve Ok si se cumple la condición y Error en otro caso.
    pub fn when(condition: bool) -> Self {
        if condition { Self::Ok } else { Self::Error }
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Error => "ERROR",
            Self::Warning => "AVISO",
            Self::None => "SIN VALIDAR",
            Self::Ok => "OK",
        })
    }
}

/// Resultado individual identificado por un código estable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assert {
    /// Código de la comprobación.
    pub code: String,
    /// Descripción breve en español.
    pub title: String,
    /// Resultado de la comprobación.
    pub status: Status,
    /// Detalles del resultado, cuando están disponibles.
    pub explanation: String,
}

impl fmt::Display for Assert {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} — {}", self.status, self.code, self.title)?;
        if !self.explanation.is_empty() {
            write!(f, ". {}", self.explanation)?;
        }
        Ok(())
    }
}

/// Resultados únicos por código, en orden de primera inserción.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Asserts {
    items: Vec<Assert>,
    must_stop: bool,
}

impl Asserts {
    /// Crea una colección vacía.
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserta un resultado o actualiza los campos especificados del código existente.
    pub fn put(
        &mut self,
        code: &str,
        title: Option<&str>,
        status: Option<Status>,
        explanation: Option<&str>,
    ) -> &Assert {
        if let Some(index) = self.items.iter().position(|item| item.code == code) {
            let item = &mut self.items[index];
            if let Some(title) = title {
                title.clone_into(&mut item.title);
            }
            if let Some(status) = status {
                item.status = status;
            }
            if let Some(explanation) = explanation {
                explanation.clone_into(&mut item.explanation);
            }
            return item;
        }
        let index = self.items.len();
        self.items.push(Assert {
            code: code.to_owned(),
            title: title.unwrap_or_default().to_owned(),
            status: status.unwrap_or_default(),
            explanation: explanation.unwrap_or_default().to_owned(),
        });
        &self.items[index]
    }

    /// Actualiza el estado y, si se indica, la explicación de un código.
    pub fn put_status(&mut self, code: &str, status: Status, explanation: Option<&str>) -> &Assert {
        self.put(code, None, Some(status), explanation)
    }

    /// Busca un resultado por código.
    pub fn get(&self, code: &str) -> Option<&Assert> {
        self.items.iter().find(|item| item.code == code)
    }

    /// Itera sobre todos los resultados.
    pub fn iter(&self) -> std::slice::Iter<'_, Assert> {
        self.items.iter()
    }

    /// Número de resultados registrados.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Indica si la colección está vacía.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Itera sobre los resultados con el estado indicado.
    pub fn by_status(&self, status: Status) -> impl Iterator<Item = &Assert> {
        self.iter().filter(move |item| item.status == status)
    }

    /// Itera sobre los errores.
    pub fn errors(&self) -> impl Iterator<Item = &Assert> {
        self.by_status(Status::Error)
    }

    /// Itera sobre las advertencias.
    pub fn warnings(&self) -> impl Iterator<Item = &Assert> {
        self.by_status(Status::Warning)
    }

    /// Indica si existe algún error.
    pub fn has_errors(&self) -> bool {
        self.errors().next().is_some()
    }

    /// Indica si existe alguna advertencia.
    pub fn has_warnings(&self) -> bool {
        self.warnings().next().is_some()
    }

    /// Indica si un validador pidió detener la secuencia.
    pub fn must_stop(&self) -> bool {
        self.must_stop
    }

    /// Establece la señal para detener la secuencia de validadores.
    pub fn set_must_stop(&mut self, must_stop: bool) {
        self.must_stop = must_stop;
    }

    pub(super) fn register(&mut self, checks: &[(&str, &str)]) {
        for &(code, title) in checks {
            self.put(code, Some(title), None, None);
        }
    }

    pub(super) fn check(&mut self, code: &str, condition: bool, explanation: &str) {
        self.put_status(code, Status::when(condition), Some(explanation));
    }

    pub(super) fn merge(&mut self, other: Self) {
        for item in other.items {
            if let Some(current) = self
                .items
                .iter_mut()
                .find(|current| current.code == item.code)
            {
                *current = item;
            } else {
                self.items.push(item);
            }
        }
        self.must_stop |= other.must_stop;
    }
}

impl<'a> IntoIterator for &'a Asserts {
    type Item = &'a Assert;
    type IntoIter = std::slice::Iter<'a, Assert>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl fmt::Display for Asserts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, item) in self.iter().enumerate() {
            if index != 0 {
                writeln!(f)?;
            }
            write!(f, "{item}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actualiza_por_codigo_y_conserva_campos_omitidos() {
        let mut assertions = Asserts::new();
        assertions.put("A", Some("Primero"), None, Some("Detalle"));
        assertions.put("B", Some("Segundo"), Some(Status::Warning), None);
        assertions.put_status("A", Status::Error, None);
        assert_eq!(assertions.len(), 2);
        assert_eq!(assertions.iter().next().unwrap().code, "A");
        assert_eq!(assertions.errors().next().unwrap().title, "Primero");
        assert_eq!(assertions.errors().next().unwrap().explanation, "Detalle");
        assert_eq!(assertions.warnings().count(), 1);
        assert!(assertions.to_string().contains("ERROR A"));
    }
}
