//! Comprobaciones de montos y totales del complemento para recepción de Pagos 2.0.

use rust_decimal::Decimal;

use super::estandar::{CONCEPTOS, importe};
use super::{Asserts, Status, ValidationContext, Validator, complements};
use crate::nodes::Node;
use crate::utils::round;

pub(super) const NAMESPACE: &str = "http://www.sat.gob.mx/Pagos20";

const TOTALS: [(&str, &str); 11] = [
    ("CRP20201", "TotalRetencionesIVA"),
    ("CRP20202", "TotalRetencionesISR"),
    ("CRP20203", "TotalRetencionesIEPS"),
    ("CRP20204", "TotalTrasladosBaseIVA16"),
    ("CRP20205", "TotalTrasladosImpuestoIVA16"),
    ("CRP20206", "TotalTrasladosBaseIVA8"),
    ("CRP20207", "TotalTrasladosImpuestoIVA8"),
    ("CRP20208", "TotalTrasladosBaseIVA0"),
    ("CRP20209", "TotalTrasladosImpuestoIVA0"),
    ("CRP20210", "TotalTrasladosBaseExento"),
    ("CRP20211", "MontoTotalPagos"),
];

/// Comprueba los importes pagados y los totales del complemento Pagos 2.0.
pub struct Pagos20;

impl Validator for Pagos20 {
    fn validate(&self, node: &Node, asserts: &mut Asserts, context: &ValidationContext<'_>) {
        let mut complements = complements(node, "Pagos", NAMESPACE);
        let Some(pagos) = complements.next() else {
            if node.attr("TipoDeComprobante") == "P" {
                record(
                    asserts,
                    "PAGOS20XML01",
                    "Un CFDI de tipo P incluye un complemento Pagos 2.0",
                    false,
                    "",
                );
            }
            return;
        };
        let name = |local| {
            pagos
                .prefix()
                .map_or_else(|| String::from(local), |prefix| format!("{prefix}:{local}"))
        };
        let payments = pagos.children_named(&name("Pago")).collect::<Vec<_>>();
        let totals = pagos.children_named(&name("Totales")).collect::<Vec<_>>();
        let structure_valid = pagos.attr("Version") == "2.0"
            && complements.next().is_none()
            && !payments.is_empty()
            && totals.len() == 1;
        record(
            asserts,
            "PAGOS20XML01",
            "Hay un complemento versión 2.0 con un nodo Totales y al menos un Pago",
            structure_valid,
            "",
        );
        if !structure_valid {
            return;
        }
        validate_comprobante(node, asserts);
        // Cada celda conserva la diferencia entre un grupo ausente y un cálculo inválido.
        let mut amounts = [Ok(None); TOTALS.len()];
        for (index, payment) in payments.into_iter().enumerate() {
            let detail = format!("Pago {}", index + 1);
            validate_payment(payment, &name, &detail, asserts, context);
            let rate =
                importe(payment.attr("TipoCambioP")).filter(|amount| *amount > Decimal::ZERO);
            accumulate(&mut amounts[10], importe(payment.attr("Monto")), rate);
            let retenciones = [name("ImpuestosP"), name("RetencionesP"), name("RetencionP")];
            for tax in payment.search_nodes(&retenciones.each_ref().map(String::as_str)) {
                let index = match tax.attr("ImpuestoP") {
                    "002" => 0,
                    "001" => 1,
                    "003" => 2,
                    _ => continue,
                };
                accumulate(&mut amounts[index], importe(tax.attr("ImporteP")), rate);
            }
            let traslados = [name("ImpuestosP"), name("TrasladosP"), name("TrasladoP")];
            for tax in payment.search_nodes(&traslados.each_ref().map(String::as_str)) {
                if tax.attr("ImpuestoP") != "002" {
                    continue;
                }
                let index = match (tax.attr("TipoFactorP"), importe(tax.attr("TasaOCuotaP"))) {
                    ("Exento", _) => 9,
                    ("Tasa", Some(rate)) if rate == Decimal::new(16, 2) => 3,
                    ("Tasa", Some(rate)) if rate == Decimal::new(8, 2) => 5,
                    ("Tasa", Some(rate)) if rate.is_zero() => 7,
                    _ => continue,
                };
                accumulate(&mut amounts[index], importe(tax.attr("BaseP")), rate);
                if index != 9 {
                    accumulate(&mut amounts[index + 1], importe(tax.attr("ImporteP")), rate);
                }
            }
        }
        for ((code, attribute), amount) in TOTALS.into_iter().zip(amounts) {
            let title = format!("{attribute} coincide con la suma de los valores en MXN");
            let declared = totals[0].get_attribute(attribute);
            match (amount, declared) {
                (Ok(None), None) => asserts.register(&[(code, &title)]),
                (Ok(Some(expected)), declared) => {
                    let expected = round(expected, 2);
                    let valid = declared.is_some_and(|text| {
                        importe(text) == Some(expected)
                            && crate::utils::decimals_count(text.trim()) <= 2
                    });
                    record(
                        asserts,
                        code,
                        &title,
                        valid,
                        &format!("Calculado: {expected}. Declarado: {declared:?}"),
                    );
                }
                (Ok(None), Some(_)) => record(
                    asserts,
                    code,
                    &title,
                    false,
                    "El total no tiene un grupo de impuestos correspondiente",
                ),
                (Err(()), _) => record(
                    asserts,
                    code,
                    &title,
                    false,
                    "Hay datos inválidos para convertir y sumar los montos en MXN",
                ),
            }
        }
    }
}

