use rust_decimal::Decimal;

use super::{
    Asserts, Status, ValidationContext, Validator, complements, fecha_timestamp, parse_fecha,
};
use crate::nodes::Node;
use crate::utils::{RFC_EXTRANJERO, RFC_GENERICO, decimals_count};

pub(super) const CONCEPTOS: &[&str] = &["cfdi:Conceptos", "cfdi:Concepto"];
pub(super) const TRASLADOS: &[&str] = &["cfdi:Impuestos", "cfdi:Traslados", "cfdi:Traslado"];
pub(super) const RETENCIONES: &[&str] = &["cfdi:Impuestos", "cfdi:Retenciones", "cfdi:Retencion"];

// Mantiene la sintaxis del SAT y evita que valores no representables terminen como cero.
pub(super) fn importe(value: &str) -> Option<Decimal> {
    let (integer, fraction) = value.trim().split_once('.').unwrap_or((value.trim(), ""));
    if integer.is_empty()
        || integer.len() > 18
        || fraction.len() > 6
        || !integer.bytes().all(|byte| byte.is_ascii_digit())
        || !fraction.bytes().all(|byte| byte.is_ascii_digit())
        || value.trim().ends_with('.')
    {
        return None;
    }
    value.trim().parse().ok()
}

fn rule(asserts: &mut Asserts, code: &str, title: &str, result: Option<bool>) {
    asserts.put(code, Some(title), result.map(Status::when), None);
}

fn at_concept(asserts: &mut Asserts, code: &str, valid: bool, index: usize) {
    if asserts
        .get(code)
        .is_some_and(|item| item.status == Status::Error)
    {
        return;
    }
    let detail = if valid {
        String::new()
    } else {
        format!("Concepto {}", index + 1)
    };
    asserts.check(code, valid, &detail);
}

fn comercio_exterior(node: &Node) -> bool {
    [
        "http://www.sat.gob.mx/ComercioExterior11",
        "http://www.sat.gob.mx/ComercioExterior20",
    ]
    .into_iter()
    .any(|ns| complements(node, "ComercioExterior", ns).next().is_some())
}

/// Comprueba los decimales de los importes globales del comprobante.
pub struct ComprobanteDecimalesMoneda;

impl Validator for ComprobanteDecimalesMoneda {
    fn validate(&self, node: &Node, asserts: &mut Asserts, context: &ValidationContext<'_>) {
        let fields = [
            ("MONDEC01", "SubTotal", Some(node), true),
            ("MONDEC02", "Descuento", Some(node), false),
            ("MONDEC03", "Total", Some(node), true),
            (
                "MONDEC04",
                "TotalImpuestosTrasladados",
                node.first_child("cfdi:Impuestos"),
                false,
            ),
            (
                "MONDEC05",
                "TotalImpuestosRetenidos",
                node.first_child("cfdi:Impuestos"),
                false,
            ),
        ];
        let moneda = node.attr("Moneda");
        let currency = context.currency(moneda);
        for (code, attribute, source, required) in fields {
            asserts.register(&[(
                code,
                &format!("{attribute} respeta los decimales de la moneda"),
            )]);
            if let (Some(currency), Some(source)) = (&currency, source) {
                if let Some(value) = source.get_attribute(attribute) {
                    let amount = importe(value);
                    let zero_of_transfer_or_payment =
                        matches!(node.attr("TipoDeComprobante"), "T" | "P")
                            && matches!(attribute, "SubTotal" | "Total")
                            && amount == Some(Decimal::ZERO);
                    asserts.check(
                        code,
                        amount.is_some()
                            && (zero_of_transfer_or_payment
                                || currency.does_not_exceed_decimals(value.trim())),
                        &format!(
                            "{attribute}: {value:?}. {moneda} admite {} decimales",
                            currency.decimals()
                        ),
                    );
                } else if required {
                    asserts.check(code, false, &format!("Falta el atributo {attribute}"));
                }
            } else if currency.is_none() {
                asserts.put_status(
                    code,
                    Status::None,
                    Some(&format!(
                        "Decimales no configurados para la moneda {moneda:?}"
                    )),
                );
            }
        }
    }
}

