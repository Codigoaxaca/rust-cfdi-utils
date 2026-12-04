use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt::Debug;

use rust_decimal::Decimal;

use super::estandar::{CONCEPTOS, RETENCIONES, TRASLADOS, importe};
use super::{Asserts, Status, ValidationContext, Validator};
use crate::nodes::Node;
use crate::sumas::SumasConceptos;
use crate::utils::format_decimal;

/// Concilia el subtotal, descuentos, total e impuestos globales con los conceptos.
pub struct SumasConceptosComprobanteImpuestos;

impl Validator for SumasConceptosComprobanteImpuestos {
    fn validate(&self, node: &Node, asserts: &mut Asserts, context: &ValidationContext<'_>) {
        const CHECKS: &[(&str, &str)] = &[
            (
                "SUMAS01",
                "El subtotal coincide con la suma de importes de los conceptos",
            ),
            (
                "SUMAS02",
                "El descuento global coincide con la suma de descuentos de los conceptos",
            ),
            (
                "SUMAS03",
                "El total coincide con el cálculo a partir de los conceptos",
            ),
            (
                "SUMAS04",
                "El total de impuestos trasladados coincide con los traslados agrupados",
            ),
            (
                "SUMAS05",
                "El comprobante incluye todos los grupos de traslados calculados",
            ),
            (
                "SUMAS06",
                "Las bases e importes de los traslados coinciden con los conceptos",
            ),
            (
                "SUMAS07",
                "El comprobante no tiene traslados adicionales ni duplicados",
            ),
            (
                "SUMAS08",
                "El total de impuestos retenidos coincide con las retenciones agrupadas",
            ),
            (
                "SUMAS09",
                "El comprobante incluye todos los grupos de retenciones calculados",
            ),
            (
                "SUMAS10",
                "Los importes de las retenciones coinciden con los conceptos",
            ),
            (
                "SUMAS11",
                "El comprobante no tiene retenciones adicionales ni duplicadas",
            ),
            (
                "SUMAS12",
                "El descuento calculado no excede el subtotal calculado",
            ),
        ];
        asserts.register(CHECKS);

        // En T y P el comprobante declara cero aunque los importes de concepto de T
        // puedan informar el valor de la mercancía. Se comprueban en TIPOCOMP.
        if matches!(node.attr("TipoDeComprobante"), "T" | "P") {
            return;
        }
        let Some(currency) = context.currency(node.attr("Moneda")) else {
            for &(code, _) in CHECKS {
                asserts.put_status(
                    code,
                    Status::None,
                    Some("No se conocen los decimales de la moneda"),
                );
            }
            return;
        };
        // SumasConceptos está diseñado para importes ya comprobados. La validación
        // léxica evita que se use cero como sustituto de un importe inválido o que
        // se acumulen cifras fuera del intervalo del SAT.
        if !valid_inputs(node) {
            asserts.put_status(
                "SUMAS01",
                Status::Error,
                Some("Hay importes de conceptos o impuestos que no se pueden sumar"),
            );
            return;
        }
        let normalized = normalize_rates(node);
        let sums = SumasConceptos::new(&normalized, currency.decimals());
        let taxes = node.first_child("cfdi:Impuestos");
        let totals = [
            (
                "SUMAS01",
                sums.subtotal(),
                node.get_attribute("SubTotal"),
                true,
            ),
            ("SUMAS03", sums.total(), node.get_attribute("Total"), true),
            (
                "SUMAS04",
                sums.impuestos_trasladados(),
                taxes.and_then(|t| t.get_attribute("TotalImpuestosTrasladados")),
                !sums.traslados().is_empty(),
            ),
            (
                "SUMAS08",
                sums.impuestos_retenidos(),
                taxes.and_then(|t| t.get_attribute("TotalImpuestosRetenidos")),
                !sums.retenciones().is_empty(),
            ),
        ];
        for (code, expected, value, required) in totals {
            let actual = match value {
                Some(value) => importe(value),
                None if !required => Some(Decimal::ZERO),
                None => None,
            };
            asserts.check(
                code,
                actual == Some(expected),
                &format!("Calculado: {expected}. Declarado: {value:?}"),
            );
        }
        let discount = node.get_attribute("Descuento");
        let valid_discount = if sums.found_any_concept_with_discount() {
            discount.and_then(importe) == Some(sums.descuento())
        } else {
            discount.is_none()
        };
        asserts.check(
            "SUMAS02",
            valid_discount,
            &format!("Calculado: {}. Declarado: {discount:?}", sums.descuento()),
        );
        asserts.check("SUMAS12", sums.descuento() <= sums.subtotal(), "");

        let expected = sums
            .traslados()
            .iter()
            .map(|item| {
                (
                    (
                        item.impuesto.as_str(),
                        item.tipo_factor.as_str(),
                        importe(&item.tasa_o_cuota),
                    ),
                    (Some(item.base), Some(item.importe)),
                )
            })
            .chain(sums.exentos().iter().map(|item| {
                (
                    (item.impuesto.as_str(), item.tipo_factor.as_str(), None),
                    (Some(item.base), None),
                )
            }));
        let declared = node.search_nodes(TRASLADOS).into_iter().map(|item| {
            (
                (
                    item.attr("Impuesto"),
                    item.attr("TipoFactor"),
                    importe(item.attr("TasaOCuota")),
                ),
                (importe(item.attr("Base")), importe(item.attr("Importe"))),
            )
        });
        compare_groups(
            asserts,
            ["SUMAS05", "SUMAS06", "SUMAS07"],
            expected,
            declared,
        );

        let expected = sums
            .retenciones()
            .iter()
            .map(|item| (item.impuesto.as_str(), Some(item.importe)));
        let declared = node
            .search_nodes(RETENCIONES)
            .into_iter()
            .map(|item| (item.attr("Impuesto"), importe(item.attr("Importe"))));
        compare_groups(
            asserts,
            ["SUMAS09", "SUMAS10", "SUMAS11"],
            expected,
            declared,
        );
    }
}

