//! Sumas de los conceptos de un comprobante (subtotal, descuento, impuestos y total).

use rust_decimal::Decimal;

use crate::nodes::Node;
use crate::utils::{format_decimal, parse_decimal, round};

/// Impuesto trasladado agrupado por impuesto, tipo de factor y tasa o cuota.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Traslado {
    /// Clave del impuesto (`002` IVA, `003` IEPS).
    pub impuesto: String,
    /// Tipo de factor (`Tasa` o `Cuota`).
    pub tipo_factor: String,
    /// Tasa o cuota tal como aparece en los conceptos.
    pub tasa_o_cuota: String,
    /// Suma de las bases.
    pub base: Decimal,
    /// Suma de los importes.
    pub importe: Decimal,
}

/// Impuesto trasladado exento agrupado por impuesto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exento {
    /// Clave del impuesto.
    pub impuesto: String,
    /// Tipo de factor (`Exento`).
    pub tipo_factor: String,
    /// Suma de las bases.
    pub base: Decimal,
}

/// Impuesto retenido agrupado por impuesto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Retencion {
    /// Clave del impuesto (`001` ISR, `002` IVA, `003` IEPS).
    pub impuesto: String,
    /// Suma de los importes.
    pub importe: Decimal,
}

/// Impuesto local (complemento `implocal:ImpuestosLocales`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImpuestoLocal {
    /// Nombre del impuesto local.
    pub impuesto: String,
    /// Tasa.
    pub tasa: Decimal,
    /// Importe.
    pub importe: Decimal,
}

/// Sumas calculadas a partir de los conceptos de un comprobante (CFDI 3.3 o 4.0).
///
/// Agrupa los traslados por impuesto + tipo de factor + tasa o cuota, los exentos por
/// impuesto y las retenciones por impuesto; considera también el complemento de
/// impuestos locales. Usa aritmética decimal exacta y redondea a `precision` decimales.
///
/// ```
/// use cfdiutils::nodes::Node;
/// use cfdiutils::sumas::SumasConceptos;
/// use rust_decimal::Decimal;
///
/// let comprobante = Node::from_xml(r#"<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4" Version="4.0">
///   <cfdi:Conceptos>
///     <cfdi:Concepto Importe="100.00" Descuento="10.00">
///       <cfdi:Impuestos><cfdi:Traslados>
///         <cfdi:Traslado Base="90.00" Impuesto="002" TipoFactor="Tasa" TasaOCuota="0.160000" Importe="14.40"/>
///       </cfdi:Traslados></cfdi:Impuestos>
///     </cfdi:Concepto>
///   </cfdi:Conceptos>
/// </cfdi:Comprobante>"#).unwrap();
///
/// let sumas = SumasConceptos::new(&comprobante, 2);
/// assert_eq!(sumas.subtotal(), Decimal::new(10000, 2));
/// assert_eq!(sumas.descuento(), Decimal::new(1000, 2));
/// assert_eq!(sumas.impuestos_trasladados(), Decimal::new(1440, 2));
/// assert_eq!(sumas.total(), Decimal::new(10440, 2));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SumasConceptos {
    precision: u32,
    subtotal: Decimal,
    descuento: Decimal,
    total: Decimal,
    impuestos_trasladados: Decimal,
    impuestos_retenidos: Decimal,
    traslados: Vec<Traslado>,
    exentos: Vec<Exento>,
    retenciones: Vec<Retencion>,
    locales_traslados: Vec<ImpuestoLocal>,
    locales_retenciones: Vec<ImpuestoLocal>,
    locales_impuestos_trasladados: Decimal,
    locales_impuestos_retenidos: Decimal,
    found_any_concept_with_discount: bool,
}