/// Comprueba la presencia y la clave de FormaPago según el tipo y método de pago.
pub struct ComprobanteFormaPago;

impl Validator for ComprobanteFormaPago {
    fn validate(&self, node: &Node, asserts: &mut Asserts, _: &ValidationContext<'_>) {
        let form = node.get_attribute("FormaPago");
        let payments = complements(node, "Pagos", super::pagos20::NAMESPACE)
            .next()
            .is_some();
        rule(
            asserts,
            "FORMAPAGO01",
            "Se omite FormaPago si existe el complemento Pagos 2.0",
            payments.then_some(form.is_none()),
        );
        rule(
            asserts,
            "CFDI40104",
            "FormaPago pertenece al catálogo c_FormaPago",
            form.map(|value| {
                matches!(
                    value,
                    "01" | "02"
                        | "03"
                        | "04"
                        | "05"
                        | "06"
                        | "08"
                        | "12"
                        | "13"
                        | "14"
                        | "15"
                        | "17"
                        | "23"
                        | "24"
                        | "25"
                        | "26"
                        | "27"
                        | "28"
                        | "29"
                        | "30"
                        | "31"
                        | "99"
                )
            }),
        );
        rule(
            asserts,
            "CFDI40105",
            "Si MetodoPago es PPD, FormaPago es 99",
            (node.attr("MetodoPago") == "PPD").then_some(form == Some("99")),
        );
    }
}

/// Comprueba el tipo de cambio según la moneda.
pub struct ComprobanteTipoCambio;

impl Validator for ComprobanteTipoCambio {
    fn validate(&self, node: &Node, asserts: &mut Asserts, _: &ValidationContext<'_>) {
        let currency = node.attr("Moneda");
        let rate = node.get_attribute("TipoCambio");
        rule(
            asserts,
            "TIPOCAMBIO01",
            "El comprobante tiene una moneda",
            Some(!currency.is_empty()),
        );
        rule(
            asserts,
            "TIPOCAMBIO02",
            "En MXN, TipoCambio se omite o equivale a uno",
            (currency == "MXN")
                .then_some(rate.is_none_or(|value| importe(value) == Some(Decimal::ONE))),
        );
        rule(
            asserts,
            "TIPOCAMBIO03",
            "En XXX se omite TipoCambio",
            (currency == "XXX").then_some(rate.is_none()),
        );
        rule(
            asserts,
            "TIPOCAMBIO04",
            "En moneda distinta de MXN y XXX, TipoCambio es un decimal positivo de hasta seis decimales",
            (!matches!(currency, "" | "MXN" | "XXX"))
                .then_some(rate.and_then(importe).is_some_and(|v| v > Decimal::ZERO)),
        );
    }
}

/// Comprueba los atributos y nodos condicionados por el tipo de comprobante.
pub struct ComprobanteTipoDeComprobante;

