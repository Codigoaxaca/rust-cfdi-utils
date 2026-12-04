//! Modelo de un módulo: tipos de Rust (uno por definición distinta de elemento) y sus nombres.

use std::collections::{BTreeMap, VecDeque};

use super::config::ModuleConfig;
use super::xsd::{ElementDef, Result};

/// Tipo de Rust a generar.
pub struct TypeInfo {
    /// Nombre del tipo de Rust.
    pub name: String,
    /// Definición (de la primera aparición).
    pub def: ElementDef,
    /// Es un elemento raíz del esquema.
    pub is_root: bool,
    /// Elementos padre (nombres de tipos de Rust) donde aparece.
    pub parents: Vec<String>,
}

/// Módulo a generar.
pub struct Module<'c> {
    pub config: &'c ModuleConfig,
    pub namespace: String,
    pub prefix: String,
    pub xsd_url: String,
    pub types: Vec<TypeInfo>,
    keys: BTreeMap<(String, String), usize>,
}

impl<'c> Module<'c> {
    pub fn new(
        config: &'c ModuleConfig,
        namespace: String,
        prefix: String,
        roots: Vec<ElementDef>,
    ) -> Result<Self> {
        // recorrido a lo ancho: (ruta de nombres locales, definición, índice de la aparición padre)
        struct Occurrence<'a> {
            path: Vec<String>,
            def: &'a ElementDef,
            parent: Option<usize>,
        }
        let mut occurrences: Vec<Occurrence> = Vec::new();
        let mut queue: VecDeque<Occurrence> = roots
            .iter()
            .map(|def| Occurrence {
                path: vec![def.local.clone()],
                def,
                parent: None,
            })
            .collect();
        while let Some(occurrence) = queue.pop_front() {
            let index = occurrences.len();
            for child in &occurrence.def.children {
                let mut path = occurrence.path.clone();
                path.push(child.element.local.clone());
                queue.push_back(Occurrence {
                    path,
                    def: &child.element,
                    parent: Some(index),
                });
            }
            occurrences.push(occurrence);
        }

        // clases: por nombre local, una por firma distinta (en orden de primera aparición)
        struct Class {
            local: String,
            signature: String,
            occurrences: Vec<usize>,
        }
        let mut classes: Vec<Class> = Vec::new();
        let mut class_of: Vec<usize> = Vec::with_capacity(occurrences.len());
        for (index, occurrence) in occurrences.iter().enumerate() {
            let signature = occurrence.def.signature();
            let position = classes.iter().position(|class| {
                class.local == occurrence.def.local && class.signature == signature
            });
            let class_index = match position {
                Some(position) => {
                    classes[position].occurrences.push(index);
                    position
                }
                None => {
                    classes.push(Class {
                        local: occurrence.def.local.clone(),
                        signature,
                        occurrences: vec![index],
                    });
                    classes.len() - 1
                }
            };
            class_of.push(class_index);
        }

        // nombres: primero los forzados en la configuración
        let mut used_overrides = vec![false; config.names.len()];
        let overrides: Vec<Option<String>> = classes
            .iter()
            .map(|class| {
                config
                    .names
                    .iter()
                    .enumerate()
                    .find_map(|(index, (suffix, name))| {
                        let matches = class.occurrences.iter().any(|&occurrence| {
                            let path = occurrences[occurrence].path.join("/");
                            path == *suffix || path.ends_with(&format!("/{suffix}"))
                        });
                        matches.then(|| {
                            used_overrides[index] = true;
                            name.to_string()
                        })
                    })
            })
            .collect();
        let mut names: Vec<String> = Vec::with_capacity(classes.len());
        for (class_index, class) in classes.iter().enumerate() {
            let same_local: Vec<usize> = classes
                .iter()
                .enumerate()
                .filter(|(_, other)| other.local == class.local)
                .map(|(index, _)| index)
                .collect();
            // el nombre simple es para la primera definición (la menos profunda) sin nombre forzado
            let plain = same_local
                .iter()
                .copied()
                .find(|&index| overrides[index].is_none());
            let override_name = overrides[class_index].clone();
            let name = if let Some(name) = override_name {
                name
            } else if plain == Some(class_index) {
                upper_camel(&class.local)
            } else {
                // desambiguar con el ancestro más cercano que difiere de las otras definiciones
                let own = ancestors(&occurrences[class.occurrences[0]].path);
                let mut depth = 0;
                for &other in same_local.iter().filter(|&&other| other != class_index) {
                    let theirs = ancestors(&occurrences[classes[other].occurrences[0]].path);
                    let differ = (0..own.len())
                        .find(|&i| theirs.get(i) != Some(&own[i]))
                        .unwrap_or(own.len().saturating_sub(1));
                    depth = depth.max(differ);
                }
                let ancestor = own.get(depth).ok_or_else(|| {
                    format!(
                        "{}: no se pudo desambiguar el elemento {}",
                        config.module, class.local
                    )
                })?;
                format!("{}{}", upper_camel(ancestor), upper_camel(&class.local))
            };
            names.push(name);
        }
        for (index, used) in used_overrides.iter().enumerate() {
            if !used {
                return Err(format!(
                    "{}: el nombre forzado {:?} no coincide con ningún elemento",
                    config.module, config.names[index]
                ));
            }
        }
        let mut seen = BTreeMap::new();
        for (index, name) in names.iter().enumerate() {
            if let Some(previous) = seen.insert(name.clone(), index) {
                return Err(format!(
                    "{}: el nombre de tipo {name} se repite ({} y {}); agrega un nombre forzado en la configuración",
                    config.module, classes[previous].local, classes[index].local
                ));
            }
        }