impl SumasConceptos {
    /// Calcula las sumas del nodo `cfdi:Comprobante` con `precision` decimales.
    pub fn new(comprobante: &Node, precision: u32) -> Self {
        let mut sumas = Self {
            precision,
            subtotal: Decimal::ZERO,
            descuento: Decimal::ZERO,
            total: Decimal::ZERO,
            impuestos_trasladados: Decimal::ZERO,
            impuestos_retenidos: Decimal::ZERO,
            traslados: Vec::new(),
            exentos: Vec::new(),
            retenciones: Vec::new(),
            locales_traslados: Vec::new(),
            locales_retenciones: Vec::new(),
            locales_impuestos_trasladados: Decimal::ZERO,
            locales_impuestos_retenidos: Decimal::ZERO,
            found_any_concept_with_discount: false,
        };
        for concepto in comprobante.search_nodes(&["cfdi:Conceptos", "cfdi:Concepto"]) {
            sumas.add_concepto(concepto);
        }

        sumas.locales_traslados = impuestos_locales(comprobante, "TrasladosLocales", "Traslado");
        sumas.locales_retenciones =
            impuestos_locales(comprobante, "RetencionesLocales", "Retenido");
        sumas.locales_impuestos_trasladados =
            sumas.locales_traslados.iter().map(|i| i.importe).sum();
        sumas.locales_impuestos_retenidos =
            sumas.locales_retenciones.iter().map(|i| i.importe).sum();

        for traslado in &mut sumas.traslados {
            traslado.importe = round(traslado.importe, precision);
            traslado.base = round(traslado.base, precision);
        }
        for exento in &mut sumas.exentos {
            exento.base = round(exento.base, precision);
        }
        for retencion in &mut sumas.retenciones {
            retencion.importe = round(retencion.importe, precision);
        }
        sumas.impuestos_trasladados =
            round(sumas.traslados.iter().map(|t| t.importe).sum(), precision);
        sumas.impuestos_retenidos =
            round(sumas.retenciones.iter().map(|r| r.importe).sum(), precision);
        sumas.subtotal = round(sumas.subtotal, precision);
        sumas.descuento = round(sumas.descuento, precision);
        sumas.total = round(
            sumas.subtotal - sumas.descuento + sumas.impuestos_trasladados
                - sumas.impuestos_retenidos
                + sumas.locales_impuestos_trasladados
                - sumas.locales_impuestos_retenidos,
            precision,
        );
        sumas
    }

    fn add_concepto(&mut self, concepto: &Node) {
        self.subtotal += parse_decimal(concepto.attr("Importe"));
        if concepto.has_attribute("Descuento") {
            self.found_any_concept_with_discount = true;
        }
        self.descuento += parse_decimal(concepto.attr("Descuento"));

        for traslado in
            concepto.search_nodes(&["cfdi:Impuestos", "cfdi:Traslados", "cfdi:Traslado"])
        {
            if traslado.attr("TipoFactor") == "Exento" {
                self.add_exento(traslado);
            } else {
                self.add_traslado(traslado);
            }
        }
        for retencion in
            concepto.search_nodes(&["cfdi:Impuestos", "cfdi:Retenciones", "cfdi:Retencion"])
        {
            self.add_retencion(retencion);
        }
    }

    fn add_traslado(&mut self, node: &Node) {
        let (impuesto, tipo_factor, tasa) = (
            node.attr("Impuesto"),
            node.attr("TipoFactor"),
            node.attr("TasaOCuota"),
        );
        let index = match self.traslados.iter().position(|t| {
            t.impuesto == impuesto && t.tipo_factor == tipo_factor && t.tasa_o_cuota == tasa
        }) {
            Some(index) => index,
            None => {
                self.traslados.push(Traslado {
                    impuesto: impuesto.to_owned(),
                    tipo_factor: tipo_factor.to_owned(),
                    tasa_o_cuota: tasa.to_owned(),
                    base: Decimal::ZERO,
                    importe: Decimal::ZERO,
                });
                self.traslados.len() - 1
            }
        };
        self.traslados[index].importe += parse_decimal(node.attr("Importe"));
        self.traslados[index].base += parse_decimal(node.attr("Base"));
    }