impl Validator for ComprobanteTipoDeComprobante {
    fn validate(&self, node: &Node, asserts: &mut Asserts, _: &ValidationContext<'_>) {
        let kind = node.attr("TipoDeComprobante");
        let traslado_o_pago = matches!(kind, "T" | "P");
        let nominal = kind == "N";
        let conceptos = node.search_nodes(CONCEPTOS);
        let restricted = traslado_o_pago || nominal;
        let checks = [
            (
                "CFDI40121",
                "El tipo de comprobante pertenece al catálogo",
                Some(matches!(kind, "I" | "E" | "T" | "N" | "P")),
            ),
            (
                "TIPOCOMP01",
                "En T, P y N se omite CondicionesDePago",
                restricted.then_some(!node.has_attribute("CondicionesDePago")),
            ),
            (
                "TIPOCOMP02",
                "En T, P y N se omite el nodo global Impuestos",
                restricted.then_some(node.first_child("cfdi:Impuestos").is_none()),
            ),
            (
                "TIPOCOMP03",
                "En T, P y N se omite FormaPago",
                restricted.then_some(!node.has_attribute("FormaPago")),
            ),
            (
                "TIPOCOMP04",
                "En T y P se omite MetodoPago",
                traslado_o_pago.then_some(!node.has_attribute("MetodoPago")),
            ),
            (
                "TIPOCOMP05",
                "En T y P se omite Descuento",
                traslado_o_pago.then_some(!node.has_attribute("Descuento")),
            ),
            (
                "TIPOCOMP06",
                "En T y P los conceptos omiten Descuento",
                traslado_o_pago.then(|| conceptos.iter().all(|c| !c.has_attribute("Descuento"))),
            ),
            (
                "TIPOCOMP07",
                "En T y P el subtotal es cero",
                traslado_o_pago.then_some(importe(node.attr("SubTotal")) == Some(Decimal::ZERO)),
            ),
            (
                "TIPOCOMP08",
                "En T y P el total es cero",
                traslado_o_pago.then_some(importe(node.attr("Total")) == Some(Decimal::ZERO)),
            ),
            (
                "TIPOCOMP09",
                "En I, E y N el valor unitario de los conceptos es positivo",
                matches!(kind, "I" | "E" | "N").then(|| {
                    conceptos.iter().all(|c| {
                        importe(c.attr("ValorUnitario")).is_some_and(|value| value > Decimal::ZERO)
                    })
                }),
            ),
            (
                "TIPOCOMP10",
                "En N la moneda es MXN",
                nominal.then_some(node.attr("Moneda") == "MXN"),
            ),
        ];
        for (code, title, result) in checks {
            rule(asserts, code, title, result);
        }
    }
}

/// Comprueba el catálogo Exportacion y su relación con el complemento Comercio Exterior.
pub struct ComprobanteExportacion;

impl Validator for ComprobanteExportacion {
    fn validate(&self, node: &Node, asserts: &mut Asserts, _: &ValidationContext<'_>) {
        let export = node.attr("Exportacion");
        let has_cce = comercio_exterior(node);
        rule(
            asserts,
            "CFDI40122",
            "Exportacion 02 requiere el complemento Comercio Exterior",
            (export == "02").then_some(has_cce),
        );
        rule(
            asserts,
            "CFDI40123",
            "Exportacion pertenece al catálogo c_Exportacion",
            Some(matches!(export, "01" | "02" | "03" | "04")),
        );
        rule(
            asserts,
            "CFDI40222",
            "Exportacion 01 o 03 excluye el complemento Comercio Exterior",
            matches!(export, "01" | "03").then_some(!has_cce),
        );
    }
}

/// Comprueba que el descuento global sea un importe válido y no exceda el subtotal.
pub struct ComprobanteDescuento;

impl Validator for ComprobanteDescuento {
    fn validate(&self, node: &Node, asserts: &mut Asserts, _: &ValidationContext<'_>) {
        rule(
            asserts,
            "DESCUENTO01",
            "El descuento global está entre cero y el subtotal",
            node.get_attribute("Descuento").map(|value| {
                importe(value)
                    .zip(importe(node.attr("SubTotal")))
                    .is_some_and(|(discount, subtotal)| discount <= subtotal)
            }),
        );
    }
}

/// Comprueba la presencia y el formato del importe Total.
pub struct ComprobanteTotal;

impl Validator for ComprobanteTotal {
    fn validate(&self, node: &Node, asserts: &mut Asserts, _: &ValidationContext<'_>) {
        rule(
            asserts,
            "TOTAL01",
            "Total es un importe decimal no negativo",
            Some(importe(node.attr("Total")).is_some()),
        );
    }
}

/// Comprueba la presencia de grupos, totales y atributos de impuestos globales.
pub struct ComprobanteImpuestos;