fn validate_comprobante(node: &Node, asserts: &mut Asserts) {
    let conceptos = node.search_nodes(CONCEPTOS);
    for (code, title, valid) in [
        (
            "CRP20101",
            "El comprobante con Pagos 2.0 es de tipo P",
            node.attr("TipoDeComprobante") == "P",
        ),
        (
            "CRP20102",
            "El comprobante con Pagos 2.0 tiene Exportacion 01",
            node.attr("Exportacion") == "01",
        ),
        (
            "CRP20104",
            "El comprobante con Pagos 2.0 tiene Moneda XXX",
            node.attr("Moneda") == "XXX",
        ),
        (
            "CRP20111",
            "El comprobante con Pagos 2.0 tiene un solo concepto",
            conceptos.len() == 1,
        ),
    ] {
        record(asserts, code, title, valid, "");
    }
    if let [concept] = conceptos.as_slice() {
        for (code, title, valid) in [
            (
                "CRP20112",
                "El concepto de pago no tiene nodos hijos",
                concept.children().is_empty(),
            ),
            (
                "CRP20113",
                "ClaveProdServ del concepto de pago es 84111506",
                concept.attr("ClaveProdServ") == "84111506",
            ),
            (
                "CRP20115",
                "Cantidad del concepto de pago es 1",
                importe(concept.attr("Cantidad")) == Some(Decimal::ONE),
            ),
            (
                "CRP20116",
                "ClaveUnidad del concepto de pago es ACT",
                concept.attr("ClaveUnidad") == "ACT",
            ),
            (
                "CRP20119",
                "ValorUnitario del concepto de pago es cero",
                importe(concept.attr("ValorUnitario")) == Some(Decimal::ZERO),
            ),
            (
                "CRP20120",
                "Importe del concepto de pago es cero",
                importe(concept.attr("Importe")) == Some(Decimal::ZERO),
            ),
            (
                "CRP20122",
                "ObjetoImp del concepto de pago es 01",
                concept.attr("ObjetoImp") == "01",
            ),
        ] {
            record(asserts, code, title, valid, "");
        }
    }
}