    fn add_exento(&mut self, node: &Node) {
        let impuesto = node.attr("Impuesto");
        let index = match self.exentos.iter().position(|e| e.impuesto == impuesto) {
            Some(index) => index,
            None => {
                self.exentos.push(Exento {
                    impuesto: impuesto.to_owned(),
                    tipo_factor: node.attr("TipoFactor").to_owned(),
                    base: Decimal::ZERO,
                });
                self.exentos.len() - 1
            }
        };
        self.exentos[index].base += parse_decimal(node.attr("Base"));
    }

    fn add_retencion(&mut self, node: &Node) {
        let impuesto = node.attr("Impuesto");
        let index = match self.retenciones.iter().position(|r| r.impuesto == impuesto) {
            Some(index) => index,
            None => {
                self.retenciones.push(Retencion {
                    impuesto: impuesto.to_owned(),
                    importe: Decimal::ZERO,
                });
                self.retenciones.len() - 1
            }
        };
        self.retenciones[index].importe += parse_decimal(node.attr("Importe"));
    }

    /// Decimales usados para redondear.
    pub fn precision(&self) -> u32 {
        self.precision
    }

    /// Suma de los importes de los conceptos (atributo `SubTotal`).
    pub fn subtotal(&self) -> Decimal {
        self.subtotal
    }

    /// Suma de los descuentos de los conceptos (atributo `Descuento`).
    pub fn descuento(&self) -> Decimal {
        self.descuento
    }

    /// Total calculado (atributo `Total`).
    pub fn total(&self) -> Decimal {
        self.total
    }

    /// Total de impuestos trasladados (sin exentos).
    pub fn impuestos_trasladados(&self) -> Decimal {
        self.impuestos_trasladados
    }

    /// Total de impuestos retenidos.
    pub fn impuestos_retenidos(&self) -> Decimal {
        self.impuestos_retenidos
    }

    /// Traslados agrupados.
    pub fn traslados(&self) -> &[Traslado] {
        &self.traslados
    }

    /// Traslados exentos agrupados.
    pub fn exentos(&self) -> &[Exento] {
        &self.exentos
    }

    /// Retenciones agrupadas.
    pub fn retenciones(&self) -> &[Retencion] {
        &self.retenciones
    }

    /// Traslados del complemento de impuestos locales.
    pub fn locales_traslados(&self) -> &[ImpuestoLocal] {
        &self.locales_traslados
    }

    /// Retenciones del complemento de impuestos locales.
    pub fn locales_retenciones(&self) -> &[ImpuestoLocal] {
        &self.locales_retenciones
    }

    /// Total de traslados locales.
    pub fn locales_impuestos_trasladados(&self) -> Decimal {
        self.locales_impuestos_trasladados
    }

    /// Total de retenciones locales.
    pub fn locales_impuestos_retenidos(&self) -> Decimal {
        self.locales_impuestos_retenidos
    }

    /// Indica si algún concepto tiene el atributo `Descuento`.
    pub fn found_any_concept_with_discount(&self) -> bool {
        self.found_any_concept_with_discount
    }

    /// Escribe las sumas en el nodo `cfdi:Comprobante`: `SubTotal`, `Descuento`, `Total`,
    /// el nodo `cfdi:Impuestos` y los totales del complemento de impuestos locales.
    ///
    /// En CFDI 4.0 los traslados incluyen `Base` y se escriben los exentos; en CFDI 3.3 no.
    pub fn write_to(&self, comprobante: &mut Node) {
        let is_40 = comprobante.attr("Version") == "4.0";
        self.write_comprobante_sumas(comprobante);
        self.write_impuestos(comprobante, is_40);
        self.write_impuestos_locales(comprobante);
    }

    fn format(&self, value: Decimal) -> String {
        format_decimal(value, self.precision)
    }

    fn write_comprobante_sumas(&self, comprobante: &mut Node) {
        comprobante.set_attribute("SubTotal", self.format(self.subtotal));
        comprobante.set_attribute("Descuento", self.format(self.descuento));
        comprobante.set_attribute("Total", self.format(self.total));
        if !self.found_any_concept_with_discount
            && round(self.descuento, self.precision) <= Decimal::ZERO
        {
            comprobante.remove_attribute("Descuento");
        }
    }