impl Validator for ComprobanteImpuestos {
    fn validate(&self, node: &Node, asserts: &mut Asserts, context: &ValidationContext<'_>) {
        let taxes = node.first_child("cfdi:Impuestos");
        let traslados = node.search_nodes(TRASLADOS);
        let retenciones = node.search_nodes(RETENCIONES);
        let gravados = traslados
            .iter()
            .any(|item| item.attr("TipoFactor") != "Exento");
        rule(
            asserts,
            "COMPIMPUESTOSC01",
            "El nodo global Impuestos contiene al menos un traslado o una retención",
            taxes.map(|_| !traslados.is_empty() || !retenciones.is_empty()),
        );
        rule(
            asserts,
            "COMPIMPUESTOSC02",
            "Los traslados gravados requieren TotalImpuestosTrasladados",
            taxes.map(|taxes| !gravados || taxes.has_attribute("TotalImpuestosTrasladados")),
        );
        rule(
            asserts,
            "COMPIMPUESTOSC03",
            "Las retenciones requieren TotalImpuestosRetenidos",
            taxes.map(|taxes| {
                retenciones.is_empty() || taxes.has_attribute("TotalImpuestosRetenidos")
            }),
        );
        rule(
            asserts,
            "CFDI40213",
            "Cada traslado global tiene Base, Impuesto y TipoFactor. Si es exento, omite TasaOCuota e Importe",
            (!traslados.is_empty()).then(|| {
                traslados.iter().all(|item| {
                    importe(item.attr("Base")).is_some()
                        && !item.attr("Impuesto").is_empty()
                        && match item.attr("TipoFactor") {
                            "Exento" => {
                                !item.has_attribute("TasaOCuota") && !item.has_attribute("Importe")
                            }
                            "Tasa" | "Cuota" => {
                                importe(item.attr("TasaOCuota")).is_some()
                                    && importe(item.attr("Importe")).is_some()
                            }
                            _ => false,
                        }
                })
            }),
        );
        let currency = context.currency(node.attr("Moneda"));
        for (code, title, items, attr) in [
            (
                "CFDI40210",
                "Importe de retenciones globales respeta los decimales de la moneda",
                retenciones.as_slice(),
                "Importe",
            ),
            (
                "CFDI40214",
                "Base de traslados globales respeta los decimales de la moneda",
                traslados.as_slice(),
                "Base",
            ),
            (
                "CFDI40220",
                "Importe de traslados globales respeta los decimales de la moneda",
                traslados.as_slice(),
                "Importe",
            ),
        ] {
            rule(
                asserts,
                code,
                title,
                currency
                    .as_ref()
                    .filter(|_| !items.is_empty())
                    .map(|currency| {
                        items.iter().all(|item| {
                            (item.attr("TipoFactor") == "Exento" && attr == "Importe")
                                || (importe(item.attr(attr)).is_some()
                                    && currency.does_not_exceed_decimals(item.attr(attr).trim()))
                        })
                    }),
            );
        }
    }
}

/// Comprueba el descuento de cada concepto frente a su importe y sus decimales.
pub struct ConceptoDescuento;

impl Validator for ConceptoDescuento {
    fn validate(&self, node: &Node, asserts: &mut Asserts, _: &ValidationContext<'_>) {
        asserts.register(&[
            (
                "CONCEPDESC01",
                "El descuento de cada concepto está entre cero y su importe",
            ),
            (
                "CFDI40168",
                "El descuento del concepto usa como máximo los decimales de su importe",
            ),
        ]);
        for (index, concept) in node.search_nodes(CONCEPTOS).into_iter().enumerate() {
            if let Some(discount) = concept.get_attribute("Descuento") {
                let value = concept.attr("Importe");
                at_concept(
                    asserts,
                    "CONCEPDESC01",
                    importe(discount)
                        .zip(importe(value))
                        .is_some_and(|(discount, amount)| discount <= amount),
                    index,
                );
                at_concept(
                    asserts,
                    "CFDI40168",
                    decimals_count(discount.trim()) <= decimals_count(value.trim()),
                    index,
                );
            }
        }
    }
}

/// Comprueba ObjetoImp y la estructura de traslados y retenciones de los conceptos.
pub struct ConceptoImpuestos;