fn valid_inputs(node: &Node) -> bool {
    let conceptos = node.search_nodes(CONCEPTOS);
    !conceptos.is_empty()
        && conceptos.iter().all(|concept| {
            importe(concept.attr("Importe")).is_some()
                && concept
                    .get_attribute("Descuento")
                    .is_none_or(|value| importe(value).is_some())
                && concept.search_nodes(TRASLADOS).into_iter().all(|tax| {
                    importe(tax.attr("Base")).is_some()
                        && (tax.attr("TipoFactor") == "Exento"
                            || (importe(tax.attr("TasaOCuota")).is_some()
                                && importe(tax.attr("Importe")).is_some()))
                })
                && concept
                    .search_nodes(RETENCIONES)
                    .into_iter()
                    .all(|tax| importe(tax.attr("Importe")).is_some())
        })
        && ["implocal:TrasladosLocales", "implocal:RetencionesLocales"]
            .into_iter()
            .all(|tax| {
                node.search_nodes(&["cfdi:Complemento", "implocal:ImpuestosLocales", tax])
                    .into_iter()
                    .all(|item| importe(item.attr("Importe")).is_some())
            })
}

fn normalize_rates(node: &Node) -> Cow<'_, Node> {
    // SumasConceptos agrupa usando el texto de la tasa. Un mismo valor puede
    // escribirse, por ejemplo, como 0.16 o 0.160000.
    let normalized = |value: &str| importe(value).map(|value| format_decimal(value, 6));
    let needs_normalization = node
        .search_nodes(CONCEPTOS)
        .into_iter()
        .flat_map(|concept| concept.search_nodes(TRASLADOS))
        .any(|tax| {
            let rate = tax.attr("TasaOCuota");
            normalized(rate).is_some_and(|canonical| canonical != rate)
        });
    if !needs_normalization {
        return Cow::Borrowed(node);
    }
    let mut copy = node.clone();
    if let Some(conceptos) = copy.first_child_mut("cfdi:Conceptos") {
        for concept in conceptos.children_named_mut("cfdi:Concepto") {
            if let Some(traslados) = concept.search_node_mut(&TRASLADOS[..2]) {
                for tax in traslados.children_named_mut("cfdi:Traslado") {
                    if let Some(rate) = normalized(tax.attr("TasaOCuota")) {
                        tax.set_attribute("TasaOCuota", rate);
                    }
                }
            }
        }
    }
    Cow::Owned(copy)
}

fn compare_groups<K: Ord + Debug, V: PartialEq + Debug>(
    asserts: &mut Asserts,
    [presence, values, extra]: [&str; 3],
    expected: impl Iterator<Item = (K, V)>,
    declared: impl Iterator<Item = (K, V)>,
) {
    let mut declared_groups = BTreeMap::new();
    let mut duplicates = false;
    for (key, value) in declared {
        duplicates |= declared_groups.insert(key, value).is_some();
    }
    let mut all_present = true;
    let mut values_match = true;
    for (index, (key, expected)) in expected.enumerate() {
        let found = declared_groups.remove(&key);
        let matches = found.as_ref() == Some(&expected);
        all_present &= found.is_some();
        values_match &= matches;
        let code = format!("{values}:{:03}", index + 1);
        asserts.put(
            &code,
            Some("Los valores del grupo de impuestos coinciden"),
            Some(Status::when(matches)),
            Some(&format!(
                "Grupo: {key:?}. Calculado: {expected:?}. Declarado: {found:?}"
            )),
        );
    }
    asserts.check(presence, all_present, "");
    asserts.check(values, values_match, "");
    asserts.check(
        extra,
        !duplicates && declared_groups.is_empty(),
        &format!(
            "Grupos adicionales: {}. Hay duplicados: {}",
            declared_groups.len(),
            if duplicates { "sí" } else { "no" }
        ),
    );
}