    fn write_impuestos(&self, comprobante: &mut Node, is_40: bool) {
        let write_exentos = is_40 && !self.exentos.is_empty();
        if self.traslados.is_empty() && self.retenciones.is_empty() && !write_exentos {
            comprobante.remove_children_named("cfdi:Impuestos");
            return;
        }
        let impuestos = comprobante.get_or_add_child("cfdi:Impuestos");
        impuestos.attributes_mut().clear();
        impuestos.clear_children();
        impuestos.set_children_order(&["cfdi:Retenciones", "cfdi:Traslados"]);

        if !self.retenciones.is_empty() {
            impuestos.set_attribute(
                "TotalImpuestosRetenidos",
                self.format(self.impuestos_retenidos),
            );
        }
        if !self.traslados.is_empty() {
            impuestos.set_attribute(
                "TotalImpuestosTrasladados",
                self.format(self.impuestos_trasladados),
            );
        }
        if !self.retenciones.is_empty() {
            let retenciones = impuestos.add_child(Node::new("cfdi:Retenciones"));
            for retencion in &self.retenciones {
                retenciones.add_child(Node::with_attributes(
                    "cfdi:Retencion",
                    [
                        ("Impuesto", retencion.impuesto.clone()),
                        ("Importe", self.format(retencion.importe)),
                    ],
                ));
            }
        }
        if !self.traslados.is_empty() || write_exentos {
            let traslados = impuestos.add_child(Node::new("cfdi:Traslados"));
            for traslado in &self.traslados {
                let mut node = Node::new("cfdi:Traslado");
                if is_40 {
                    node.set_attribute("Base", self.format(traslado.base));
                }
                node.add_attributes([
                    ("Impuesto", traslado.impuesto.clone()),
                    ("TipoFactor", traslado.tipo_factor.clone()),
                    ("TasaOCuota", traslado.tasa_o_cuota.clone()),
                    ("Importe", self.format(traslado.importe)),
                ]);
                traslados.add_child(node);
            }
            if write_exentos {
                for exento in &self.exentos {
                    traslados.add_child(Node::with_attributes(
                        "cfdi:Traslado",
                        [
                            ("Base", self.format(exento.base)),
                            ("Impuesto", exento.impuesto.clone()),
                            ("TipoFactor", exento.tipo_factor.clone()),
                        ],
                    ));
                }
            }
        }
    }

    fn write_impuestos_locales(&self, comprobante: &mut Node) {
        let path = ["cfdi:Complemento", "implocal:ImpuestosLocales"];
        if comprobante.search_node(&path).is_none() {
            return;
        }
        if self.locales_traslados.is_empty() && self.locales_retenciones.is_empty() {
            if let Some(complemento) = comprobante.first_child_mut("cfdi:Complemento") {
                complemento.remove_children_named("implocal:ImpuestosLocales");
                if complemento.children_count() == 0 {
                    comprobante.remove_children_named("cfdi:Complemento");
                }
            }
            return;
        }
        let retenidos = self.format(self.locales_impuestos_retenidos);
        let trasladados = self.format(self.locales_impuestos_trasladados);
        if let Some(implocal) = comprobante.search_node_mut(&path) {
            implocal.set_attribute("TotaldeRetenciones", retenidos);
            implocal.set_attribute("TotaldeTraslados", trasladados);
        }
    }
}

fn impuestos_locales(comprobante: &Node, plural: &str, singular: &str) -> Vec<ImpuestoLocal> {
    let child = format!("implocal:{plural}");
    comprobante
        .search_nodes(&["cfdi:Complemento", "implocal:ImpuestosLocales", &child])
        .into_iter()
        .map(|local| ImpuestoLocal {
            impuesto: local.attr(&format!("ImpLoc{singular}")).to_owned(),
            tasa: parse_decimal(local.attr(&format!("Tasade{singular}"))),
            importe: parse_decimal(local.attr("Importe")),
        })
        .collect()
}