impl Validator for ConceptoImpuestos {
    fn validate(&self, node: &Node, asserts: &mut Asserts, _: &ValidationContext<'_>) {
        asserts.register(&[
            ("CFDI40170", "ObjetoImp pertenece al catálogo c_ObjetoImp"),
            ("CFDI40171", "ObjetoImp 02 requiere el nodo Impuestos"),
            (
                "CFDI40172",
                "ObjetoImp 01, 03, 04 o 05 excluye el nodo Impuestos",
            ),
            (
                "CFDI140226",
                "ObjetoImp 06 u 08 excluye IVA e IEPS en los impuestos del concepto",
            ),
            (
                "CFDI140227",
                "ObjetoImp 07 excluye IVA y requiere un traslado de IEPS",
            ),
            (
                "CONCEPIMPC01",
                "Impuestos del concepto contiene al menos un traslado o una retención",
            ),
            (
                "CONCEPIMPC02",
                "La base de un traslado de concepto es mayor que cero",
            ),
            (
                "CONCEPIMPC03",
                "Los traslados exentos omiten TasaOCuota e Importe",
            ),
            (
                "CONCEPIMPC04",
                "Los traslados con tasa o cuota incluyen TasaOCuota e Importe",
            ),
            (
                "CONCEPIMPC05",
                "La base de una retención de concepto es mayor que cero",
            ),
            (
                "CONCEPIMPC06",
                "Una retención de concepto usa el factor Tasa o Cuota",
            ),
        ]);
        for (index, concept) in node.search_nodes(CONCEPTOS).into_iter().enumerate() {
            let taxes = concept.first_child("cfdi:Impuestos").is_some();
            let object = concept.attr("ObjetoImp");
            at_concept(
                asserts,
                "CFDI40170",
                matches!(
                    object,
                    "01" | "02" | "03" | "04" | "05" | "06" | "07" | "08"
                ),
                index,
            );
            match object {
                "02" => at_concept(asserts, "CFDI40171", taxes, index),
                "01" | "03" | "04" | "05" => at_concept(asserts, "CFDI40172", !taxes, index),
                _ => {}
            }
            let traslados = concept.search_nodes(TRASLADOS);
            let retenciones = concept.search_nodes(RETENCIONES);
            let tax_codes = || {
                traslados
                    .iter()
                    .chain(&retenciones)
                    .map(|tax| tax.attr("Impuesto"))
            };
            if matches!(object, "06" | "08") {
                at_concept(
                    asserts,
                    "CFDI140226",
                    tax_codes().all(|code| !matches!(code, "002" | "003")),
                    index,
                );
            }
            if object == "07" {
                at_concept(
                    asserts,
                    "CFDI140227",
                    tax_codes().all(|code| code != "002")
                        && traslados.iter().any(|tax| tax.attr("Impuesto") == "003"),
                    index,
                );
            }
            if !taxes {
                continue;
            }
            at_concept(
                asserts,
                "CONCEPIMPC01",
                !traslados.is_empty() || !retenciones.is_empty(),
                index,
            );
            for item in traslados {
                at_concept(
                    asserts,
                    "CONCEPIMPC02",
                    importe(item.attr("Base")).is_some_and(|v| v > Decimal::ZERO),
                    index,
                );
                if item.attr("TipoFactor") == "Exento" {
                    at_concept(
                        asserts,
                        "CONCEPIMPC03",
                        !item.has_attribute("TasaOCuota") && !item.has_attribute("Importe"),
                        index,
                    );
                } else {
                    at_concept(
                        asserts,
                        "CONCEPIMPC04",
                        matches!(item.attr("TipoFactor"), "Tasa" | "Cuota")
                            && importe(item.attr("TasaOCuota")).is_some()
                            && importe(item.attr("Importe")).is_some(),
                        index,
                    );
                }
            }
            for item in retenciones {
                at_concept(
                    asserts,
                    "CONCEPIMPC05",
                    importe(item.attr("Base")).is_some_and(|v| v > Decimal::ZERO),
                    index,
                );
                at_concept(
                    asserts,
                    "CONCEPIMPC06",
                    matches!(item.attr("TipoFactor"), "Tasa" | "Cuota"),
                    index,
                );
            }
        }
    }
}

/// Comprueba que el régimen fiscal corresponda al tipo de persona del emisor.
pub struct EmisorRegimenFiscal;