fn validate_payment(
    payment: &Node,
    name: &impl Fn(&'static str) -> String,
    detail: &str,
    asserts: &mut Asserts,
    context: &ValidationContext<'_>,
) {
    let currency = payment.attr("MonedaP");
    let currency_decimals = context.currency(currency);
    let rate = importe(payment.attr("TipoCambioP"));
    let amount = importe(payment.attr("Monto"));
    record(
        asserts,
        "CRP20212",
        "FormaDePagoP es distinta de 99",
        !matches!(payment.attr("FormaDePagoP"), "" | "99"),
        detail,
    );
    record(
        asserts,
        "CRP20213",
        "MonedaP es distinta de XXX",
        !matches!(currency, "" | "XXX"),
        detail,
    );
    if currency == "MXN" {
        record(
            asserts,
            "CRP20215",
            "TipoCambioP es uno cuando MonedaP es MXN",
            rate == Some(Decimal::ONE),
            detail,
        );
    } else {
        record(
            asserts,
            "CRP20214",
            "TipoCambioP es positivo para monedas distintas de MXN",
            rate.is_some_and(|value| value > Decimal::ZERO),
            detail,
        );
    }
    record(
        asserts,
        "CRP20218",
        "Monto es mayor que cero",
        amount.is_some_and(|value| value > Decimal::ZERO),
        detail,
    );
    if let Some(currency) = &currency_decimals {
        record(
            asserts,
            "CRP20219",
            "Monto respeta los decimales de MonedaP",
            amount.is_some() && currency.does_not_exceed_decimals(payment.attr("Monto").trim()),
            detail,
        );
    }
    let mut same_currency = Some(Decimal::ZERO);
    let mut converted = Some(Decimal::ZERO);
    let mut has_foreign_documents = false;
    let documents = name("DoctoRelacionado");
    for document in payment.children_named(&documents) {
        let local = document.attr("MonedaDR") == currency;
        let equivalence = equivalence(document.attr("EquivalenciaDR"));
        let paid = importe(document.attr("ImpPagado"));
        let previous = importe(document.attr("ImpSaldoAnt"));
        let remaining = importe(document.attr("ImpSaldoInsoluto"));
        if local {
            record(
                asserts,
                "CRP20238",
                "EquivalenciaDR es uno cuando MonedaDR y MonedaP son iguales",
                equivalence == Some(Decimal::ONE),
                detail,
            );
            same_currency = same_currency
                .zip(paid)
                .and_then(|(sum, value)| sum.checked_add(value));
        } else {
            has_foreign_documents = true;
            record(
                asserts,
                "CRP20237",
                "EquivalenciaDR es positiva cuando MonedaDR y MonedaP difieren",
                equivalence.is_some(),
                detail,
            );
        }
        converted = converted
            .zip(paid.zip(equivalence))
            .and_then(|(sum, (paid, equivalence))| sum.checked_add(paid.checked_div(equivalence)?));
        record(
            asserts,
            "CRP20239",
            "ImpSaldoAnt es mayor que cero",
            previous.is_some_and(|value| value > Decimal::ZERO),
            detail,
        );
        record(
            asserts,
            "CRP20241",
            "ImpPagado es mayor que cero",
            paid.is_some_and(|value| value > Decimal::ZERO),
            detail,
        );
        record(
            asserts,
            "CRP20244",
            "ImpSaldoInsoluto es no negativo e igual al saldo anterior menos el importe pagado",
            previous
                .zip(paid)
                .zip(remaining)
                .is_some_and(|((previous, paid), remaining)| previous - paid == remaining),
            detail,
        );
    }
    record(
        asserts,
        "CRP20217",
        "La suma de ImpPagado en la moneda del pago no excede Monto",
        amount
            .zip(same_currency)
            .is_some_and(|(amount, same_currency)| same_currency <= amount),
        detail,
    );
    if let Some((amount, (sum, currency))) = amount
        .zip(converted.zip(currency_decimals))
        .filter(|_| has_foreign_documents)
    {
        let minimum = sum.trunc_with_scale(currency.decimals());
        let status = if minimum <= amount {
            Status::Ok
        } else {
            Status::Warning
        };
        if asserts
            .get("PAGOS20MONTO01")
            .is_none_or(|item| item.status != Status::Warning)
        {
            asserts.put(
                "PAGOS20MONTO01",
                Some("Monto cubre los importes de documentos convertidos a MonedaP"),
                Some(status),
                Some(&format!(
                    "{detail}. Mínimo estimado: {minimum}. Monto: {amount}"
                )),
            );
        }
    }
}

fn equivalence(text: &str) -> Option<Decimal> {
    let text = text.trim();
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    if whole.is_empty()
        || !whole.bytes().all(|b| b.is_ascii_digit())
        || fraction.len() > 10
        || !fraction.bytes().all(|b| b.is_ascii_digit())
        || text.ends_with('.')
    {
        return None;
    }
    Decimal::from_str_exact(text)
        .ok()
        .filter(|value| *value > Decimal::ZERO)
}

fn accumulate(
    sum: &mut Result<Option<Decimal>, ()>,
    input: Option<Decimal>,
    rate: Option<Decimal>,
) {
    *sum = sum.as_ref().map_err(|_| ()).and_then(|total| {
        input
            .zip(rate)
            .and_then(|(input, rate)| {
                total
                    .unwrap_or_default()
                    .checked_add(input.checked_mul(rate)?)
            })
            .map(Some)
            .ok_or(())
    });
}

fn record(asserts: &mut Asserts, code: &str, title: &str, valid: bool, detail: &str) {
    if asserts
        .get(code)
        .is_none_or(|item| item.status != Status::Error)
    {
        asserts.put(code, Some(title), Some(Status::when(valid)), Some(detail));
    }
}