        let mut types: Vec<TypeInfo> = classes
            .iter()
            .enumerate()
            .map(|(index, class)| TypeInfo {
                name: names[index].clone(),
                def: occurrences[class.occurrences[0]].def.clone(),
                is_root: class
                    .occurrences
                    .iter()
                    .any(|&occurrence| occurrences[occurrence].parent.is_none()),
                parents: Vec::new(),
            })
            .collect();
        for (index, occurrence) in occurrences.iter().enumerate() {
            if let Some(parent) = occurrence.parent {
                let parent_name = names[class_of[parent]].clone();
                let parents = &mut types[class_of[index]].parents;
                if !parents.contains(&parent_name) {
                    parents.push(parent_name);
                }
            }
        }
        let keys = classes
            .iter()
            .enumerate()
            .map(|(index, class)| ((class.local.clone(), class.signature.clone()), index))
            .collect();

        let xsd_url = format!("http://{}", config.xsd);
        Ok(Self {
            config,
            namespace,
            prefix,
            xsd_url,
            types,
            keys,
        })
    }

    /// Tipo de Rust que corresponde a una definición de elemento.
    pub fn type_of(&self, def: &ElementDef) -> &TypeInfo {
        let index = self.keys[&(def.local.clone(), def.signature())];
        &self.types[index]
    }

    /// Nombre XML calificado (`prefijo:Local`).
    pub fn qualified(&self, local: &str) -> String {
        format!("{}:{local}", self.prefix)
    }
}

/// Ancestros de la ruta, del más cercano al más lejano (sin el propio elemento).
fn ancestors(path: &[String]) -> Vec<String> {
    path[..path.len() - 1].iter().rev().cloned().collect()
}

/// Convierte un nombre XML a `UpperCamelCase`.
pub fn upper_camel(name: &str) -> String {
    let mut result = String::new();
    let mut upper = true;
    for ch in name.chars() {
        if ch == '_' || ch == '-' || ch == '.' {
            upper = true;
            continue;
        }
        if upper {
            result.extend(ch.to_uppercase());
            upper = false;
        } else {
            result.push(ch);
        }
    }
    result
}

/// Convierte un nombre XML a `snake_case` (`ImpuestosDR` → `impuestos_dr`).
pub fn snake(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut result = String::new();
    for (index, &ch) in chars.iter().enumerate() {
        if ch == '-' || ch == '.' || ch == '_' {
            if !result.ends_with('_') && !result.is_empty() {
                result.push('_');
            }
            continue;
        }
        if ch.is_uppercase() && index > 0 {
            let previous = chars[index - 1];
            let next = chars.get(index + 1).copied();
            let boundary = previous.is_lowercase()
                || previous.is_ascii_digit()
                || (previous.is_uppercase() && next.is_some_and(char::is_lowercase));
            if boundary && !result.ends_with('_') {
                result.push('_');
            }
        }
        result.extend(ch.to_lowercase());
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snake_case() {
        assert_eq!(snake("CfdiRelacionados"), "cfdi_relacionados");
        assert_eq!(snake("ACuentaTerceros"), "a_cuenta_terceros");
        assert_eq!(snake("ImpuestosDR"), "impuestos_dr");
        assert_eq!(snake("RegimenAduaneroCCP"), "regimen_aduanero_ccp");
        assert_eq!(snake("DividOUtil"), "divid_o_util");
        assert_eq!(snake("EntidadSNCF"), "entidad_sncf");
        assert_eq!(snake("instEducativas"), "inst_educativas");
        assert_eq!(snake("DatosAdquirientesCopSC"), "datos_adquirientes_cop_sc");
        assert_eq!(upper_camel("instEducativas"), "InstEducativas");
    }
}