impl Validator for EmisorRegimenFiscal {
    fn validate(&self, node: &Node, asserts: &mut Asserts, _: &ValidationContext<'_>) {
        let rfc = node.search_attribute(&["cfdi:Emisor"], "Rfc");
        let regime = node.search_attribute(&["cfdi:Emisor"], "RegimenFiscal");
        let valid = match rfc.chars().count() {
            12 => matches!(
                regime,
                "601" | "603" | "609" | "610" | "620" | "622" | "623" | "624" | "626" | "628"
            ),
            13 => matches!(
                regime,
                "605"
                    | "606"
                    | "607"
                    | "608"
                    | "610"
                    | "611"
                    | "612"
                    | "614"
                    | "615"
                    | "616"
                    | "621"
                    | "625"
                    | "626"
                    | "629"
                    | "630"
            ),
            _ => false,
        };
        asserts.put(
            "REGFIS01",
            Some("El régimen fiscal del emisor corresponde a su tipo de persona"),
            Some(Status::when(valid)),
            Some(&format!("RFC: {rfc:?}. Régimen fiscal: {regime:?}")),
        );
    }
}

/// Comprueba el formato, la fecha mínima de CFDI 4.0 y la tolerancia de fechas futuras.
pub struct FechaComprobante;

impl Validator for FechaComprobante {
    fn validate(&self, node: &Node, asserts: &mut Asserts, context: &ValidationContext<'_>) {
        let value = node.attr("Fecha");
        let fecha = parse_fecha(value);
        asserts.put(
            "FECHA01",
            Some("Fecha tiene el formato AAAA-MM-DDThh:mm:ss y es una fecha válida"),
            Some(Status::when(fecha.is_some())),
            Some(&format!("Fecha: {value:?}")),
        );
        let result = fecha.and_then(|date| {
            let instant = fecha_timestamp(date, context)?;
            let reference = context
                .options
                .reference_time
                .unwrap_or_else(jiff::Timestamp::now);
            Some(
                date.year() >= 2022
                    && instant.duration_since(reference)
                        <= context
                            .options
                            .date_tolerance
                            .max(jiff::SignedDuration::ZERO),
            )
        });
        rule(
            asserts,
            "FECHA02",
            "Fecha es de 2022 o posterior y no excede la tolerancia respecto a la fecha de referencia",
            result,
        );
    }
}

/// Comprueba el nodo de información global y sus datos de periodicidad.
pub struct InformacionGlobal;

impl Validator for InformacionGlobal {
    fn validate(&self, node: &Node, asserts: &mut Asserts, _: &ValidationContext<'_>) {
        let global = node.first_child("cfdi:InformacionGlobal");
        let rfc = node.search_attribute(&["cfdi:Receptor"], "Rfc");
        let publico = node.search_attribute(&["cfdi:Receptor"], "Nombre") == "PUBLICO EN GENERAL";
        rule(
            asserts,
            "CFDI40130",
            "InformacionGlobal corresponde al receptor XAXX010101000 con nombre PUBLICO EN GENERAL",
            (global.is_some() || (rfc == RFC_GENERICO && publico))
                .then_some(global.is_some() && rfc == RFC_GENERICO && publico),
        );
        rule(
            asserts,
            "CFDI40146",
            "PUBLICO EN GENERAL requiere el RFC genérico nacional",
            publico.then_some(rfc == RFC_GENERICO),
        );
        let Some(global) = global else { return };
        let period = global.attr("Periodicidad");
        let month = global.attr("Meses");
        let month_number = (month.len() == 2 && month.bytes().all(|b| b.is_ascii_digit()))
            .then(|| month.parse::<u8>().ok())
            .flatten();
        rule(
            asserts,
            "CFDI40131",
            "Periodicidad pertenece al catálogo c_Periodicidad",
            Some(matches!(period, "01" | "02" | "03" | "04" | "05")),
        );
        rule(
            asserts,
            "CFDI40132",
            "La periodicidad bimestral requiere el régimen 621 en el emisor",
            (period == "05")
                .then_some(node.search_attribute(&["cfdi:Emisor"], "RegimenFiscal") == "621"),
        );
        rule(
            asserts,
            "CFDI40134",
            "El mes está entre 01 y 12 para periodicidades distintas a la bimestral",
            matches!(period, "01" | "02" | "03" | "04")
                .then_some(month_number.is_some_and(|v| (1..=12).contains(&v))),
        );
        rule(
            asserts,
            "CFDI40135",
            "El bimestre usa una clave de 13 a 18",
            (period == "05").then_some(month_number.is_some_and(|v| (13..=18).contains(&v))),
        );
        rule(
            asserts,
            "CFDI40136",
            "El año de la información global es el de emisión o el anterior",
            parse_fecha(node.attr("Fecha")).map(|date| {
                let year = global.attr("Año");
                year.len() == 4
                    && year.parse::<i32>().is_ok_and(|v| {
                        v == i32::from(date.year()) || v == i32::from(date.year()) - 1
                    })
            }),
        );
    }
}

/// Comprueba el código postal y el régimen fiscal cuando se usa un RFC genérico.
pub struct ReceptorGenerico;

impl Validator for ReceptorGenerico {
    fn validate(&self, node: &Node, asserts: &mut Asserts, _: &ValidationContext<'_>) {
        let receptor = node.first_child("cfdi:Receptor");
        let generic = receptor.filter(|r| matches!(r.attr("Rfc"), RFC_GENERICO | RFC_EXTRANJERO));
        let place = node.attr("LugarExpedicion");
        rule(
            asserts,
            "CFDI40149",
            "Con RFC genérico, DomicilioFiscalReceptor coincide con LugarExpedicion",
            generic.map(|r| !place.is_empty() && r.attr("DomicilioFiscalReceptor") == place),
        );
        rule(
            asserts,
            "CFDI40159",
            "Con RFC genérico, RegimenFiscalReceptor es 616",
            generic.map(|r| r.attr("RegimenFiscalReceptor") == "616"),
        );
    }
}

/// Comprueba la residencia y el identificador fiscal del receptor según su RFC.
pub struct ReceptorResidenciaFiscal;

impl Validator for ReceptorResidenciaFiscal {
    fn validate(&self, node: &Node, asserts: &mut Asserts, _: &ValidationContext<'_>) {
        let receptor = node.first_child("cfdi:Receptor");
        let local = receptor.filter(|r| !matches!(r.attr("Rfc"), "" | RFC_EXTRANJERO));
        let foreign = receptor.filter(|r| r.attr("Rfc") == RFC_EXTRANJERO);
        let commerce = comercio_exterior(node);
        let valid = |r: &Node| !matches!(r.attr("ResidenciaFiscal"), "" | "MEX");
        rule(
            asserts,
            "RESFISC01",
            "Se omite ResidenciaFiscal con RFC nacional",
            local.map(|r| !r.has_attribute("ResidenciaFiscal")),
        );
        rule(
            asserts,
            "RESFISC02",
            "Comercio Exterior con RFC genérico extranjero requiere una residencia distinta de MEX",
            foreign.filter(|_| commerce).map(valid),
        );
        rule(
            asserts,
            "RESFISC03",
            "NumRegIdTrib con RFC genérico extranjero requiere una residencia distinta de MEX",
            foreign
                .filter(|r| r.has_attribute("NumRegIdTrib"))
                .map(valid),
        );
        rule(
            asserts,
            "CFDI40152",
            "ResidenciaFiscal no puede ser MEX",
            foreign
                .and_then(|r| r.get_attribute("ResidenciaFiscal"))
                .map(|country| country != "MEX"),
        );
        rule(
            asserts,
            "CFDI40154",
            "Se omite NumRegIdTrib con RFC nacional",
            local.map(|r| !r.has_attribute("NumRegIdTrib")),
        );
        rule(
            asserts,
            "CFDI40155",
            "Comercio Exterior con RFC genérico extranjero requiere NumRegIdTrib",
            foreign
                .filter(|_| commerce)
                .map(|r| !r.attr("NumRegIdTrib").is_empty()),
        );
    }
}
