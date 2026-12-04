// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Detallista 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/detallista/detallista.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/detallista` |
//! | Prefijo | `detallista` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/detallista/detallista.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`Detallista`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Detallista 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/detallista";
/// Prefijo canónico del SAT para Detallista 1.0.
pub const PREFIX: &str = "detallista";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/sitio_internet/cfd/detallista/detallista.xsd";

/// Metadatos del esquema de Detallista 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "detallista10",
    title: "Detallista 1.0",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&DETALLISTA_SPEC],
};

define_element! {
    /// Nodo `detallista:detallista` (Detallista 1.0).
    ///
    /// Complemento requerido para la emision y recepcion de comprobantes fiscales digitales en el sector Retail
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:detallista="http://www.sat.gob.mx/detallista"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/detallista http://www.sat.gob.mx/sitio_internet/cfd/detallista/detallista.xsd"`
    /// - `type="SimpleInvoiceType"`
    /// - `contentVersion="1.3.1"`
    /// - `documentStructureVersion="AMC8.1"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `type` | opcional, fijo `SimpleInvoiceType` | `xs:string` | Tipo de transacción bajo estandar del sector detallista |
    /// | `contentVersion` | opcional, fijo `1.3.1` | `xs:string` | Versión del estandar XML utilizado para la elaboración de la guia del sector detallista |
    /// | `documentStructureVersion` | requerido, fijo `AMC8.1` | `xs:string` | Versión de la estructura del documento generado "AMC8.1 |
    /// | `documentStatus` | requerido | `xs:NMTOKEN`; valores: `ORIGINAL`, `COPY`, `REEMPLAZA`, `DELETE` | Función del mensaje |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:requestForPaymentIdentification` | requerido | [`RequestForPaymentIdentification`] |
    /// | `detallista:specialInstruction` | de 0 a 4 | [`SpecialInstruction`] |
    /// | `detallista:orderIdentification` | requerido | [`OrderIdentification`] |
    /// | `detallista:AdditionalInformation` | requerido | [`AdditionalInformation`] |
    /// | `detallista:DeliveryNote` | opcional | [`DeliveryNote`] |
    /// | `detallista:buyer` | requerido | [`Buyer`] |
    /// | `detallista:seller` | opcional | [`Seller`] |
    /// | `detallista:shipTo` | opcional | [`ShipTo`] |
    /// | `detallista:InvoiceCreator` | opcional | [`InvoiceCreator`] |
    /// | `detallista:Customs` | 0 o más | [`Customs`] |
    /// | `detallista:currency` | de 0 a 3 | [`Currency`] |
    /// | `detallista:paymentTerms` | opcional | [`PaymentTerms`] |
    /// | `detallista:shipmentDetail` | opcional | [`ShipmentDetail`] |
    /// | `detallista:allowanceCharge` | de 0 a 99 | [`AllowanceCharge`] |
    /// | `detallista:lineItem` | 0 o más | [`LineItem`] |
    /// | `detallista:totalAmount` | opcional | [`TotalAmount`] |
    /// | `detallista:TotalAllowanceCharge` | 0 o más | [`TotalAllowanceCharge`] |
    pub struct Detallista = "detallista:detallista";
    order = [
        "detallista:requestForPaymentIdentification",
        "detallista:specialInstruction",
        "detallista:orderIdentification",
        "detallista:AdditionalInformation",
        "detallista:DeliveryNote",
        "detallista:buyer",
        "detallista:seller",
        "detallista:shipTo",
        "detallista:InvoiceCreator",
        "detallista:Customs",
        "detallista:currency",
        "detallista:paymentTerms",
        "detallista:shipmentDetail",
        "detallista:allowanceCharge",
        "detallista:lineItem",
        "detallista:totalAmount",
        "detallista:TotalAllowanceCharge",
    ];
    fixed = [
        ("xmlns:detallista", "http://www.sat.gob.mx/detallista"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/detallista http://www.sat.gob.mx/sitio_internet/cfd/detallista/detallista.xsd"),
        ("type", "SimpleInvoiceType"),
        ("contentVersion", "1.3.1"),
        ("documentStructureVersion", "AMC8.1"),
    ];
    spec = DETALLISTA_SPEC, attributes = &DETALLISTA_ATTRIBUTES, children = &DETALLISTA_CHILDREN;
}

impl Detallista {
    /// Nodo hijo `detallista:requestForPaymentIdentification` (requerido), si existe.
    ///
    /// Nodo requerido que especifica la transacción a utilizar
    pub fn request_for_payment_identification(&self) -> Option<&RequestForPaymentIdentification> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:requestForPaymentIdentification`, creándolo si no existe.
    pub fn request_for_payment_identification_mut(
        &mut self,
    ) -> &mut RequestForPaymentIdentification {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:requestForPaymentIdentification`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido que especifica la transacción a utilizar
    pub fn add_request_for_payment_identification(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut RequestForPaymentIdentification {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Agrega un nuevo nodo hijo `detallista:specialInstruction` (de 0 a 4) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica que tipo de instrucciones comerciales son enviadas
    pub fn add_special_instruction(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut SpecialInstruction {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `detallista:specialInstruction`, uno por cada conjunto de atributos.
    pub fn multi_special_instruction<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_special_instruction(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `detallista:specialInstruction`.
    pub fn iter_special_instruction(&self) -> impl Iterator<Item = &SpecialInstruction> {
        self.node().elements::<SpecialInstruction>()
    }

    /// Nodo hijo `detallista:orderIdentification` (requerido), si existe.
    ///
    /// Nodo requerido que especifica información sobre la orden de compra a la que hace referencia la factura
    pub fn order_identification(&self) -> Option<&OrderIdentification> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:orderIdentification`, creándolo si no existe.
    pub fn order_identification_mut(&mut self) -> &mut OrderIdentification {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:orderIdentification`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido que especifica información sobre la orden de compra a la que hace referencia la factura
    pub fn add_order_identification(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut OrderIdentification {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `detallista:AdditionalInformation` (requerido), si existe.
    ///
    /// Nodo requerido que especifica las referencias adicionales a nivel global de la factura
    pub fn additional_information(&self) -> Option<&AdditionalInformation> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:AdditionalInformation`, creándolo si no existe.
    pub fn additional_information_mut(&mut self) -> &mut AdditionalInformation {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:AdditionalInformation`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido que especifica las referencias adicionales a nivel global de la factura
    pub fn add_additional_information(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut AdditionalInformation {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `detallista:DeliveryNote` (opcional), si existe.
    ///
    /// Nodo opcional donde se especifica información de recepción de mercancia.Información emitida por el comprador cuando recibe la mercancía que es facturada
    pub fn delivery_note(&self) -> Option<&DeliveryNote> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:DeliveryNote`, creándolo si no existe.
    pub fn delivery_note_mut(&mut self) -> &mut DeliveryNote {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:DeliveryNote`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional donde se especifica información de recepción de mercancia.Información emitida por el comprador cuando recibe la mercancía que es facturada
    pub fn add_delivery_note(&mut self, attributes: impl IntoAttributes) -> &mut DeliveryNote {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `detallista:buyer` (requerido), si existe.
    ///
    /// Nodo requerido que especifica información del comprador
    pub fn buyer(&self) -> Option<&Buyer> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:buyer`, creándolo si no existe.
    pub fn buyer_mut(&mut self) -> &mut Buyer {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:buyer`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido que especifica información del comprador
    pub fn add_buyer(&mut self, attributes: impl IntoAttributes) -> &mut Buyer {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `detallista:seller` (opcional), si existe.
    ///
    /// Nodo opcional que especifica información del vendedor
    pub fn seller(&self) -> Option<&Seller> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:seller`, creándolo si no existe.
    pub fn seller_mut(&mut self) -> &mut Seller {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:seller`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica información del vendedor
    pub fn add_seller(&mut self, attributes: impl IntoAttributes) -> &mut Seller {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `detallista:shipTo` (opcional), si existe.
    ///
    /// Nodo opcional que especifica la ubicación donde debe realizarse la entrega de la mercancía.
    pub fn ship_to(&self) -> Option<&ShipTo> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:shipTo`, creándolo si no existe.
    pub fn ship_to_mut(&mut self) -> &mut ShipTo {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:shipTo`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica la ubicación donde debe realizarse la entrega de la mercancía.
    pub fn add_ship_to(&mut self, attributes: impl IntoAttributes) -> &mut ShipTo {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `detallista:InvoiceCreator` (opcional), si existe.
    ///
    /// Nodo opcional que especifica la ubicación donde se especifica el identificador del emisor de la factura si es distinto del identificador del proveedor.
    pub fn invoice_creator(&self) -> Option<&InvoiceCreator> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:InvoiceCreator`, creándolo si no existe.
    pub fn invoice_creator_mut(&mut self) -> &mut InvoiceCreator {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:InvoiceCreator`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica la ubicación donde se especifica el identificador del emisor de la factura si es distinto del identificador del proveedor.
    pub fn add_invoice_creator(&mut self, attributes: impl IntoAttributes) -> &mut InvoiceCreator {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Agrega un nuevo nodo hijo `detallista:Customs` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica la ubicación de la aduana
    pub fn add_customs(&mut self, attributes: impl IntoAttributes) -> &mut Customs {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `detallista:Customs`, uno por cada conjunto de atributos.
    pub fn multi_customs<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_customs(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `detallista:Customs`.
    pub fn iter_customs(&self) -> impl Iterator<Item = &Customs> {
        self.node().elements::<Customs>()
    }

    /// Agrega un nuevo nodo hijo `detallista:currency` (de 0 a 3) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica el tipo de divisa utilizada, para efectos de comprobantes fiscales digitales emitidos UNICAMENTE se podrá utilizar como divisa la moneda nacional (MXN), sin embargo dentro del complemento se podrá detallar en otra de forma informativa.
    pub fn add_currency(&mut self, attributes: impl IntoAttributes) -> &mut Currency {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `detallista:currency`, uno por cada conjunto de atributos.
    pub fn multi_currency<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_currency(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `detallista:currency`.
    pub fn iter_currency(&self) -> impl Iterator<Item = &Currency> {
        self.node().elements::<Currency>()
    }

    /// Nodo hijo `detallista:paymentTerms` (opcional), si existe.
    ///
    /// Nodo opcional que especifica los términos de pago de la factura
    pub fn payment_terms(&self) -> Option<&PaymentTerms> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:paymentTerms`, creándolo si no existe.
    pub fn payment_terms_mut(&mut self) -> &mut PaymentTerms {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:paymentTerms`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica los términos de pago de la factura
    pub fn add_payment_terms(&mut self, attributes: impl IntoAttributes) -> &mut PaymentTerms {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `detallista:shipmentDetail` (opcional), si existe.
    ///
    /// Nodo opcional que especifica la información pertinente para el embarque de la mercancía.
    pub fn shipment_detail(&self) -> Option<&ShipmentDetail> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:shipmentDetail`, creándolo si no existe.
    pub fn shipment_detail_mut(&mut self) -> &mut ShipmentDetail {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:shipmentDetail`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica la información pertinente para el embarque de la mercancía.
    pub fn add_shipment_detail(&mut self, attributes: impl IntoAttributes) -> &mut ShipmentDetail {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Agrega un nuevo nodo hijo `detallista:allowanceCharge` (de 0 a 99) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica la información de los cargos o descuentos globales mercantiles por factura
    pub fn add_allowance_charge(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut AllowanceCharge {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `detallista:allowanceCharge`, uno por cada conjunto de atributos.
    pub fn multi_allowance_charge<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_allowance_charge(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `detallista:allowanceCharge`.
    pub fn iter_allowance_charge(&self) -> impl Iterator<Item = &AllowanceCharge> {
        self.node().elements::<AllowanceCharge>()
    }

    /// Agrega un nuevo nodo hijo `detallista:lineItem` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica la linea de detalle de la factura
    pub fn add_line_item(&mut self, attributes: impl IntoAttributes) -> &mut LineItem {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `detallista:lineItem`, uno por cada conjunto de atributos.
    pub fn multi_line_item<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_line_item(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `detallista:lineItem`.
    pub fn iter_line_item(&self) -> impl Iterator<Item = &LineItem> {
        self.node().elements::<LineItem>()
    }

    /// Nodo hijo `detallista:totalAmount` (opcional), si existe.
    ///
    /// Nodo opcional que especifica el monto total de las líneas de artículos.
    pub fn total_amount(&self) -> Option<&TotalAmount> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:totalAmount`, creándolo si no existe.
    pub fn total_amount_mut(&mut self) -> &mut TotalAmount {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:totalAmount`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica el monto total de las líneas de artículos.
    pub fn add_total_amount(&mut self, attributes: impl IntoAttributes) -> &mut TotalAmount {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Agrega un nuevo nodo hijo `detallista:TotalAllowanceCharge` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica el monto total de cargos o descuentos
    pub fn add_total_allowance_charge(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut TotalAllowanceCharge {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `detallista:TotalAllowanceCharge`, uno por cada conjunto de atributos.
    pub fn multi_total_allowance_charge<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_total_allowance_charge(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `detallista:TotalAllowanceCharge`.
    pub fn iter_total_allowance_charge(&self) -> impl Iterator<Item = &TotalAllowanceCharge> {
        self.node().elements::<TotalAllowanceCharge>()
    }
}

static DETALLISTA_ATTRIBUTES: [AttributeSpec; 4] = [
    AttributeSpec {
        name: "type",
        required: false,
        fixed: Some("SimpleInvoiceType"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            ..ValueSpec::DEFAULT
        },
        documentation: "Tipo de transacción bajo estandar del sector detallista",
    },
    AttributeSpec {
        name: "contentVersion",
        required: false,
        fixed: Some("1.3.1"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            ..ValueSpec::DEFAULT
        },
        documentation: "Versión del estandar XML utilizado para la elaboración de la guia del sector detallista",
    },
    AttributeSpec {
        name: "documentStructureVersion",
        required: true,
        fixed: Some("AMC8.1"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            ..ValueSpec::DEFAULT
        },
        documentation: "Versión de la estructura del documento generado \"AMC8.1",
    },
    AttributeSpec {
        name: "documentStatus",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:NMTOKEN",
            enumeration: &["ORIGINAL", "COPY", "REEMPLAZA", "DELETE"],
            ..ValueSpec::DEFAULT
        },
        documentation: "Función del mensaje",
    },
];

static DETALLISTA_CHILDREN: [ChildSpec; 17] = [
    ChildSpec {
        name: "detallista:requestForPaymentIdentification",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &REQUEST_FOR_PAYMENT_IDENTIFICATION_SPEC,
    },
    ChildSpec {
        name: "detallista:specialInstruction",
        min_occurs: 0,
        max_occurs: Some(4),
        choice: None,
        element: &SPECIAL_INSTRUCTION_SPEC,
    },
    ChildSpec {
        name: "detallista:orderIdentification",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &ORDER_IDENTIFICATION_SPEC,
    },
    ChildSpec {
        name: "detallista:AdditionalInformation",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &ADDITIONAL_INFORMATION_SPEC,
    },
    ChildSpec {
        name: "detallista:DeliveryNote",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &DELIVERY_NOTE_SPEC,
    },
    ChildSpec {
        name: "detallista:buyer",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &BUYER_SPEC,
    },
    ChildSpec {
        name: "detallista:seller",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &SELLER_SPEC,
    },
    ChildSpec {
        name: "detallista:shipTo",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &SHIP_TO_SPEC,
    },
    ChildSpec {
        name: "detallista:InvoiceCreator",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &INVOICE_CREATOR_SPEC,
    },
    ChildSpec {
        name: "detallista:Customs",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &CUSTOMS_SPEC,
    },
    ChildSpec {
        name: "detallista:currency",
        min_occurs: 0,
        max_occurs: Some(3),
        choice: None,
        element: &CURRENCY_SPEC,
    },
    ChildSpec {
        name: "detallista:paymentTerms",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &PAYMENT_TERMS_SPEC,
    },
    ChildSpec {
        name: "detallista:shipmentDetail",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &SHIPMENT_DETAIL_SPEC,
    },
    ChildSpec {
        name: "detallista:allowanceCharge",
        min_occurs: 0,
        max_occurs: Some(99),
        choice: None,
        element: &ALLOWANCE_CHARGE_SPEC,
    },
    ChildSpec {
        name: "detallista:lineItem",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &LINE_ITEM_SPEC,
    },
    ChildSpec {
        name: "detallista:totalAmount",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &TOTAL_AMOUNT_SPEC,
    },
    ChildSpec {
        name: "detallista:TotalAllowanceCharge",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &TOTAL_ALLOWANCE_CHARGE_SPEC,
    },
];

static DETALLISTA_SPEC: ElementSpec = ElementSpec {
    name: "detallista:detallista",
    namespace: NAMESPACE,
    rust_type: "Detallista",
    documentation: "Complemento requerido para la emision y recepcion de comprobantes fiscales digitales en el sector Retail",
    attributes: &DETALLISTA_ATTRIBUTES,
    children: &DETALLISTA_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Detallista>,
};

define_element! {
    /// Nodo `detallista:requestForPaymentIdentification` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica la transacción a utilizar
    ///
    /// Se usa dentro de: [`Detallista`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:entityType` | requerido | [`EntityType`] |
    pub struct RequestForPaymentIdentification = "detallista:requestForPaymentIdentification";
    order = [
        "detallista:entityType",
    ];
    spec = REQUEST_FOR_PAYMENT_IDENTIFICATION_SPEC, attributes = &[], children = &REQUEST_FOR_PAYMENT_IDENTIFICATION_CHILDREN;
}

impl RequestForPaymentIdentification {
    /// Nodo hijo `detallista:entityType` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el tipo de transacción
    pub fn entity_type(&self) -> Option<&EntityType> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:entityType`, creándolo si no existe.
    pub fn entity_type_mut(&mut self) -> &mut EntityType {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:entityType` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo requerido que especifica el tipo de transacción
    pub fn add_entity_type(&mut self, value: impl Into<String>) -> &mut EntityType {
        let element = self.entity_type_mut();
        element.node_mut().set_value(value);
        element
    }
}

static REQUEST_FOR_PAYMENT_IDENTIFICATION_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:entityType",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &ENTITY_TYPE_SPEC,
}];

static REQUEST_FOR_PAYMENT_IDENTIFICATION_SPEC: ElementSpec = ElementSpec {
    name: "detallista:requestForPaymentIdentification",
    namespace: NAMESPACE,
    rust_type: "RequestForPaymentIdentification",
    documentation: "Nodo requerido que especifica la transacción a utilizar",
    attributes: &[],
    children: &REQUEST_FOR_PAYMENT_IDENTIFICATION_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<RequestForPaymentIdentification>,
};

define_element! {
    /// Nodo `detallista:specialInstruction` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica que tipo de instrucciones comerciales son enviadas
    ///
    /// Se usa dentro de: [`Detallista`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `code` | requerido | `xs:NMTOKEN`; longitud de 1 a 3; valores: `AAB`, `DUT`, `PUR`, `ZZZ` | Atributo para especificar el codigo del tipo de instrucciones comerciales que son enviadas |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:text` | de 1 a 15 | [`Text`] |
    pub struct SpecialInstruction = "detallista:specialInstruction";
    order = [
        "detallista:text",
    ];
    spec = SPECIAL_INSTRUCTION_SPEC, attributes = &SPECIAL_INSTRUCTION_ATTRIBUTES, children = &SPECIAL_INSTRUCTION_CHILDREN;
}

impl SpecialInstruction {
    /// Agrega un nuevo nodo hijo `detallista:text` (de 1 a 15) con el contenido de texto indicado.
    ///
    /// Nodo requerido que especifica información de texto que aplica a todo el mensaje de la factura.
    pub fn add_text(&mut self, value: impl Into<String>) -> &mut Text {
        let mut element = Text::default();
        element.node_mut().set_value(value);
        self.node_mut().add_element(element)
    }

    /// Agrega varios nodos hijos `detallista:text`, uno por cada texto.
    pub fn multi_text<V: Into<String>>(
        &mut self,
        values: impl IntoIterator<Item = V>,
    ) -> &mut Self {
        for value in values {
            self.add_text(value);
        }
        self
    }

    /// Itera sobre los nodos hijos `detallista:text`.
    pub fn iter_text(&self) -> impl Iterator<Item = &Text> {
        self.node().elements::<Text>()
    }
}

static SPECIAL_INSTRUCTION_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "code",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &["AAB", "DUT", "PUR", "ZZZ"],
        min_length: Some(1),
        max_length: Some(3),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo para especificar el codigo del tipo de instrucciones comerciales que son enviadas",
}];

static SPECIAL_INSTRUCTION_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:text",
    min_occurs: 1,
    max_occurs: Some(15),
    choice: None,
    element: &TEXT_SPEC,
}];

static SPECIAL_INSTRUCTION_SPEC: ElementSpec = ElementSpec {
    name: "detallista:specialInstruction",
    namespace: NAMESPACE,
    rust_type: "SpecialInstruction",
    documentation: "Nodo opcional que especifica que tipo de instrucciones comerciales son enviadas",
    attributes: &SPECIAL_INSTRUCTION_ATTRIBUTES,
    children: &SPECIAL_INSTRUCTION_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<SpecialInstruction>,
};

define_element! {
    /// Nodo `detallista:orderIdentification` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica información sobre la orden de compra a la que hace referencia la factura
    ///
    /// Se usa dentro de: [`Detallista`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:referenceIdentification` | de 1 a 30 | [`ReferenceIdentification`] |
    /// | `detallista:ReferenceDate` | opcional | [`ReferenceDate`] |
    pub struct OrderIdentification = "detallista:orderIdentification";
    order = [
        "detallista:referenceIdentification",
        "detallista:ReferenceDate",
    ];
    spec = ORDER_IDENTIFICATION_SPEC, attributes = &[], children = &ORDER_IDENTIFICATION_CHILDREN;
}

impl OrderIdentification {
    /// Agrega un nuevo nodo hijo `detallista:referenceIdentification` (de 1 a 30) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido que especifica el número de orden de compra (comprador) a la que hace referencia la factura
    pub fn add_reference_identification(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut ReferenceIdentification {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `detallista:referenceIdentification`, uno por cada conjunto de atributos.
    pub fn multi_reference_identification<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_reference_identification(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `detallista:referenceIdentification`.
    pub fn iter_reference_identification(&self) -> impl Iterator<Item = &ReferenceIdentification> {
        self.node().elements::<ReferenceIdentification>()
    }

    /// Nodo hijo `detallista:ReferenceDate` (opcional), si existe.
    ///
    /// Nodo opcional que especifica la fecha de la orden de compra(comprador) a la que hace referencia la factura
    pub fn reference_date(&self) -> Option<&ReferenceDate> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:ReferenceDate`, creándolo si no existe.
    pub fn reference_date_mut(&mut self) -> &mut ReferenceDate {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:ReferenceDate` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo opcional que especifica la fecha de la orden de compra(comprador) a la que hace referencia la factura
    pub fn add_reference_date(&mut self, value: impl Into<String>) -> &mut ReferenceDate {
        let element = self.reference_date_mut();
        element.node_mut().set_value(value);
        element
    }
}

static ORDER_IDENTIFICATION_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "detallista:referenceIdentification",
        min_occurs: 1,
        max_occurs: Some(30),
        choice: None,
        element: &REFERENCE_IDENTIFICATION_SPEC,
    },
    ChildSpec {
        name: "detallista:ReferenceDate",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &REFERENCE_DATE_SPEC,
    },
];

static ORDER_IDENTIFICATION_SPEC: ElementSpec = ElementSpec {
    name: "detallista:orderIdentification",
    namespace: NAMESPACE,
    rust_type: "OrderIdentification",
    documentation: "Nodo requerido que especifica información sobre la orden de compra a la que hace referencia la factura",
    attributes: &[],
    children: &ORDER_IDENTIFICATION_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<OrderIdentification>,
};

define_element! {
    /// Nodo `detallista:AdditionalInformation` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica las referencias adicionales a nivel global de la factura
    ///
    /// Se usa dentro de: [`Detallista`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:referenceIdentification` | de 1 a 99 | [`DetallistaReferenceIdentification`] |
    pub struct AdditionalInformation = "detallista:AdditionalInformation";
    order = [
        "detallista:referenceIdentification",
    ];
    spec = ADDITIONAL_INFORMATION_SPEC, attributes = &[], children = &ADDITIONAL_INFORMATION_CHILDREN;
}

impl AdditionalInformation {
    /// Agrega un nuevo nodo hijo `detallista:referenceIdentification` (de 1 a 99) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido que especifica el número de referencia adicional
    pub fn add_reference_identification(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut DetallistaReferenceIdentification {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `detallista:referenceIdentification`, uno por cada conjunto de atributos.
    pub fn multi_reference_identification<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_reference_identification(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `detallista:referenceIdentification`.
    pub fn iter_reference_identification(
        &self,
    ) -> impl Iterator<Item = &DetallistaReferenceIdentification> {
        self.node().elements::<DetallistaReferenceIdentification>()
    }
}

static ADDITIONAL_INFORMATION_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:referenceIdentification",
    min_occurs: 1,
    max_occurs: Some(99),
    choice: None,
    element: &DETALLISTA_REFERENCE_IDENTIFICATION_SPEC,
}];

static ADDITIONAL_INFORMATION_SPEC: ElementSpec = ElementSpec {
    name: "detallista:AdditionalInformation",
    namespace: NAMESPACE,
    rust_type: "AdditionalInformation",
    documentation: "Nodo requerido que especifica las referencias adicionales a nivel global de la factura",
    attributes: &[],
    children: &ADDITIONAL_INFORMATION_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<AdditionalInformation>,
};

define_element! {
    /// Nodo `detallista:DeliveryNote` (Detallista 1.0).
    ///
    /// Nodo opcional donde se especifica información de recepción de mercancia.Información emitida por el comprador cuando recibe la mercancía que es facturada
    ///
    /// Se usa dentro de: [`Detallista`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:referenceIdentification` | de 1 a 30 | [`DeliveryNoteReferenceIdentification`] |
    /// | `detallista:ReferenceDate` | opcional | [`ReferenceDate`] |
    pub struct DeliveryNote = "detallista:DeliveryNote";
    order = [
        "detallista:referenceIdentification",
        "detallista:ReferenceDate",
    ];
    spec = DELIVERY_NOTE_SPEC, attributes = &[], children = &DELIVERY_NOTE_CHILDREN;
}

impl DeliveryNote {
    /// Agrega un nuevo nodo hijo `detallista:referenceIdentification` (de 1 a 30) con el contenido de texto indicado.
    ///
    /// Nodo requerido que especifica el numero de folio.
    pub fn add_reference_identification(
        &mut self,
        value: impl Into<String>,
    ) -> &mut DeliveryNoteReferenceIdentification {
        let mut element = DeliveryNoteReferenceIdentification::default();
        element.node_mut().set_value(value);
        self.node_mut().add_element(element)
    }

    /// Agrega varios nodos hijos `detallista:referenceIdentification`, uno por cada texto.
    pub fn multi_reference_identification<V: Into<String>>(
        &mut self,
        values: impl IntoIterator<Item = V>,
    ) -> &mut Self {
        for value in values {
            self.add_reference_identification(value);
        }
        self
    }

    /// Itera sobre los nodos hijos `detallista:referenceIdentification`.
    pub fn iter_reference_identification(
        &self,
    ) -> impl Iterator<Item = &DeliveryNoteReferenceIdentification> {
        self.node()
            .elements::<DeliveryNoteReferenceIdentification>()
    }

    /// Nodo hijo `detallista:ReferenceDate` (opcional), si existe.
    ///
    /// Nodo opcional que especifica la fecha en que fue asignado el no.
    pub fn reference_date(&self) -> Option<&ReferenceDate> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:ReferenceDate`, creándolo si no existe.
    pub fn reference_date_mut(&mut self) -> &mut ReferenceDate {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:ReferenceDate` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo opcional que especifica la fecha en que fue asignado el no.
    pub fn add_reference_date(&mut self, value: impl Into<String>) -> &mut ReferenceDate {
        let element = self.reference_date_mut();
        element.node_mut().set_value(value);
        element
    }
}

static DELIVERY_NOTE_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "detallista:referenceIdentification",
        min_occurs: 1,
        max_occurs: Some(30),
        choice: None,
        element: &DELIVERY_NOTE_REFERENCE_IDENTIFICATION_SPEC,
    },
    ChildSpec {
        name: "detallista:ReferenceDate",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &REFERENCE_DATE_SPEC,
    },
];

static DELIVERY_NOTE_SPEC: ElementSpec = ElementSpec {
    name: "detallista:DeliveryNote",
    namespace: NAMESPACE,
    rust_type: "DeliveryNote",
    documentation: "Nodo opcional donde se especifica información de recepción de mercancia.Información emitida por el comprador cuando recibe la mercancía que es facturada",
    attributes: &[],
    children: &DELIVERY_NOTE_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DeliveryNote>,
};

define_element! {
    /// Nodo `detallista:buyer` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica información del comprador
    ///
    /// Se usa dentro de: [`Detallista`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:gln` | requerido | [`Gln`] |
    /// | `detallista:contactInformation` | opcional | [`ContactInformation`] |
    pub struct Buyer = "detallista:buyer";
    order = [
        "detallista:gln",
        "detallista:contactInformation",
    ];
    spec = BUYER_SPEC, attributes = &[], children = &BUYER_CHILDREN;
}

impl Buyer {
    /// Nodo hijo `detallista:gln` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el número global de localización (GLN) del comprador.
    pub fn gln(&self) -> Option<&Gln> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:gln`, creándolo si no existe.
    pub fn gln_mut(&mut self) -> &mut Gln {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:gln` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo requerido que especifica el número global de localización (GLN) del comprador.
    pub fn add_gln(&mut self, value: impl Into<String>) -> &mut Gln {
        let element = self.gln_mut();
        element.node_mut().set_value(value);
        element
    }

    /// Nodo hijo `detallista:contactInformation` (opcional), si existe.
    ///
    /// Nodo requerido que especifica información del contacto de compras
    pub fn contact_information(&self) -> Option<&ContactInformation> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:contactInformation`, creándolo si no existe.
    pub fn contact_information_mut(&mut self) -> &mut ContactInformation {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:contactInformation`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido que especifica información del contacto de compras
    pub fn add_contact_information(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut ContactInformation {
        ElementChildren::single_child_with(self, attributes)
    }
}

static BUYER_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "detallista:gln",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &GLN_SPEC,
    },
    ChildSpec {
        name: "detallista:contactInformation",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &CONTACT_INFORMATION_SPEC,
    },
];

static BUYER_SPEC: ElementSpec = ElementSpec {
    name: "detallista:buyer",
    namespace: NAMESPACE,
    rust_type: "Buyer",
    documentation: "Nodo requerido que especifica información del comprador",
    attributes: &[],
    children: &BUYER_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Buyer>,
};

define_element! {
    /// Nodo `detallista:seller` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica información del vendedor
    ///
    /// Se usa dentro de: [`Detallista`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:gln` | requerido | [`Gln`] |
    /// | `detallista:alternatePartyIdentification` | requerido | [`AlternatePartyIdentification`] |
    pub struct Seller = "detallista:seller";
    order = [
        "detallista:gln",
        "detallista:alternatePartyIdentification",
    ];
    spec = SELLER_SPEC, attributes = &[], children = &SELLER_CHILDREN;
}

impl Seller {
    /// Nodo hijo `detallista:gln` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el número global de localización (GLN) del vendedor.
    pub fn gln(&self) -> Option<&Gln> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:gln`, creándolo si no existe.
    pub fn gln_mut(&mut self) -> &mut Gln {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:gln` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo requerido que especifica el número global de localización (GLN) del vendedor.
    pub fn add_gln(&mut self, value: impl Into<String>) -> &mut Gln {
        let element = self.gln_mut();
        element.node_mut().set_value(value);
        element
    }

    /// Nodo hijo `detallista:alternatePartyIdentification` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el código para identificar qué tipo de identificación secundaria se le asignó al proveedor
    pub fn alternate_party_identification(&self) -> Option<&AlternatePartyIdentification> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:alternatePartyIdentification`, creándolo si no existe.
    pub fn alternate_party_identification_mut(&mut self) -> &mut AlternatePartyIdentification {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:alternatePartyIdentification`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido que especifica el código para identificar qué tipo de identificación secundaria se le asignó al proveedor
    pub fn add_alternate_party_identification(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut AlternatePartyIdentification {
        ElementChildren::single_child_with(self, attributes)
    }
}

static SELLER_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "detallista:gln",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &GLN_SPEC,
    },
    ChildSpec {
        name: "detallista:alternatePartyIdentification",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &ALTERNATE_PARTY_IDENTIFICATION_SPEC,
    },
];

static SELLER_SPEC: ElementSpec = ElementSpec {
    name: "detallista:seller",
    namespace: NAMESPACE,
    rust_type: "Seller",
    documentation: "Nodo opcional que especifica información del vendedor",
    attributes: &[],
    children: &SELLER_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Seller>,
};

define_element! {
    /// Nodo `detallista:shipTo` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la ubicación donde debe realizarse la entrega de la mercancía.
    ///
    /// Se usa dentro de: [`Detallista`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:gln` | opcional | [`Gln`] |
    /// | `detallista:nameAndAddress` | opcional | [`NameAndAddress`] |
    pub struct ShipTo = "detallista:shipTo";
    order = [
        "detallista:gln",
        "detallista:nameAndAddress",
    ];
    spec = SHIP_TO_SPEC, attributes = &[], children = &SHIP_TO_CHILDREN;
}

impl ShipTo {
    /// Nodo hijo `detallista:gln` (opcional), si existe.
    ///
    /// Nodo opcional que especifica el número global de localización (GLN) de la ubicación a entregar la mercancía
    pub fn gln(&self) -> Option<&Gln> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:gln`, creándolo si no existe.
    pub fn gln_mut(&mut self) -> &mut Gln {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:gln` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo opcional que especifica el número global de localización (GLN) de la ubicación a entregar la mercancía
    pub fn add_gln(&mut self, value: impl Into<String>) -> &mut Gln {
        let element = self.gln_mut();
        element.node_mut().set_value(value);
        element
    }

    /// Nodo hijo `detallista:nameAndAddress` (opcional), si existe.
    ///
    /// Nodo opcional que especifica el nombre y dirección de la ubicación donde debe realizarse la entrega de mercancía
    pub fn name_and_address(&self) -> Option<&NameAndAddress> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:nameAndAddress`, creándolo si no existe.
    pub fn name_and_address_mut(&mut self) -> &mut NameAndAddress {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:nameAndAddress`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica el nombre y dirección de la ubicación donde debe realizarse la entrega de mercancía
    pub fn add_name_and_address(&mut self, attributes: impl IntoAttributes) -> &mut NameAndAddress {
        ElementChildren::single_child_with(self, attributes)
    }
}

static SHIP_TO_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "detallista:gln",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &GLN_SPEC,
    },
    ChildSpec {
        name: "detallista:nameAndAddress",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &NAME_AND_ADDRESS_SPEC,
    },
];

static SHIP_TO_SPEC: ElementSpec = ElementSpec {
    name: "detallista:shipTo",
    namespace: NAMESPACE,
    rust_type: "ShipTo",
    documentation: "Nodo opcional que especifica la ubicación donde debe realizarse la entrega de la mercancía.",
    attributes: &[],
    children: &SHIP_TO_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ShipTo>,
};

define_element! {
    /// Nodo `detallista:InvoiceCreator` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la ubicación donde se especifica el identificador del emisor de la factura si es distinto del identificador del proveedor.
    ///
    /// Se usa dentro de: [`Detallista`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:gln` | opcional | [`Gln`] |
    /// | `detallista:alternatePartyIdentification` | opcional | [`InvoiceCreatorAlternatePartyIdentification`] |
    /// | `detallista:nameAndAddress` | opcional | [`InvoiceCreatorNameAndAddress`] |
    pub struct InvoiceCreator = "detallista:InvoiceCreator";
    order = [
        "detallista:gln",
        "detallista:alternatePartyIdentification",
        "detallista:nameAndAddress",
    ];
    spec = INVOICE_CREATOR_SPEC, attributes = &[], children = &INVOICE_CREATOR_CHILDREN;
}

impl InvoiceCreator {
    /// Nodo hijo `detallista:gln` (opcional), si existe.
    ///
    /// Nodo opcional que especifica el número global de localización (GLN)de la ubicación del emisor de la factura
    pub fn gln(&self) -> Option<&Gln> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:gln`, creándolo si no existe.
    pub fn gln_mut(&mut self) -> &mut Gln {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:gln` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo opcional que especifica el número global de localización (GLN)de la ubicación del emisor de la factura
    pub fn add_gln(&mut self, value: impl Into<String>) -> &mut Gln {
        let element = self.gln_mut();
        element.node_mut().set_value(value);
        element
    }

    /// Nodo hijo `detallista:alternatePartyIdentification` (opcional), si existe.
    ///
    /// Nodo opcional que especifica la identificación secundaria del emisor de la factura
    pub fn alternate_party_identification(
        &self,
    ) -> Option<&InvoiceCreatorAlternatePartyIdentification> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:alternatePartyIdentification`, creándolo si no existe.
    pub fn alternate_party_identification_mut(
        &mut self,
    ) -> &mut InvoiceCreatorAlternatePartyIdentification {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:alternatePartyIdentification`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica la identificación secundaria del emisor de la factura
    pub fn add_alternate_party_identification(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut InvoiceCreatorAlternatePartyIdentification {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `detallista:nameAndAddress` (opcional), si existe.
    pub fn name_and_address(&self) -> Option<&InvoiceCreatorNameAndAddress> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:nameAndAddress`, creándolo si no existe.
    pub fn name_and_address_mut(&mut self) -> &mut InvoiceCreatorNameAndAddress {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:nameAndAddress`, le agrega los atributos indicados y lo devuelve.
    pub fn add_name_and_address(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut InvoiceCreatorNameAndAddress {
        ElementChildren::single_child_with(self, attributes)
    }
}

static INVOICE_CREATOR_CHILDREN: [ChildSpec; 3] = [
    ChildSpec {
        name: "detallista:gln",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &GLN_SPEC,
    },
    ChildSpec {
        name: "detallista:alternatePartyIdentification",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &INVOICE_CREATOR_ALTERNATE_PARTY_IDENTIFICATION_SPEC,
    },
    ChildSpec {
        name: "detallista:nameAndAddress",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &INVOICE_CREATOR_NAME_AND_ADDRESS_SPEC,
    },
];

static INVOICE_CREATOR_SPEC: ElementSpec = ElementSpec {
    name: "detallista:InvoiceCreator",
    namespace: NAMESPACE,
    rust_type: "InvoiceCreator",
    documentation: "Nodo opcional que especifica la ubicación donde se especifica el identificador del emisor de la factura si es distinto del identificador del proveedor.",
    attributes: &[],
    children: &INVOICE_CREATOR_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<InvoiceCreator>,
};

define_element! {
    /// Nodo `detallista:Customs` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la ubicación de la aduana
    ///
    /// Se usa dentro de: [`Detallista`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:gln` | opcional | [`Gln`] |
    pub struct Customs = "detallista:Customs";
    order = [
        "detallista:gln",
    ];
    spec = CUSTOMS_SPEC, attributes = &[], children = &CUSTOMS_CHILDREN;
}

impl Customs {
    /// Nodo hijo `detallista:gln` (opcional), si existe.
    ///
    /// Nodo opcional que especifica el número global de localización (GLN) de la aduana
    pub fn gln(&self) -> Option<&Gln> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:gln`, creándolo si no existe.
    pub fn gln_mut(&mut self) -> &mut Gln {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:gln` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo opcional que especifica el número global de localización (GLN) de la aduana
    pub fn add_gln(&mut self, value: impl Into<String>) -> &mut Gln {
        let element = self.gln_mut();
        element.node_mut().set_value(value);
        element
    }
}

static CUSTOMS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:gln",
    min_occurs: 0,
    max_occurs: Some(1),
    choice: None,
    element: &GLN_SPEC,
}];

static CUSTOMS_SPEC: ElementSpec = ElementSpec {
    name: "detallista:Customs",
    namespace: NAMESPACE,
    rust_type: "Customs",
    documentation: "Nodo opcional que especifica la ubicación de la aduana",
    attributes: &[],
    children: &CUSTOMS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Customs>,
};

define_element! {
    /// Nodo `detallista:currency` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica el tipo de divisa utilizada, para efectos de comprobantes fiscales digitales emitidos UNICAMENTE se podrá utilizar como divisa la moneda nacional (MXN), sin embargo dentro del complemento se podrá detallar en otra de forma informativa. Lo detallado en esta etiqueta deberá coincidir con lo declarado en las etiquetas del SAT considerando el tipo de cambio.
    ///
    /// Se usa dentro de: [`Detallista`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `currencyISOCode` | requerido | `xs:NMTOKEN`; longitud 3; valores: `MXN`, `XEU`, `USD` | Atributo para especificar el codigo de la moneda utilizada para detallar la relación de facturas.Todas las cantidades posteriores seran expresadas en la divisa detallada en esta etiqueta |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:currencyFunction` | de 1 a 3 | [`CurrencyFunction`] |
    /// | `detallista:rateOfChange` | opcional | [`RateOfChange`] |
    pub struct Currency = "detallista:currency";
    order = [
        "detallista:currencyFunction",
        "detallista:rateOfChange",
    ];
    spec = CURRENCY_SPEC, attributes = &CURRENCY_ATTRIBUTES, children = &CURRENCY_CHILDREN;
}

impl Currency {
    /// Agrega un nuevo nodo hijo `detallista:currencyFunction` (de 1 a 3) con el contenido de texto indicado.
    ///
    /// Nodo requerido que especifica la función de divisa
    pub fn add_currency_function(&mut self, value: impl Into<String>) -> &mut CurrencyFunction {
        let mut element = CurrencyFunction::default();
        element.node_mut().set_value(value);
        self.node_mut().add_element(element)
    }

    /// Agrega varios nodos hijos `detallista:currencyFunction`, uno por cada texto.
    pub fn multi_currency_function<V: Into<String>>(
        &mut self,
        values: impl IntoIterator<Item = V>,
    ) -> &mut Self {
        for value in values {
            self.add_currency_function(value);
        }
        self
    }

    /// Itera sobre los nodos hijos `detallista:currencyFunction`.
    pub fn iter_currency_function(&self) -> impl Iterator<Item = &CurrencyFunction> {
        self.node().elements::<CurrencyFunction>()
    }

    /// Nodo hijo `detallista:rateOfChange` (opcional), si existe.
    ///
    /// Nodo opcional que especifical la tasa de cambio que se aplica a las monedas.
    pub fn rate_of_change(&self) -> Option<&RateOfChange> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:rateOfChange`, creándolo si no existe.
    pub fn rate_of_change_mut(&mut self) -> &mut RateOfChange {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:rateOfChange` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo opcional que especifical la tasa de cambio que se aplica a las monedas.
    pub fn add_rate_of_change(&mut self, value: impl Into<String>) -> &mut RateOfChange {
        let element = self.rate_of_change_mut();
        element.node_mut().set_value(value);
        element
    }
}

static CURRENCY_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "currencyISOCode",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &["MXN", "XEU", "USD"],
        length: Some(3),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo para especificar el codigo de la moneda utilizada para detallar la relación de facturas.Todas las cantidades posteriores seran expresadas en la divisa detallada en esta etiqueta",
}];

static CURRENCY_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "detallista:currencyFunction",
        min_occurs: 1,
        max_occurs: Some(3),
        choice: None,
        element: &CURRENCY_FUNCTION_SPEC,
    },
    ChildSpec {
        name: "detallista:rateOfChange",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &RATE_OF_CHANGE_SPEC,
    },
];

static CURRENCY_SPEC: ElementSpec = ElementSpec {
    name: "detallista:currency",
    namespace: NAMESPACE,
    rust_type: "Currency",
    documentation: "Nodo opcional que especifica el tipo de divisa utilizada, para efectos de comprobantes fiscales digitales emitidos UNICAMENTE se podrá utilizar como divisa la moneda nacional (MXN), sin embargo dentro del complemento se podrá detallar en otra de forma informativa. Lo detallado en esta etiqueta deberá coincidir con lo declarado en las etiquetas del SAT considerando el tipo de cambio.",
    attributes: &CURRENCY_ATTRIBUTES,
    children: &CURRENCY_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Currency>,
};

define_element! {
    /// Nodo `detallista:paymentTerms` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica los términos de pago de la factura
    ///
    /// Se usa dentro de: [`Detallista`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `paymentTermsEvent` | opcional | `xs:NMTOKEN`; longitud de 1 a 15; valores: `DATE_OF_INVOICE`, `EFFECTIVE_DATE` | Atributo para especificar la referencia del tiempo de pago |
    /// | `PaymentTermsRelationTime` | opcional | `xs:NMTOKEN`; longitud de 1 a 15; valores: `REFERENCE_AFTER` | Atributo para especificar el termino de relación del tiempo de pago |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:netPayment` | opcional | [`NetPayment`] |
    /// | `detallista:discountPayment` | opcional | [`DiscountPayment`] |
    pub struct PaymentTerms = "detallista:paymentTerms";
    order = [
        "detallista:netPayment",
        "detallista:discountPayment",
    ];
    spec = PAYMENT_TERMS_SPEC, attributes = &PAYMENT_TERMS_ATTRIBUTES, children = &PAYMENT_TERMS_CHILDREN;
}

impl PaymentTerms {
    /// Nodo hijo `detallista:netPayment` (opcional), si existe.
    ///
    /// Nodo opcional que especifica las condiciones de pago
    pub fn net_payment(&self) -> Option<&NetPayment> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:netPayment`, creándolo si no existe.
    pub fn net_payment_mut(&mut self) -> &mut NetPayment {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:netPayment`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica las condiciones de pago
    pub fn add_net_payment(&mut self, attributes: impl IntoAttributes) -> &mut NetPayment {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `detallista:discountPayment` (opcional), si existe.
    ///
    /// Nodo opcional que especifica los descuentos por pago
    pub fn discount_payment(&self) -> Option<&DiscountPayment> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:discountPayment`, creándolo si no existe.
    pub fn discount_payment_mut(&mut self) -> &mut DiscountPayment {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:discountPayment`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica los descuentos por pago
    pub fn add_discount_payment(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut DiscountPayment {
        ElementChildren::single_child_with(self, attributes)
    }
}

static PAYMENT_TERMS_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "paymentTermsEvent",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:NMTOKEN",
            enumeration: &["DATE_OF_INVOICE", "EFFECTIVE_DATE"],
            min_length: Some(1),
            max_length: Some(15),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo para especificar la referencia del tiempo de pago",
    },
    AttributeSpec {
        name: "PaymentTermsRelationTime",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:NMTOKEN",
            enumeration: &["REFERENCE_AFTER"],
            min_length: Some(1),
            max_length: Some(15),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo para especificar el termino de relación del tiempo de pago",
    },
];

static PAYMENT_TERMS_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "detallista:netPayment",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &NET_PAYMENT_SPEC,
    },
    ChildSpec {
        name: "detallista:discountPayment",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &DISCOUNT_PAYMENT_SPEC,
    },
];

static PAYMENT_TERMS_SPEC: ElementSpec = ElementSpec {
    name: "detallista:paymentTerms",
    namespace: NAMESPACE,
    rust_type: "PaymentTerms",
    documentation: "Nodo opcional que especifica los términos de pago de la factura",
    attributes: &PAYMENT_TERMS_ATTRIBUTES,
    children: &PAYMENT_TERMS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<PaymentTerms>,
};

define_element! {
    /// Nodo `detallista:shipmentDetail` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la información pertinente para el embarque de la mercancía.
    ///
    /// Se usa dentro de: [`Detallista`].
    pub struct ShipmentDetail = "detallista:shipmentDetail";
    spec = SHIPMENT_DETAIL_SPEC, attributes = &[], children = &[];
}

static SHIPMENT_DETAIL_SPEC: ElementSpec = ElementSpec {
    name: "detallista:shipmentDetail",
    namespace: NAMESPACE,
    rust_type: "ShipmentDetail",
    documentation: "Nodo opcional que especifica la información pertinente para el embarque de la mercancía.",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ShipmentDetail>,
};

define_element! {
    /// Nodo `detallista:allowanceCharge` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la información de los cargos o descuentos globales mercantiles por factura
    ///
    /// Se usa dentro de: [`Detallista`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `allowanceChargeType` | requerido | `xs:NMTOKEN`; longitud de 1 a 16; valores: `ALLOWANCE_GLOBAL`, `CHARGE_GLOBAL` | Atributo indicador de cargo o descuento |
    /// | `settlementType` | requerido | `xs:NMTOKEN`; longitud de 1 a 11; valores: `BILL_BACK`, `OFF_INVOICE` | Atributo para especificar la imputación del descuento o cargo |
    /// | `sequenceNumber` | opcional | `xs:string`; longitud de 1 a 15 | Atributo indicador de secuencia de calculo |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:specialServicesType` | opcional | [`SpecialServicesType`] |
    /// | `detallista:monetaryAmountOrPercentage` | opcional | [`MonetaryAmountOrPercentage`] |
    pub struct AllowanceCharge = "detallista:allowanceCharge";
    order = [
        "detallista:specialServicesType",
        "detallista:monetaryAmountOrPercentage",
    ];
    spec = ALLOWANCE_CHARGE_SPEC, attributes = &ALLOWANCE_CHARGE_ATTRIBUTES, children = &ALLOWANCE_CHARGE_CHILDREN;
}

impl AllowanceCharge {
    /// Nodo hijo `detallista:specialServicesType` (opcional), si existe.
    ///
    /// Nodo opcional que especifica el tipo de descuento o cargo.
    pub fn special_services_type(&self) -> Option<&SpecialServicesType> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:specialServicesType`, creándolo si no existe.
    pub fn special_services_type_mut(&mut self) -> &mut SpecialServicesType {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:specialServicesType` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo opcional que especifica el tipo de descuento o cargo.
    pub fn add_special_services_type(
        &mut self,
        value: impl Into<String>,
    ) -> &mut SpecialServicesType {
        let element = self.special_services_type_mut();
        element.node_mut().set_value(value);
        element
    }

    /// Nodo hijo `detallista:monetaryAmountOrPercentage` (opcional), si existe.
    ///
    /// Nodo opcional que especifica la cantidad monetaria o porcentaje del descuento
    pub fn monetary_amount_or_percentage(&self) -> Option<&MonetaryAmountOrPercentage> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:monetaryAmountOrPercentage`, creándolo si no existe.
    pub fn monetary_amount_or_percentage_mut(&mut self) -> &mut MonetaryAmountOrPercentage {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:monetaryAmountOrPercentage`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica la cantidad monetaria o porcentaje del descuento
    pub fn add_monetary_amount_or_percentage(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut MonetaryAmountOrPercentage {
        ElementChildren::single_child_with(self, attributes)
    }
}

static ALLOWANCE_CHARGE_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "allowanceChargeType",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:NMTOKEN",
            enumeration: &["ALLOWANCE_GLOBAL", "CHARGE_GLOBAL"],
            min_length: Some(1),
            max_length: Some(16),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo indicador de cargo o descuento",
    },
    AttributeSpec {
        name: "settlementType",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:NMTOKEN",
            enumeration: &["BILL_BACK", "OFF_INVOICE"],
            min_length: Some(1),
            max_length: Some(11),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo para especificar la imputación del descuento o cargo",
    },
    AttributeSpec {
        name: "sequenceNumber",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(15),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo indicador de secuencia de calculo",
    },
];

static ALLOWANCE_CHARGE_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "detallista:specialServicesType",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &SPECIAL_SERVICES_TYPE_SPEC,
    },
    ChildSpec {
        name: "detallista:monetaryAmountOrPercentage",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &MONETARY_AMOUNT_OR_PERCENTAGE_SPEC,
    },
];

static ALLOWANCE_CHARGE_SPEC: ElementSpec = ElementSpec {
    name: "detallista:allowanceCharge",
    namespace: NAMESPACE,
    rust_type: "AllowanceCharge",
    documentation: "Nodo opcional que especifica la información de los cargos o descuentos globales mercantiles por factura",
    attributes: &ALLOWANCE_CHARGE_ATTRIBUTES,
    children: &ALLOWANCE_CHARGE_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<AllowanceCharge>,
};

define_element! {
    /// Nodo `detallista:lineItem` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la linea de detalle de la factura
    ///
    /// Se usa dentro de: [`Detallista`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `type` | opcional, por omisión `SimpleInvoiceLineItemType` | `xs:string`; longitud de 1 a 32 | Atributo para especificar el tipo de línea de detalle |
    /// | `number` | opcional | `xs:integer`; hasta 5 dígitos; hasta 0 decimales | Atributo para especificar el numero secuencial que se asigna a cada línea de detalle |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:tradeItemIdentification` | requerido | [`TradeItemIdentification`] |
    /// | `detallista:alternateTradeItemIdentification` | 0 o más | [`AlternateTradeItemIdentification`] |
    /// | `detallista:tradeItemDescriptionInformation` | opcional | [`TradeItemDescriptionInformation`] |
    /// | `detallista:invoicedQuantity` | requerido | [`InvoicedQuantity`] |
    /// | `detallista:aditionalQuantity` | 0 o más | [`AditionalQuantity`] |
    /// | `detallista:grossPrice` | opcional | [`GrossPrice`] |
    /// | `detallista:netPrice` | opcional | [`NetPrice`] |
    /// | `detallista:AdditionalInformation` | opcional | [`LineItemAdditionalInformation`] |
    /// | `detallista:Customs` | 0 o más | [`LineItemCustoms`] |
    /// | `detallista:LogisticUnits` | opcional | [`LogisticUnits`] |
    /// | `detallista:palletInformation` | opcional | [`PalletInformation`] |
    /// | `detallista:extendedAttributes` | opcional | [`ExtendedAttributes`] |
    /// | `detallista:allowanceCharge` | de 0 a 99 | [`LineItemAllowanceCharge`] |
    /// | `detallista:tradeItemTaxInformation` | de 0 a 99 | [`TradeItemTaxInformation`] |
    /// | `detallista:totalLineAmount` | requerido | [`TotalLineAmount`] |
    pub struct LineItem = "detallista:lineItem";
    order = [
        "detallista:tradeItemIdentification",
        "detallista:alternateTradeItemIdentification",
        "detallista:tradeItemDescriptionInformation",
        "detallista:invoicedQuantity",
        "detallista:aditionalQuantity",
        "detallista:grossPrice",
        "detallista:netPrice",
        "detallista:AdditionalInformation",
        "detallista:Customs",
        "detallista:LogisticUnits",
        "detallista:palletInformation",
        "detallista:extendedAttributes",
        "detallista:allowanceCharge",
        "detallista:tradeItemTaxInformation",
        "detallista:totalLineAmount",
    ];
    spec = LINE_ITEM_SPEC, attributes = &LINE_ITEM_ATTRIBUTES, children = &LINE_ITEM_CHILDREN;
}

impl LineItem {
    /// Nodo hijo `detallista:tradeItemIdentification` (requerido), si existe.
    ///
    /// Nodo requerido que especifica la identificación de cada artículo
    pub fn trade_item_identification(&self) -> Option<&TradeItemIdentification> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:tradeItemIdentification`, creándolo si no existe.
    pub fn trade_item_identification_mut(&mut self) -> &mut TradeItemIdentification {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:tradeItemIdentification`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido que especifica la identificación de cada artículo
    pub fn add_trade_item_identification(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut TradeItemIdentification {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Agrega un nuevo nodo hijo `detallista:alternateTradeItemIdentification` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica el numero de identificación adicional para el artículo.
    pub fn add_alternate_trade_item_identification(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut AlternateTradeItemIdentification {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `detallista:alternateTradeItemIdentification`, uno por cada conjunto de atributos.
    pub fn multi_alternate_trade_item_identification<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_alternate_trade_item_identification(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `detallista:alternateTradeItemIdentification`.
    pub fn iter_alternate_trade_item_identification(
        &self,
    ) -> impl Iterator<Item = &AlternateTradeItemIdentification> {
        self.node().elements::<AlternateTradeItemIdentification>()
    }

    /// Nodo hijo `detallista:tradeItemDescriptionInformation` (opcional), si existe.
    ///
    /// Nodo opcional que especifica el inicio de la descripción del artículo
    pub fn trade_item_description_information(&self) -> Option<&TradeItemDescriptionInformation> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:tradeItemDescriptionInformation`, creándolo si no existe.
    pub fn trade_item_description_information_mut(
        &mut self,
    ) -> &mut TradeItemDescriptionInformation {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:tradeItemDescriptionInformation`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica el inicio de la descripción del artículo
    pub fn add_trade_item_description_information(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut TradeItemDescriptionInformation {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `detallista:invoicedQuantity` (requerido), si existe.
    ///
    /// Nodo requerido que especifica la cantidad facturada del producto en la línea de articulo actual
    pub fn invoiced_quantity(&self) -> Option<&InvoicedQuantity> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:invoicedQuantity`, creándolo si no existe.
    pub fn invoiced_quantity_mut(&mut self) -> &mut InvoicedQuantity {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:invoicedQuantity`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido que especifica la cantidad facturada del producto en la línea de articulo actual
    pub fn add_invoiced_quantity(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut InvoicedQuantity {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Agrega un nuevo nodo hijo `detallista:aditionalQuantity` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica la cantidad que se esta declarando como adicional
    pub fn add_aditional_quantity(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut AditionalQuantity {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `detallista:aditionalQuantity`, uno por cada conjunto de atributos.
    pub fn multi_aditional_quantity<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_aditional_quantity(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `detallista:aditionalQuantity`.
    pub fn iter_aditional_quantity(&self) -> impl Iterator<Item = &AditionalQuantity> {
        self.node().elements::<AditionalQuantity>()
    }

    /// Nodo hijo `detallista:grossPrice` (opcional), si existe.
    ///
    /// Nodo opcional que especifica la declaración del precio bruto
    pub fn gross_price(&self) -> Option<&GrossPrice> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:grossPrice`, creándolo si no existe.
    pub fn gross_price_mut(&mut self) -> &mut GrossPrice {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:grossPrice`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica la declaración del precio bruto
    pub fn add_gross_price(&mut self, attributes: impl IntoAttributes) -> &mut GrossPrice {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `detallista:netPrice` (opcional), si existe.
    ///
    /// Nodo opcional que especifica la declaración del precion neto
    pub fn net_price(&self) -> Option<&NetPrice> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:netPrice`, creándolo si no existe.
    pub fn net_price_mut(&mut self) -> &mut NetPrice {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:netPrice`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica la declaración del precion neto
    pub fn add_net_price(&mut self, attributes: impl IntoAttributes) -> &mut NetPrice {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `detallista:AdditionalInformation` (opcional), si existe.
    ///
    /// Nodo opcional que especifica la información adicional de referencia en el detalle de productos
    pub fn additional_information(&self) -> Option<&LineItemAdditionalInformation> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:AdditionalInformation`, creándolo si no existe.
    pub fn additional_information_mut(&mut self) -> &mut LineItemAdditionalInformation {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:AdditionalInformation`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica la información adicional de referencia en el detalle de productos
    pub fn add_additional_information(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut LineItemAdditionalInformation {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Agrega un nuevo nodo hijo `detallista:Customs` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica la ubicación donde se especifica el identificador de la aduana
    pub fn add_customs(&mut self, attributes: impl IntoAttributes) -> &mut LineItemCustoms {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `detallista:Customs`, uno por cada conjunto de atributos.
    pub fn multi_customs<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_customs(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `detallista:Customs`.
    pub fn iter_customs(&self) -> impl Iterator<Item = &LineItemCustoms> {
        self.node().elements::<LineItemCustoms>()
    }

    /// Nodo hijo `detallista:LogisticUnits` (opcional), si existe.
    ///
    /// Nodo opcional que especifica la información de identificación logística
    pub fn logistic_units(&self) -> Option<&LogisticUnits> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:LogisticUnits`, creándolo si no existe.
    pub fn logistic_units_mut(&mut self) -> &mut LogisticUnits {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:LogisticUnits`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica la información de identificación logística
    pub fn add_logistic_units(&mut self, attributes: impl IntoAttributes) -> &mut LogisticUnits {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `detallista:palletInformation` (opcional), si existe.
    ///
    /// Nodo opcional que especifica la información de empaquetado
    pub fn pallet_information(&self) -> Option<&PalletInformation> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:palletInformation`, creándolo si no existe.
    pub fn pallet_information_mut(&mut self) -> &mut PalletInformation {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:palletInformation`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica la información de empaquetado
    pub fn add_pallet_information(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut PalletInformation {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `detallista:extendedAttributes` (opcional), si existe.
    ///
    /// Nodo opcional que especifica la información adicional de lote del producto facturado
    pub fn extended_attributes(&self) -> Option<&ExtendedAttributes> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:extendedAttributes`, creándolo si no existe.
    pub fn extended_attributes_mut(&mut self) -> &mut ExtendedAttributes {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:extendedAttributes`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica la información adicional de lote del producto facturado
    pub fn add_extended_attributes(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut ExtendedAttributes {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Agrega un nuevo nodo hijo `detallista:allowanceCharge` (de 0 a 99) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica la información de los cargos o descuentos globales por línea de artículo
    pub fn add_allowance_charge(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut LineItemAllowanceCharge {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `detallista:allowanceCharge`, uno por cada conjunto de atributos.
    pub fn multi_allowance_charge<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_allowance_charge(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `detallista:allowanceCharge`.
    pub fn iter_allowance_charge(&self) -> impl Iterator<Item = &LineItemAllowanceCharge> {
        self.node().elements::<LineItemAllowanceCharge>()
    }

    /// Agrega un nuevo nodo hijo `detallista:tradeItemTaxInformation` (de 0 a 99) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica los impuestos por cada línea de artículo
    pub fn add_trade_item_tax_information(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut TradeItemTaxInformation {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `detallista:tradeItemTaxInformation`, uno por cada conjunto de atributos.
    pub fn multi_trade_item_tax_information<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_trade_item_tax_information(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `detallista:tradeItemTaxInformation`.
    pub fn iter_trade_item_tax_information(
        &self,
    ) -> impl Iterator<Item = &TradeItemTaxInformation> {
        self.node().elements::<TradeItemTaxInformation>()
    }

    /// Nodo hijo `detallista:totalLineAmount` (requerido), si existe.
    ///
    /// Nodo requerido que especifica los importes monetarios por línea de articulo
    pub fn total_line_amount(&self) -> Option<&TotalLineAmount> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:totalLineAmount`, creándolo si no existe.
    pub fn total_line_amount_mut(&mut self) -> &mut TotalLineAmount {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:totalLineAmount`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido que especifica los importes monetarios por línea de articulo
    pub fn add_total_line_amount(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut TotalLineAmount {
        ElementChildren::single_child_with(self, attributes)
    }
}

static LINE_ITEM_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "type",
        required: false,
        fixed: None,
        default: Some("SimpleInvoiceLineItemType"),
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(32),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo para especificar el tipo de línea de detalle",
    },
    AttributeSpec {
        name: "number",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:integer",
            total_digits: Some(5),
            fraction_digits: Some(0),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo para especificar el numero secuencial que se asigna a cada línea de detalle",
    },
];

static LINE_ITEM_CHILDREN: [ChildSpec; 15] = [
    ChildSpec {
        name: "detallista:tradeItemIdentification",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &TRADE_ITEM_IDENTIFICATION_SPEC,
    },
    ChildSpec {
        name: "detallista:alternateTradeItemIdentification",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &ALTERNATE_TRADE_ITEM_IDENTIFICATION_SPEC,
    },
    ChildSpec {
        name: "detallista:tradeItemDescriptionInformation",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &TRADE_ITEM_DESCRIPTION_INFORMATION_SPEC,
    },
    ChildSpec {
        name: "detallista:invoicedQuantity",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &INVOICED_QUANTITY_SPEC,
    },
    ChildSpec {
        name: "detallista:aditionalQuantity",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &ADITIONAL_QUANTITY_SPEC,
    },
    ChildSpec {
        name: "detallista:grossPrice",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &GROSS_PRICE_SPEC,
    },
    ChildSpec {
        name: "detallista:netPrice",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &NET_PRICE_SPEC,
    },
    ChildSpec {
        name: "detallista:AdditionalInformation",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &LINE_ITEM_ADDITIONAL_INFORMATION_SPEC,
    },
    ChildSpec {
        name: "detallista:Customs",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &LINE_ITEM_CUSTOMS_SPEC,
    },
    ChildSpec {
        name: "detallista:LogisticUnits",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &LOGISTIC_UNITS_SPEC,
    },
    ChildSpec {
        name: "detallista:palletInformation",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &PALLET_INFORMATION_SPEC,
    },
    ChildSpec {
        name: "detallista:extendedAttributes",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &EXTENDED_ATTRIBUTES_SPEC,
    },
    ChildSpec {
        name: "detallista:allowanceCharge",
        min_occurs: 0,
        max_occurs: Some(99),
        choice: None,
        element: &LINE_ITEM_ALLOWANCE_CHARGE_SPEC,
    },
    ChildSpec {
        name: "detallista:tradeItemTaxInformation",
        min_occurs: 0,
        max_occurs: Some(99),
        choice: None,
        element: &TRADE_ITEM_TAX_INFORMATION_SPEC,
    },
    ChildSpec {
        name: "detallista:totalLineAmount",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &TOTAL_LINE_AMOUNT_SPEC,
    },
];

static LINE_ITEM_SPEC: ElementSpec = ElementSpec {
    name: "detallista:lineItem",
    namespace: NAMESPACE,
    rust_type: "LineItem",
    documentation: "Nodo opcional que especifica la linea de detalle de la factura",
    attributes: &LINE_ITEM_ATTRIBUTES,
    children: &LINE_ITEM_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<LineItem>,
};

define_element! {
    /// Nodo `detallista:totalAmount` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica el monto total de las líneas de artículos.
    ///
    /// Se usa dentro de: [`Detallista`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:Amount` | requerido | [`Amount`] |
    pub struct TotalAmount = "detallista:totalAmount";
    order = [
        "detallista:Amount",
    ];
    spec = TOTAL_AMOUNT_SPEC, attributes = &[], children = &TOTAL_AMOUNT_CHILDREN;
}

impl TotalAmount {
    /// Nodo hijo `detallista:Amount` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el monto
    pub fn amount(&self) -> Option<&Amount> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:Amount`, creándolo si no existe.
    pub fn amount_mut(&mut self) -> &mut Amount {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:Amount` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo requerido que especifica el monto
    pub fn add_amount(&mut self, value: impl Into<String>) -> &mut Amount {
        let element = self.amount_mut();
        element.node_mut().set_value(value);
        element
    }
}

static TOTAL_AMOUNT_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:Amount",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &AMOUNT_SPEC,
}];

static TOTAL_AMOUNT_SPEC: ElementSpec = ElementSpec {
    name: "detallista:totalAmount",
    namespace: NAMESPACE,
    rust_type: "TotalAmount",
    documentation: "Nodo opcional que especifica el monto total de las líneas de artículos.",
    attributes: &[],
    children: &TOTAL_AMOUNT_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<TotalAmount>,
};

define_element! {
    /// Nodo `detallista:TotalAllowanceCharge` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica el monto total de cargos o descuentos
    ///
    /// Se usa dentro de: [`Detallista`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `allowanceOrChargeType` | requerido | `xs:NMTOKEN`; longitud de 1 a 9; valores: `ALLOWANCE`, `CHARGE` | Atributo para especificar los cargos o descuentos consolidados |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:specialServicesType` | opcional | [`TotalAllowanceChargeSpecialServicesType`] |
    /// | `detallista:Amount` | opcional | [`Amount`] |
    pub struct TotalAllowanceCharge = "detallista:TotalAllowanceCharge";
    order = [
        "detallista:specialServicesType",
        "detallista:Amount",
    ];
    spec = TOTAL_ALLOWANCE_CHARGE_SPEC, attributes = &TOTAL_ALLOWANCE_CHARGE_ATTRIBUTES, children = &TOTAL_ALLOWANCE_CHARGE_CHILDREN;
}

impl TotalAllowanceCharge {
    /// Nodo hijo `detallista:specialServicesType` (opcional), si existe.
    ///
    /// Nodo opcional que especifica el tipo de descuento o cargo.
    pub fn special_services_type(&self) -> Option<&TotalAllowanceChargeSpecialServicesType> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:specialServicesType`, creándolo si no existe.
    pub fn special_services_type_mut(&mut self) -> &mut TotalAllowanceChargeSpecialServicesType {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:specialServicesType` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo opcional que especifica el tipo de descuento o cargo.
    pub fn add_special_services_type(
        &mut self,
        value: impl Into<String>,
    ) -> &mut TotalAllowanceChargeSpecialServicesType {
        let element = self.special_services_type_mut();
        element.node_mut().set_value(value);
        element
    }

    /// Nodo hijo `detallista:Amount` (opcional), si existe.
    ///
    /// Nodo opcional que especifica el monto total de los cargos o descuentos
    pub fn amount(&self) -> Option<&Amount> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:Amount`, creándolo si no existe.
    pub fn amount_mut(&mut self) -> &mut Amount {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:Amount` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo opcional que especifica el monto total de los cargos o descuentos
    pub fn add_amount(&mut self, value: impl Into<String>) -> &mut Amount {
        let element = self.amount_mut();
        element.node_mut().set_value(value);
        element
    }
}

static TOTAL_ALLOWANCE_CHARGE_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "allowanceOrChargeType",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &["ALLOWANCE", "CHARGE"],
        min_length: Some(1),
        max_length: Some(9),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo para especificar los cargos o descuentos consolidados",
}];

static TOTAL_ALLOWANCE_CHARGE_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "detallista:specialServicesType",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &TOTAL_ALLOWANCE_CHARGE_SPECIAL_SERVICES_TYPE_SPEC,
    },
    ChildSpec {
        name: "detallista:Amount",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &AMOUNT_SPEC,
    },
];

static TOTAL_ALLOWANCE_CHARGE_SPEC: ElementSpec = ElementSpec {
    name: "detallista:TotalAllowanceCharge",
    namespace: NAMESPACE,
    rust_type: "TotalAllowanceCharge",
    documentation: "Nodo opcional que especifica el monto total de cargos o descuentos",
    attributes: &TOTAL_ALLOWANCE_CHARGE_ATTRIBUTES,
    children: &TOTAL_ALLOWANCE_CHARGE_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<TotalAllowanceCharge>,
};

define_element! {
    /// Nodo `detallista:entityType` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica el tipo de transacción
    ///
    /// Se usa dentro de: [`RequestForPaymentIdentification`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:NMTOKEN`; valores: `INVOICE`, `DEBIT_NOTE`, `CREDIT_NOTE`, `LEASE_RECEIPT`, `HONORARY_RECEIPT`, `PARTIAL_INVOICE`, `TRANSPORT_DOCUMENT`, `AUTO_INVOICE`); establécelo con `set_value`.
    pub struct EntityType = "detallista:entityType";
    spec = ENTITY_TYPE_SPEC, attributes = &[], children = &[];
}

static ENTITY_TYPE_SPEC: ElementSpec = ElementSpec {
    name: "detallista:entityType",
    namespace: NAMESPACE,
    rust_type: "EntityType",
    documentation: "Nodo requerido que especifica el tipo de transacción",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &[
            "INVOICE",
            "DEBIT_NOTE",
            "CREDIT_NOTE",
            "LEASE_RECEIPT",
            "HONORARY_RECEIPT",
            "PARTIAL_INVOICE",
            "TRANSPORT_DOCUMENT",
            "AUTO_INVOICE",
        ],
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<EntityType>,
};

define_element! {
    /// Nodo `detallista:text` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica información de texto que aplica a todo el mensaje de la factura. La información estará en función al código del tema de texto
    ///
    /// Se usa dentro de: [`SpecialInstruction`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`; longitud de 1 a 255); establécelo con `set_value`.
    pub struct Text = "detallista:text";
    spec = TEXT_SPEC, attributes = &[], children = &[];
}

static TEXT_SPEC: ElementSpec = ElementSpec {
    name: "detallista:text",
    namespace: NAMESPACE,
    rust_type: "Text",
    documentation: "Nodo requerido que especifica información de texto que aplica a todo el mensaje de la factura. La información estará en función al código del tema de texto",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        min_length: Some(1),
        max_length: Some(255),
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<Text>,
};

define_element! {
    /// Nodo `detallista:referenceIdentification` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica el número de orden de compra (comprador) a la que hace referencia la factura
    ///
    /// Se usa dentro de: [`OrderIdentification`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `type` | requerido, fijo `ON` | `xs:NMTOKEN`; valores: `ON` | Atributo para especificar el codigo para identificar la orden de compra |
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`); establécelo con `set_value`.
    pub struct ReferenceIdentification = "detallista:referenceIdentification";
    spec = REFERENCE_IDENTIFICATION_SPEC, attributes = &REFERENCE_IDENTIFICATION_ATTRIBUTES, children = &[];
}

static REFERENCE_IDENTIFICATION_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "type",
    required: true,
    fixed: Some("ON"),
    default: None,
    value: ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &["ON"],
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo para especificar el codigo para identificar la orden de compra",
}];

static REFERENCE_IDENTIFICATION_SPEC: ElementSpec = ElementSpec {
    name: "detallista:referenceIdentification",
    namespace: NAMESPACE,
    rust_type: "ReferenceIdentification",
    documentation: "Nodo requerido que especifica el número de orden de compra (comprador) a la que hace referencia la factura",
    attributes: &REFERENCE_IDENTIFICATION_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<ReferenceIdentification>,
};

define_element! {
    /// Nodo `detallista:ReferenceDate` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la fecha de la orden de compra(comprador) a la que hace referencia la factura
    ///
    /// Se usa dentro de: [`OrderIdentification`], [`DeliveryNote`], [`LineItemCustoms`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:date`); establécelo con `set_value`.
    pub struct ReferenceDate = "detallista:ReferenceDate";
    spec = REFERENCE_DATE_SPEC, attributes = &[], children = &[];
}

static REFERENCE_DATE_SPEC: ElementSpec = ElementSpec {
    name: "detallista:ReferenceDate",
    namespace: NAMESPACE,
    rust_type: "ReferenceDate",
    documentation: "Nodo opcional que especifica la fecha de la orden de compra(comprador) a la que hace referencia la factura",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:date",
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<ReferenceDate>,
};

define_element! {
    /// Nodo `detallista:referenceIdentification` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica el número de referencia adicional
    ///
    /// Se usa dentro de: [`AdditionalInformation`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `type` | requerido | `xs:NMTOKEN`; valores: `AAE`, `CK`, `ACE`, `ATZ`, `DQ`, `IV`, `ON`, `AWR` | Atributo para especificar el codigo de referencias adicionales |
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`); establécelo con `set_value`.
    pub struct DetallistaReferenceIdentification = "detallista:referenceIdentification";
    spec = DETALLISTA_REFERENCE_IDENTIFICATION_SPEC, attributes = &DETALLISTA_REFERENCE_IDENTIFICATION_ATTRIBUTES, children = &[];
}

static DETALLISTA_REFERENCE_IDENTIFICATION_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "type",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &["AAE", "CK", "ACE", "ATZ", "DQ", "IV", "ON", "AWR"],
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo para especificar el codigo de referencias adicionales",
}];

static DETALLISTA_REFERENCE_IDENTIFICATION_SPEC: ElementSpec = ElementSpec {
    name: "detallista:referenceIdentification",
    namespace: NAMESPACE,
    rust_type: "DetallistaReferenceIdentification",
    documentation: "Nodo requerido que especifica el número de referencia adicional",
    attributes: &DETALLISTA_REFERENCE_IDENTIFICATION_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<DetallistaReferenceIdentification>,
};

define_element! {
    /// Nodo `detallista:referenceIdentification` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica el numero de folio. Número emitido por el comprador cuando recibe la mercancía que es facturada
    ///
    /// Se usa dentro de: [`DeliveryNote`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`; longitud de 1 a 35); establécelo con `set_value`.
    pub struct DeliveryNoteReferenceIdentification = "detallista:referenceIdentification";
    spec = DELIVERY_NOTE_REFERENCE_IDENTIFICATION_SPEC, attributes = &[], children = &[];
}

static DELIVERY_NOTE_REFERENCE_IDENTIFICATION_SPEC: ElementSpec = ElementSpec {
    name: "detallista:referenceIdentification",
    namespace: NAMESPACE,
    rust_type: "DeliveryNoteReferenceIdentification",
    documentation: "Nodo requerido que especifica el numero de folio. Número emitido por el comprador cuando recibe la mercancía que es facturada",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        min_length: Some(1),
        max_length: Some(35),
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<DeliveryNoteReferenceIdentification>,
};

define_element! {
    /// Nodo `detallista:gln` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica el número global de localización (GLN) del comprador.
    ///
    /// Se usa dentro de: [`Buyer`], [`Seller`], [`ShipTo`], [`InvoiceCreator`], [`Customs`], [`LineItemCustoms`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`; longitud 13); establécelo con `set_value`.
    pub struct Gln = "detallista:gln";
    spec = GLN_SPEC, attributes = &[], children = &[];
}

static GLN_SPEC: ElementSpec = ElementSpec {
    name: "detallista:gln",
    namespace: NAMESPACE,
    rust_type: "Gln",
    documentation: "Nodo requerido que especifica el número global de localización (GLN) del comprador.",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        length: Some(13),
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<Gln>,
};

define_element! {
    /// Nodo `detallista:contactInformation` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica información del contacto de compras
    ///
    /// Se usa dentro de: [`Buyer`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:personOrDepartmentName` | requerido | [`PersonOrDepartmentName`] |
    pub struct ContactInformation = "detallista:contactInformation";
    order = [
        "detallista:personOrDepartmentName",
    ];
    spec = CONTACT_INFORMATION_SPEC, attributes = &[], children = &CONTACT_INFORMATION_CHILDREN;
}

impl ContactInformation {
    /// Nodo hijo `detallista:personOrDepartmentName` (requerido), si existe.
    ///
    /// Etiqueta que especifica el contacto de compras
    pub fn person_or_department_name(&self) -> Option<&PersonOrDepartmentName> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:personOrDepartmentName`, creándolo si no existe.
    pub fn person_or_department_name_mut(&mut self) -> &mut PersonOrDepartmentName {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:personOrDepartmentName`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Etiqueta que especifica el contacto de compras
    pub fn add_person_or_department_name(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut PersonOrDepartmentName {
        ElementChildren::single_child_with(self, attributes)
    }
}

static CONTACT_INFORMATION_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:personOrDepartmentName",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &PERSON_OR_DEPARTMENT_NAME_SPEC,
}];

static CONTACT_INFORMATION_SPEC: ElementSpec = ElementSpec {
    name: "detallista:contactInformation",
    namespace: NAMESPACE,
    rust_type: "ContactInformation",
    documentation: "Nodo requerido que especifica información del contacto de compras",
    attributes: &[],
    children: &CONTACT_INFORMATION_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ContactInformation>,
};

define_element! {
    /// Nodo `detallista:alternatePartyIdentification` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica el código para identificar qué tipo de identificación secundaria se le asignó al proveedor
    ///
    /// Se usa dentro de: [`Seller`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `type` | requerido | `xs:NMTOKEN`; longitud de 1 a 40; valores: `SELLER_ASSIGNED_IDENTIFIER_FOR_A_PARTY`, `IEPS_REFERENCE` | Atributo para especificar el tipo de identificación secundaria se le asigno al proveedor |
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`); establécelo con `set_value`.
    pub struct AlternatePartyIdentification = "detallista:alternatePartyIdentification";
    spec = ALTERNATE_PARTY_IDENTIFICATION_SPEC, attributes = &ALTERNATE_PARTY_IDENTIFICATION_ATTRIBUTES, children = &[];
}

static ALTERNATE_PARTY_IDENTIFICATION_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "type",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &["SELLER_ASSIGNED_IDENTIFIER_FOR_A_PARTY", "IEPS_REFERENCE"],
        min_length: Some(1),
        max_length: Some(40),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo para especificar el tipo de identificación secundaria se le asigno al proveedor",
}];

static ALTERNATE_PARTY_IDENTIFICATION_SPEC: ElementSpec = ElementSpec {
    name: "detallista:alternatePartyIdentification",
    namespace: NAMESPACE,
    rust_type: "AlternatePartyIdentification",
    documentation: "Nodo requerido que especifica el código para identificar qué tipo de identificación secundaria se le asignó al proveedor",
    attributes: &ALTERNATE_PARTY_IDENTIFICATION_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<AlternatePartyIdentification>,
};

define_element! {
    /// Nodo `detallista:nameAndAddress` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica el nombre y dirección de la ubicación donde debe realizarse la entrega de mercancía
    ///
    /// Se usa dentro de: [`ShipTo`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:name` | 0 o más | [`Name`] |
    /// | `detallista:streetAddressOne` | 0 o más | [`StreetAddressOne`] |
    /// | `detallista:city` | 0 o más | [`City`] |
    /// | `detallista:postalCode` | 0 o más | [`PostalCode`] |
    pub struct NameAndAddress = "detallista:nameAndAddress";
    order = [
        "detallista:name",
        "detallista:streetAddressOne",
        "detallista:city",
        "detallista:postalCode",
    ];
    spec = NAME_AND_ADDRESS_SPEC, attributes = &[], children = &NAME_AND_ADDRESS_CHILDREN;
}

impl NameAndAddress {
    /// Agrega un nuevo nodo hijo `detallista:name` (0 o más) con el contenido de texto indicado.
    ///
    /// Nodo opcional que especifica la razón social de la empresa a donde se va a embarcar en caso de ser diferente al comprador, o el nombre de la bodega o centro de distribución
    pub fn add_name(&mut self, value: impl Into<String>) -> &mut Name {
        let mut element = Name::default();
        element.node_mut().set_value(value);
        self.node_mut().add_element(element)
    }

    /// Agrega varios nodos hijos `detallista:name`, uno por cada texto.
    pub fn multi_name<V: Into<String>>(
        &mut self,
        values: impl IntoIterator<Item = V>,
    ) -> &mut Self {
        for value in values {
            self.add_name(value);
        }
        self
    }

    /// Itera sobre los nodos hijos `detallista:name`.
    pub fn iter_name(&self) -> impl Iterator<Item = &Name> {
        self.node().elements::<Name>()
    }

    /// Agrega un nuevo nodo hijo `detallista:streetAddressOne` (0 o más) con el contenido de texto indicado.
    ///
    /// Nodo opcional que especifica el domicilio a donde se embarcara la mercancía: Calle, número exterior, número interior y colonias
    pub fn add_street_address_one(&mut self, value: impl Into<String>) -> &mut StreetAddressOne {
        let mut element = StreetAddressOne::default();
        element.node_mut().set_value(value);
        self.node_mut().add_element(element)
    }

    /// Agrega varios nodos hijos `detallista:streetAddressOne`, uno por cada texto.
    pub fn multi_street_address_one<V: Into<String>>(
        &mut self,
        values: impl IntoIterator<Item = V>,
    ) -> &mut Self {
        for value in values {
            self.add_street_address_one(value);
        }
        self
    }

    /// Itera sobre los nodos hijos `detallista:streetAddressOne`.
    pub fn iter_street_address_one(&self) -> impl Iterator<Item = &StreetAddressOne> {
        self.node().elements::<StreetAddressOne>()
    }

    /// Agrega un nuevo nodo hijo `detallista:city` (0 o más) con el contenido de texto indicado.
    ///
    /// Nodo opcional que especifica la ciudad donde se encuentra el domicilio a donde se embarcará la mercancía
    pub fn add_city(&mut self, value: impl Into<String>) -> &mut City {
        let mut element = City::default();
        element.node_mut().set_value(value);
        self.node_mut().add_element(element)
    }

    /// Agrega varios nodos hijos `detallista:city`, uno por cada texto.
    pub fn multi_city<V: Into<String>>(
        &mut self,
        values: impl IntoIterator<Item = V>,
    ) -> &mut Self {
        for value in values {
            self.add_city(value);
        }
        self
    }

    /// Itera sobre los nodos hijos `detallista:city`.
    pub fn iter_city(&self) -> impl Iterator<Item = &City> {
        self.node().elements::<City>()
    }

    /// Agrega un nuevo nodo hijo `detallista:postalCode` (0 o más) con el contenido de texto indicado.
    ///
    /// Nodo opcional que especifica el codigo postal del domicilio a donde se embarcara la mercancía
    pub fn add_postal_code(&mut self, value: impl Into<String>) -> &mut PostalCode {
        let mut element = PostalCode::default();
        element.node_mut().set_value(value);
        self.node_mut().add_element(element)
    }

    /// Agrega varios nodos hijos `detallista:postalCode`, uno por cada texto.
    pub fn multi_postal_code<V: Into<String>>(
        &mut self,
        values: impl IntoIterator<Item = V>,
    ) -> &mut Self {
        for value in values {
            self.add_postal_code(value);
        }
        self
    }

    /// Itera sobre los nodos hijos `detallista:postalCode`.
    pub fn iter_postal_code(&self) -> impl Iterator<Item = &PostalCode> {
        self.node().elements::<PostalCode>()
    }
}

static NAME_AND_ADDRESS_CHILDREN: [ChildSpec; 4] = [
    ChildSpec {
        name: "detallista:name",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &NAME_SPEC,
    },
    ChildSpec {
        name: "detallista:streetAddressOne",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &STREET_ADDRESS_ONE_SPEC,
    },
    ChildSpec {
        name: "detallista:city",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &CITY_SPEC,
    },
    ChildSpec {
        name: "detallista:postalCode",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &POSTAL_CODE_SPEC,
    },
];

static NAME_AND_ADDRESS_SPEC: ElementSpec = ElementSpec {
    name: "detallista:nameAndAddress",
    namespace: NAMESPACE,
    rust_type: "NameAndAddress",
    documentation: "Nodo opcional que especifica el nombre y dirección de la ubicación donde debe realizarse la entrega de mercancía",
    attributes: &[],
    children: &NAME_AND_ADDRESS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<NameAndAddress>,
};

define_element! {
    /// Nodo `detallista:alternatePartyIdentification` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la identificación secundaria del emisor de la factura
    ///
    /// Se usa dentro de: [`InvoiceCreator`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `type` | requerido | `xs:NMTOKEN`; longitud 2; valores: `VA`, `IA` | Atributo para especificar el tipo de identificación secundaria se le asigno al proveedor |
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`); establécelo con `set_value`.
    pub struct InvoiceCreatorAlternatePartyIdentification = "detallista:alternatePartyIdentification";
    spec = INVOICE_CREATOR_ALTERNATE_PARTY_IDENTIFICATION_SPEC, attributes = &INVOICE_CREATOR_ALTERNATE_PARTY_IDENTIFICATION_ATTRIBUTES, children = &[];
}

static INVOICE_CREATOR_ALTERNATE_PARTY_IDENTIFICATION_ATTRIBUTES: [AttributeSpec; 1] = [
    AttributeSpec {
        name: "type",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:NMTOKEN",
            enumeration: &["VA", "IA"],
            length: Some(2),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo para especificar el tipo de identificación secundaria se le asigno al proveedor",
    },
];

static INVOICE_CREATOR_ALTERNATE_PARTY_IDENTIFICATION_SPEC: ElementSpec = ElementSpec {
    name: "detallista:alternatePartyIdentification",
    namespace: NAMESPACE,
    rust_type: "InvoiceCreatorAlternatePartyIdentification",
    documentation: "Nodo opcional que especifica la identificación secundaria del emisor de la factura",
    attributes: &INVOICE_CREATOR_ALTERNATE_PARTY_IDENTIFICATION_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<InvoiceCreatorAlternatePartyIdentification>,
};

define_element! {
    /// Nodo `detallista:nameAndAddress` (Detallista 1.0).
    ///
    /// Se usa dentro de: [`InvoiceCreator`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:name` | opcional | [`Name`] |
    /// | `detallista:streetAddressOne` | opcional | [`StreetAddressOne`] |
    /// | `detallista:city` | opcional | [`City`] |
    /// | `detallista:postalCode` | opcional | [`PostalCode`] |
    pub struct InvoiceCreatorNameAndAddress = "detallista:nameAndAddress";
    order = [
        "detallista:name",
        "detallista:streetAddressOne",
        "detallista:city",
        "detallista:postalCode",
    ];
    spec = INVOICE_CREATOR_NAME_AND_ADDRESS_SPEC, attributes = &[], children = &INVOICE_CREATOR_NAME_AND_ADDRESS_CHILDREN;
}

impl InvoiceCreatorNameAndAddress {
    /// Nodo hijo `detallista:name` (opcional), si existe.
    ///
    /// Nodo opcional que especifica la razón social de la empresa a dende se emite la factura en caso de ser diferente al identificador del proveedor
    pub fn get_name(&self) -> Option<&Name> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:name`, creándolo si no existe.
    pub fn name_mut(&mut self) -> &mut Name {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:name` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo opcional que especifica la razón social de la empresa a dende se emite la factura en caso de ser diferente al identificador del proveedor
    pub fn add_name(&mut self, value: impl Into<String>) -> &mut Name {
        let element = self.name_mut();
        element.node_mut().set_value(value);
        element
    }

    /// Nodo hijo `detallista:streetAddressOne` (opcional), si existe.
    ///
    /// Nodo opcional que especifica el domicilio del emisor de la factura: Calle, número exterior, número interior y colonias
    pub fn street_address_one(&self) -> Option<&StreetAddressOne> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:streetAddressOne`, creándolo si no existe.
    pub fn street_address_one_mut(&mut self) -> &mut StreetAddressOne {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:streetAddressOne` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo opcional que especifica el domicilio del emisor de la factura: Calle, número exterior, número interior y colonias
    pub fn add_street_address_one(&mut self, value: impl Into<String>) -> &mut StreetAddressOne {
        let element = self.street_address_one_mut();
        element.node_mut().set_value(value);
        element
    }

    /// Nodo hijo `detallista:city` (opcional), si existe.
    ///
    /// Nodo opcional que especifica la ciudad donde se encuentra el domicilio del emisor de la factura
    pub fn city(&self) -> Option<&City> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:city`, creándolo si no existe.
    pub fn city_mut(&mut self) -> &mut City {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:city` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo opcional que especifica la ciudad donde se encuentra el domicilio del emisor de la factura
    pub fn add_city(&mut self, value: impl Into<String>) -> &mut City {
        let element = self.city_mut();
        element.node_mut().set_value(value);
        element
    }

    /// Nodo hijo `detallista:postalCode` (opcional), si existe.
    ///
    /// Nodo opcional que especifica el codigo postal del domicilio del emisor de la factura
    pub fn postal_code(&self) -> Option<&PostalCode> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:postalCode`, creándolo si no existe.
    pub fn postal_code_mut(&mut self) -> &mut PostalCode {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:postalCode` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo opcional que especifica el codigo postal del domicilio del emisor de la factura
    pub fn add_postal_code(&mut self, value: impl Into<String>) -> &mut PostalCode {
        let element = self.postal_code_mut();
        element.node_mut().set_value(value);
        element
    }
}

static INVOICE_CREATOR_NAME_AND_ADDRESS_CHILDREN: [ChildSpec; 4] = [
    ChildSpec {
        name: "detallista:name",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &NAME_SPEC,
    },
    ChildSpec {
        name: "detallista:streetAddressOne",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &STREET_ADDRESS_ONE_SPEC,
    },
    ChildSpec {
        name: "detallista:city",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &CITY_SPEC,
    },
    ChildSpec {
        name: "detallista:postalCode",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &POSTAL_CODE_SPEC,
    },
];

static INVOICE_CREATOR_NAME_AND_ADDRESS_SPEC: ElementSpec = ElementSpec {
    name: "detallista:nameAndAddress",
    namespace: NAMESPACE,
    rust_type: "InvoiceCreatorNameAndAddress",
    documentation: "",
    attributes: &[],
    children: &INVOICE_CREATOR_NAME_AND_ADDRESS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<InvoiceCreatorNameAndAddress>,
};

define_element! {
    /// Nodo `detallista:currencyFunction` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica la función de divisa
    ///
    /// Se usa dentro de: [`Currency`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:NMTOKEN`; longitud de 1 a 16; valores: `BILLING_CURRENCY`, `PRICE_CURRENCY`, `PAYMENT_CURRENCY`); establécelo con `set_value`.
    pub struct CurrencyFunction = "detallista:currencyFunction";
    spec = CURRENCY_FUNCTION_SPEC, attributes = &[], children = &[];
}

static CURRENCY_FUNCTION_SPEC: ElementSpec = ElementSpec {
    name: "detallista:currencyFunction",
    namespace: NAMESPACE,
    rust_type: "CurrencyFunction",
    documentation: "Nodo requerido que especifica la función de divisa",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &["BILLING_CURRENCY", "PRICE_CURRENCY", "PAYMENT_CURRENCY"],
        min_length: Some(1),
        max_length: Some(16),
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<CurrencyFunction>,
};

define_element! {
    /// Nodo `detallista:rateOfChange` (Detallista 1.0).
    ///
    /// Nodo opcional que especifical la tasa de cambio que se aplica a las monedas. La regla general para calcular la tasa de cambio es la siguiente: Divisa de Referencia multiplicada por la Tasa = Divisa Objetivo
    ///
    /// Se usa dentro de: [`Currency`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:decimal`); establécelo con `set_value`.
    pub struct RateOfChange = "detallista:rateOfChange";
    spec = RATE_OF_CHANGE_SPEC, attributes = &[], children = &[];
}

static RATE_OF_CHANGE_SPEC: ElementSpec = ElementSpec {
    name: "detallista:rateOfChange",
    namespace: NAMESPACE,
    rust_type: "RateOfChange",
    documentation: "Nodo opcional que especifical la tasa de cambio que se aplica a las monedas. La regla general para calcular la tasa de cambio es la siguiente: Divisa de Referencia multiplicada por la Tasa = Divisa Objetivo",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:decimal",
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<RateOfChange>,
};

define_element! {
    /// Nodo `detallista:netPayment` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica las condiciones de pago
    ///
    /// Se usa dentro de: [`PaymentTerms`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `netPaymentTermsType` | requerido | `xs:NMTOKEN`; longitud de 1 a 22; valores: `BASIC_NET`, `END_OF_MONTH`, `BASIC_DISCOUNT_OFFERED` | Atributo para especificar las condiciones de pago |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:paymentTimePeriod` | opcional | [`PaymentTimePeriod`] |
    pub struct NetPayment = "detallista:netPayment";
    order = [
        "detallista:paymentTimePeriod",
    ];
    spec = NET_PAYMENT_SPEC, attributes = &NET_PAYMENT_ATTRIBUTES, children = &NET_PAYMENT_CHILDREN;
}

impl NetPayment {
    /// Nodo hijo `detallista:paymentTimePeriod` (opcional), si existe.
    ///
    /// Nodo opcional que especifica el periodo de pago de la factura
    pub fn payment_time_period(&self) -> Option<&PaymentTimePeriod> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:paymentTimePeriod`, creándolo si no existe.
    pub fn payment_time_period_mut(&mut self) -> &mut PaymentTimePeriod {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:paymentTimePeriod`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica el periodo de pago de la factura
    pub fn add_payment_time_period(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut PaymentTimePeriod {
        ElementChildren::single_child_with(self, attributes)
    }
}

static NET_PAYMENT_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "netPaymentTermsType",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &["BASIC_NET", "END_OF_MONTH", "BASIC_DISCOUNT_OFFERED"],
        min_length: Some(1),
        max_length: Some(22),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo para especificar las condiciones de pago",
}];

static NET_PAYMENT_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:paymentTimePeriod",
    min_occurs: 0,
    max_occurs: Some(1),
    choice: None,
    element: &PAYMENT_TIME_PERIOD_SPEC,
}];

static NET_PAYMENT_SPEC: ElementSpec = ElementSpec {
    name: "detallista:netPayment",
    namespace: NAMESPACE,
    rust_type: "NetPayment",
    documentation: "Nodo opcional que especifica las condiciones de pago",
    attributes: &NET_PAYMENT_ATTRIBUTES,
    children: &NET_PAYMENT_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<NetPayment>,
};

define_element! {
    /// Nodo `detallista:discountPayment` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica los descuentos por pago
    ///
    /// Se usa dentro de: [`PaymentTerms`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `discountType` | requerido | `xs:NMTOKEN`; longitud de 1 a 28; valores: `ALLOWANCE_BY_PAYMENT_ON_TIME`, `SANCTION` | Atributo para especificar el calificador de porcentajes |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:percentage` | requerido | [`Percentage`] |
    pub struct DiscountPayment = "detallista:discountPayment";
    order = [
        "detallista:percentage",
    ];
    spec = DISCOUNT_PAYMENT_SPEC, attributes = &DISCOUNT_PAYMENT_ATTRIBUTES, children = &DISCOUNT_PAYMENT_CHILDREN;
}

impl DiscountPayment {
    /// Nodo hijo `detallista:percentage` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el valor de los porcentajes que serán descontados o cargados si la factura no se paga dentro del término.
    pub fn percentage(&self) -> Option<&Percentage> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:percentage`, creándolo si no existe.
    pub fn percentage_mut(&mut self) -> &mut Percentage {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:percentage` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo requerido que especifica el valor de los porcentajes que serán descontados o cargados si la factura no se paga dentro del término.
    pub fn add_percentage(&mut self, value: impl Into<String>) -> &mut Percentage {
        let element = self.percentage_mut();
        element.node_mut().set_value(value);
        element
    }
}

static DISCOUNT_PAYMENT_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "discountType",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &["ALLOWANCE_BY_PAYMENT_ON_TIME", "SANCTION"],
        min_length: Some(1),
        max_length: Some(28),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo para especificar el calificador de porcentajes",
}];

static DISCOUNT_PAYMENT_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:percentage",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &PERCENTAGE_SPEC,
}];

static DISCOUNT_PAYMENT_SPEC: ElementSpec = ElementSpec {
    name: "detallista:discountPayment",
    namespace: NAMESPACE,
    rust_type: "DiscountPayment",
    documentation: "Nodo opcional que especifica los descuentos por pago",
    attributes: &DISCOUNT_PAYMENT_ATTRIBUTES,
    children: &DISCOUNT_PAYMENT_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DiscountPayment>,
};

define_element! {
    /// Nodo `detallista:specialServicesType` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica el tipo de descuento o cargo. Este atributo sólo se utiliza si el comprador conoce los descuentos
    ///
    /// Se usa dentro de: [`AllowanceCharge`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:NMTOKEN`; longitud de 1 a 3; 31 valores posibles); establécelo con `set_value`.
    pub struct SpecialServicesType = "detallista:specialServicesType";
    spec = SPECIAL_SERVICES_TYPE_SPEC, attributes = &[], children = &[];
}

static SPECIAL_SERVICES_TYPE_SPEC: ElementSpec = ElementSpec {
    name: "detallista:specialServicesType",
    namespace: NAMESPACE,
    rust_type: "SpecialServicesType",
    documentation: "Nodo opcional que especifica el tipo de descuento o cargo. Este atributo sólo se utiliza si el comprador conoce los descuentos",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &[
            "AA", "AJ", "ADO", "ADT", "ADS", "ABZ", "DA", "EAA", "EAB", "PI", "TAE", "SAB", "RAA",
            "PAD", "FG", "FA", "TD", "TS", "TX", "TZ", "ZZZ", "VAB", "UM", "DI", "CAC", "COD",
            "EAB", "FC", "FI", "HD", "QD",
        ],
        min_length: Some(1),
        max_length: Some(3),
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<SpecialServicesType>,
};

define_element! {
    /// Nodo `detallista:monetaryAmountOrPercentage` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la cantidad monetaria o porcentaje del descuento
    ///
    /// Se usa dentro de: [`AllowanceCharge`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:rate` | opcional | [`Rate`] |
    pub struct MonetaryAmountOrPercentage = "detallista:monetaryAmountOrPercentage";
    order = [
        "detallista:rate",
    ];
    spec = MONETARY_AMOUNT_OR_PERCENTAGE_SPEC, attributes = &[], children = &MONETARY_AMOUNT_OR_PERCENTAGE_CHILDREN;
}

impl MonetaryAmountOrPercentage {
    /// Nodo hijo `detallista:rate` (opcional), si existe.
    ///
    /// Nodo opcional que especifica la tarifa
    pub fn rate(&self) -> Option<&Rate> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:rate`, creándolo si no existe.
    pub fn rate_mut(&mut self) -> &mut Rate {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:rate`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica la tarifa
    pub fn add_rate(&mut self, attributes: impl IntoAttributes) -> &mut Rate {
        ElementChildren::single_child_with(self, attributes)
    }
}

static MONETARY_AMOUNT_OR_PERCENTAGE_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:rate",
    min_occurs: 0,
    max_occurs: Some(1),
    choice: None,
    element: &RATE_SPEC,
}];

static MONETARY_AMOUNT_OR_PERCENTAGE_SPEC: ElementSpec = ElementSpec {
    name: "detallista:monetaryAmountOrPercentage",
    namespace: NAMESPACE,
    rust_type: "MonetaryAmountOrPercentage",
    documentation: "Nodo opcional que especifica la cantidad monetaria o porcentaje del descuento",
    attributes: &[],
    children: &MONETARY_AMOUNT_OR_PERCENTAGE_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<MonetaryAmountOrPercentage>,
};

define_element! {
    /// Nodo `detallista:tradeItemIdentification` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica la identificación de cada artículo
    ///
    /// Se usa dentro de: [`LineItem`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:gtin` | requerido | [`Gtin`] |
    pub struct TradeItemIdentification = "detallista:tradeItemIdentification";
    order = [
        "detallista:gtin",
    ];
    spec = TRADE_ITEM_IDENTIFICATION_SPEC, attributes = &[], children = &TRADE_ITEM_IDENTIFICATION_CHILDREN;
}

impl TradeItemIdentification {
    /// Nodo hijo `detallista:gtin` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el código EAN del artículo solicitado
    pub fn gtin(&self) -> Option<&Gtin> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:gtin`, creándolo si no existe.
    pub fn gtin_mut(&mut self) -> &mut Gtin {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:gtin` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo requerido que especifica el código EAN del artículo solicitado
    pub fn add_gtin(&mut self, value: impl Into<String>) -> &mut Gtin {
        let element = self.gtin_mut();
        element.node_mut().set_value(value);
        element
    }
}

static TRADE_ITEM_IDENTIFICATION_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:gtin",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &GTIN_SPEC,
}];

static TRADE_ITEM_IDENTIFICATION_SPEC: ElementSpec = ElementSpec {
    name: "detallista:tradeItemIdentification",
    namespace: NAMESPACE,
    rust_type: "TradeItemIdentification",
    documentation: "Nodo requerido que especifica la identificación de cada artículo",
    attributes: &[],
    children: &TRADE_ITEM_IDENTIFICATION_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<TradeItemIdentification>,
};

define_element! {
    /// Nodo `detallista:alternateTradeItemIdentification` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica el numero de identificación adicional para el artículo.
    ///
    /// Se usa dentro de: [`LineItem`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `type` | requerido | `xs:NMTOKEN`; longitud de 1 a 35; valores: `BUYER_ASSIGNED`, `SUPPLIER_ASSIGNED`, `SERIAL_NUMBER`, `GLOBAL_TRADE_ITEM_IDENTIFICATION` | Atributo para especificar el tipo de identificación adicional, en caso de no utilizar condigo GTIN |
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`); establécelo con `set_value`.
    pub struct AlternateTradeItemIdentification = "detallista:alternateTradeItemIdentification";
    spec = ALTERNATE_TRADE_ITEM_IDENTIFICATION_SPEC, attributes = &ALTERNATE_TRADE_ITEM_IDENTIFICATION_ATTRIBUTES, children = &[];
}

static ALTERNATE_TRADE_ITEM_IDENTIFICATION_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "type",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &[
            "BUYER_ASSIGNED",
            "SUPPLIER_ASSIGNED",
            "SERIAL_NUMBER",
            "GLOBAL_TRADE_ITEM_IDENTIFICATION",
        ],
        min_length: Some(1),
        max_length: Some(35),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo para especificar el tipo de identificación adicional, en caso de no utilizar condigo GTIN",
}];

static ALTERNATE_TRADE_ITEM_IDENTIFICATION_SPEC: ElementSpec = ElementSpec {
    name: "detallista:alternateTradeItemIdentification",
    namespace: NAMESPACE,
    rust_type: "AlternateTradeItemIdentification",
    documentation: "Nodo opcional que especifica el numero de identificación adicional para el artículo.",
    attributes: &ALTERNATE_TRADE_ITEM_IDENTIFICATION_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<AlternateTradeItemIdentification>,
};

define_element! {
    /// Nodo `detallista:tradeItemDescriptionInformation` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica el inicio de la descripción del artículo
    ///
    /// Se usa dentro de: [`LineItem`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `language` | opcional | `xs:NMTOKEN`; longitud 2; valores: `ES`, `EN` | Atributo para especificar el codigo del idioma en que esta la descripción del articulo |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:longText` | requerido | [`LongText`] |
    pub struct TradeItemDescriptionInformation = "detallista:tradeItemDescriptionInformation";
    order = [
        "detallista:longText",
    ];
    spec = TRADE_ITEM_DESCRIPTION_INFORMATION_SPEC, attributes = &TRADE_ITEM_DESCRIPTION_INFORMATION_ATTRIBUTES, children = &TRADE_ITEM_DESCRIPTION_INFORMATION_CHILDREN;
}

impl TradeItemDescriptionInformation {
    /// Nodo hijo `detallista:longText` (requerido), si existe.
    ///
    /// Nodo requerido que especifica la descripción del artículo solicitado
    pub fn long_text(&self) -> Option<&LongText> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:longText`, creándolo si no existe.
    pub fn long_text_mut(&mut self) -> &mut LongText {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:longText` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo requerido que especifica la descripción del artículo solicitado
    pub fn add_long_text(&mut self, value: impl Into<String>) -> &mut LongText {
        let element = self.long_text_mut();
        element.node_mut().set_value(value);
        element
    }
}

static TRADE_ITEM_DESCRIPTION_INFORMATION_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "language",
    required: false,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &["ES", "EN"],
        length: Some(2),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo para especificar el codigo del idioma en que esta la descripción del articulo",
}];

static TRADE_ITEM_DESCRIPTION_INFORMATION_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:longText",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &LONG_TEXT_SPEC,
}];

static TRADE_ITEM_DESCRIPTION_INFORMATION_SPEC: ElementSpec = ElementSpec {
    name: "detallista:tradeItemDescriptionInformation",
    namespace: NAMESPACE,
    rust_type: "TradeItemDescriptionInformation",
    documentation: "Nodo opcional que especifica el inicio de la descripción del artículo",
    attributes: &TRADE_ITEM_DESCRIPTION_INFORMATION_ATTRIBUTES,
    children: &TRADE_ITEM_DESCRIPTION_INFORMATION_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<TradeItemDescriptionInformation>,
};

define_element! {
    /// Nodo `detallista:invoicedQuantity` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica la cantidad facturada del producto en la línea de articulo actual
    ///
    /// Se usa dentro de: [`LineItem`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `unitOfMeasure` | requerido | `xs:NMTOKEN` | Atributo para especificar la unidad de medida, solo si el articulo es de unidad variable |
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:decimal`); establécelo con `set_value`.
    pub struct InvoicedQuantity = "detallista:invoicedQuantity";
    spec = INVOICED_QUANTITY_SPEC, attributes = &INVOICED_QUANTITY_ATTRIBUTES, children = &[];
}

static INVOICED_QUANTITY_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "unitOfMeasure",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:NMTOKEN",
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo para especificar la unidad de medida, solo si el articulo es de unidad variable",
}];

static INVOICED_QUANTITY_SPEC: ElementSpec = ElementSpec {
    name: "detallista:invoicedQuantity",
    namespace: NAMESPACE,
    rust_type: "InvoicedQuantity",
    documentation: "Nodo requerido que especifica la cantidad facturada del producto en la línea de articulo actual",
    attributes: &INVOICED_QUANTITY_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:decimal",
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<InvoicedQuantity>,
};

define_element! {
    /// Nodo `detallista:aditionalQuantity` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la cantidad que se esta declarando como adicional
    ///
    /// Se usa dentro de: [`LineItem`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `QuantityType` | requerido | `xs:NMTOKEN`; longitud de 1 a 18; valores: `NUM_CONSUMER_UNITS`, `FREE_GOODS` | Atributo para especificar el codigo de tipo de cantidad adicional declarada |
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:decimal`); establécelo con `set_value`.
    pub struct AditionalQuantity = "detallista:aditionalQuantity";
    spec = ADITIONAL_QUANTITY_SPEC, attributes = &ADITIONAL_QUANTITY_ATTRIBUTES, children = &[];
}

static ADITIONAL_QUANTITY_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "QuantityType",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &["NUM_CONSUMER_UNITS", "FREE_GOODS"],
        min_length: Some(1),
        max_length: Some(18),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo para especificar el codigo de tipo de cantidad adicional declarada",
}];

static ADITIONAL_QUANTITY_SPEC: ElementSpec = ElementSpec {
    name: "detallista:aditionalQuantity",
    namespace: NAMESPACE,
    rust_type: "AditionalQuantity",
    documentation: "Nodo opcional que especifica la cantidad que se esta declarando como adicional",
    attributes: &ADITIONAL_QUANTITY_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:decimal",
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<AditionalQuantity>,
};

define_element! {
    /// Nodo `detallista:grossPrice` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la declaración del precio bruto
    ///
    /// Se usa dentro de: [`LineItem`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:Amount` | requerido | [`Amount`] |
    pub struct GrossPrice = "detallista:grossPrice";
    order = [
        "detallista:Amount",
    ];
    spec = GROSS_PRICE_SPEC, attributes = &[], children = &GROSS_PRICE_CHILDREN;
}

impl GrossPrice {
    /// Nodo hijo `detallista:Amount` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el precio Bruto del artículo sin incluir descuento ni cargos
    pub fn amount(&self) -> Option<&Amount> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:Amount`, creándolo si no existe.
    pub fn amount_mut(&mut self) -> &mut Amount {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:Amount` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo requerido que especifica el precio Bruto del artículo sin incluir descuento ni cargos
    pub fn add_amount(&mut self, value: impl Into<String>) -> &mut Amount {
        let element = self.amount_mut();
        element.node_mut().set_value(value);
        element
    }
}

static GROSS_PRICE_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:Amount",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &AMOUNT_SPEC,
}];

static GROSS_PRICE_SPEC: ElementSpec = ElementSpec {
    name: "detallista:grossPrice",
    namespace: NAMESPACE,
    rust_type: "GrossPrice",
    documentation: "Nodo opcional que especifica la declaración del precio bruto",
    attributes: &[],
    children: &GROSS_PRICE_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<GrossPrice>,
};

define_element! {
    /// Nodo `detallista:netPrice` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la declaración del precion neto
    ///
    /// Se usa dentro de: [`LineItem`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:Amount` | requerido | [`Amount`] |
    pub struct NetPrice = "detallista:netPrice";
    order = [
        "detallista:Amount",
    ];
    spec = NET_PRICE_SPEC, attributes = &[], children = &NET_PRICE_CHILDREN;
}

impl NetPrice {
    /// Nodo hijo `detallista:Amount` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el precio neto de cada artículo
    pub fn amount(&self) -> Option<&Amount> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:Amount`, creándolo si no existe.
    pub fn amount_mut(&mut self) -> &mut Amount {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:Amount` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo requerido que especifica el precio neto de cada artículo
    pub fn add_amount(&mut self, value: impl Into<String>) -> &mut Amount {
        let element = self.amount_mut();
        element.node_mut().set_value(value);
        element
    }
}

static NET_PRICE_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:Amount",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &AMOUNT_SPEC,
}];

static NET_PRICE_SPEC: ElementSpec = ElementSpec {
    name: "detallista:netPrice",
    namespace: NAMESPACE,
    rust_type: "NetPrice",
    documentation: "Nodo opcional que especifica la declaración del precion neto",
    attributes: &[],
    children: &NET_PRICE_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<NetPrice>,
};

define_element! {
    /// Nodo `detallista:AdditionalInformation` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la información adicional de referencia en el detalle de productos
    ///
    /// Se usa dentro de: [`LineItem`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:referenceIdentification` | opcional | [`LineItemReferenceIdentification`] |
    pub struct LineItemAdditionalInformation = "detallista:AdditionalInformation";
    order = [
        "detallista:referenceIdentification",
    ];
    spec = LINE_ITEM_ADDITIONAL_INFORMATION_SPEC, attributes = &[], children = &LINE_ITEM_ADDITIONAL_INFORMATION_CHILDREN;
}

impl LineItemAdditionalInformation {
    /// Nodo hijo `detallista:referenceIdentification` (opcional), si existe.
    ///
    /// Nodo opcional que especifica la referencia adicional de los productos
    pub fn reference_identification(&self) -> Option<&LineItemReferenceIdentification> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:referenceIdentification`, creándolo si no existe.
    pub fn reference_identification_mut(&mut self) -> &mut LineItemReferenceIdentification {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:referenceIdentification`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica la referencia adicional de los productos
    pub fn add_reference_identification(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut LineItemReferenceIdentification {
        ElementChildren::single_child_with(self, attributes)
    }
}

static LINE_ITEM_ADDITIONAL_INFORMATION_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:referenceIdentification",
    min_occurs: 0,
    max_occurs: Some(1),
    choice: None,
    element: &LINE_ITEM_REFERENCE_IDENTIFICATION_SPEC,
}];

static LINE_ITEM_ADDITIONAL_INFORMATION_SPEC: ElementSpec = ElementSpec {
    name: "detallista:AdditionalInformation",
    namespace: NAMESPACE,
    rust_type: "LineItemAdditionalInformation",
    documentation: "Nodo opcional que especifica la información adicional de referencia en el detalle de productos",
    attributes: &[],
    children: &LINE_ITEM_ADDITIONAL_INFORMATION_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<LineItemAdditionalInformation>,
};

define_element! {
    /// Nodo `detallista:Customs` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la ubicación donde se especifica el identificador de la aduana
    ///
    /// Se usa dentro de: [`LineItem`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:gln` | opcional | [`Gln`] |
    /// | `detallista:alternatePartyIdentification` | requerido | [`CustomsAlternatePartyIdentification`] |
    /// | `detallista:ReferenceDate` | requerido | [`ReferenceDate`] |
    /// | `detallista:nameAndAddress` | requerido | [`CustomsNameAndAddress`] |
    pub struct LineItemCustoms = "detallista:Customs";
    order = [
        "detallista:gln",
        "detallista:alternatePartyIdentification",
        "detallista:ReferenceDate",
        "detallista:nameAndAddress",
    ];
    spec = LINE_ITEM_CUSTOMS_SPEC, attributes = &[], children = &LINE_ITEM_CUSTOMS_CHILDREN;
}

impl LineItemCustoms {
    /// Nodo hijo `detallista:gln` (opcional), si existe.
    ///
    /// Nodo opcional que especifica el número global de localización (GLN) de la aduana
    pub fn gln(&self) -> Option<&Gln> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:gln`, creándolo si no existe.
    pub fn gln_mut(&mut self) -> &mut Gln {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:gln` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo opcional que especifica el número global de localización (GLN) de la aduana
    pub fn add_gln(&mut self, value: impl Into<String>) -> &mut Gln {
        let element = self.gln_mut();
        element.node_mut().set_value(value);
        element
    }

    /// Nodo hijo `detallista:alternatePartyIdentification` (requerido), si existe.
    ///
    /// Nodo requerido que especifica la identificación del no.
    pub fn alternate_party_identification(&self) -> Option<&CustomsAlternatePartyIdentification> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:alternatePartyIdentification`, creándolo si no existe.
    pub fn alternate_party_identification_mut(
        &mut self,
    ) -> &mut CustomsAlternatePartyIdentification {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:alternatePartyIdentification`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido que especifica la identificación del no.
    pub fn add_alternate_party_identification(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut CustomsAlternatePartyIdentification {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `detallista:ReferenceDate` (requerido), si existe.
    ///
    /// Nodo requerido que especifica la fecha del pedimento YYYYMMDD
    pub fn reference_date(&self) -> Option<&ReferenceDate> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:ReferenceDate`, creándolo si no existe.
    pub fn reference_date_mut(&mut self) -> &mut ReferenceDate {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:ReferenceDate` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo requerido que especifica la fecha del pedimento YYYYMMDD
    pub fn add_reference_date(&mut self, value: impl Into<String>) -> &mut ReferenceDate {
        let element = self.reference_date_mut();
        element.node_mut().set_value(value);
        element
    }

    /// Nodo hijo `detallista:nameAndAddress` (requerido), si existe.
    ///
    /// Nodo requerido que especifica la etiqueta padre que indica que se empezará a definir el nombre y dirección de la ubicación donde esta la aduana
    pub fn name_and_address(&self) -> Option<&CustomsNameAndAddress> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:nameAndAddress`, creándolo si no existe.
    pub fn name_and_address_mut(&mut self) -> &mut CustomsNameAndAddress {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:nameAndAddress`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido que especifica la etiqueta padre que indica que se empezará a definir el nombre y dirección de la ubicación donde esta la aduana
    pub fn add_name_and_address(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut CustomsNameAndAddress {
        ElementChildren::single_child_with(self, attributes)
    }
}

static LINE_ITEM_CUSTOMS_CHILDREN: [ChildSpec; 4] = [
    ChildSpec {
        name: "detallista:gln",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &GLN_SPEC,
    },
    ChildSpec {
        name: "detallista:alternatePartyIdentification",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &CUSTOMS_ALTERNATE_PARTY_IDENTIFICATION_SPEC,
    },
    ChildSpec {
        name: "detallista:ReferenceDate",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &REFERENCE_DATE_SPEC,
    },
    ChildSpec {
        name: "detallista:nameAndAddress",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &CUSTOMS_NAME_AND_ADDRESS_SPEC,
    },
];

static LINE_ITEM_CUSTOMS_SPEC: ElementSpec = ElementSpec {
    name: "detallista:Customs",
    namespace: NAMESPACE,
    rust_type: "LineItemCustoms",
    documentation: "Nodo opcional que especifica la ubicación donde se especifica el identificador de la aduana",
    attributes: &[],
    children: &LINE_ITEM_CUSTOMS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<LineItemCustoms>,
};

define_element! {
    /// Nodo `detallista:LogisticUnits` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la información de identificación logística
    ///
    /// Se usa dentro de: [`LineItem`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:serialShippingContainerCode` | requerido | [`SerialShippingContainerCode`] |
    pub struct LogisticUnits = "detallista:LogisticUnits";
    order = [
        "detallista:serialShippingContainerCode",
    ];
    spec = LOGISTIC_UNITS_SPEC, attributes = &[], children = &LOGISTIC_UNITS_CHILDREN;
}

impl LogisticUnits {
    /// Nodo hijo `detallista:serialShippingContainerCode` (requerido), si existe.
    ///
    /// Nodo requerido que especifica la información de Rangos de identificación de productos
    pub fn serial_shipping_container_code(&self) -> Option<&SerialShippingContainerCode> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:serialShippingContainerCode`, creándolo si no existe.
    pub fn serial_shipping_container_code_mut(&mut self) -> &mut SerialShippingContainerCode {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:serialShippingContainerCode`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido que especifica la información de Rangos de identificación de productos
    pub fn add_serial_shipping_container_code(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut SerialShippingContainerCode {
        ElementChildren::single_child_with(self, attributes)
    }
}

static LOGISTIC_UNITS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:serialShippingContainerCode",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &SERIAL_SHIPPING_CONTAINER_CODE_SPEC,
}];

static LOGISTIC_UNITS_SPEC: ElementSpec = ElementSpec {
    name: "detallista:LogisticUnits",
    namespace: NAMESPACE,
    rust_type: "LogisticUnits",
    documentation: "Nodo opcional que especifica la información de identificación logística",
    attributes: &[],
    children: &LOGISTIC_UNITS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<LogisticUnits>,
};

define_element! {
    /// Nodo `detallista:palletInformation` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la información de empaquetado
    ///
    /// Se usa dentro de: [`LineItem`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:palletQuantity` | requerido | [`PalletQuantity`] |
    /// | `detallista:description` | requerido | [`Description`] |
    /// | `detallista:transport` | requerido | [`Transport`] |
    pub struct PalletInformation = "detallista:palletInformation";
    order = [
        "detallista:palletQuantity",
        "detallista:description",
        "detallista:transport",
    ];
    spec = PALLET_INFORMATION_SPEC, attributes = &[], children = &PALLET_INFORMATION_CHILDREN;
}

impl PalletInformation {
    /// Nodo hijo `detallista:palletQuantity` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el numero de paquetes
    pub fn pallet_quantity(&self) -> Option<&PalletQuantity> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:palletQuantity`, creándolo si no existe.
    pub fn pallet_quantity_mut(&mut self) -> &mut PalletQuantity {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:palletQuantity` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo requerido que especifica el numero de paquetes
    pub fn add_pallet_quantity(&mut self, value: impl Into<String>) -> &mut PalletQuantity {
        let element = self.pallet_quantity_mut();
        element.node_mut().set_value(value);
        element
    }

    /// Nodo hijo `detallista:description` (requerido), si existe.
    ///
    /// Nodo requerido que especifica la descripción del empaquetado
    pub fn description(&self) -> Option<&Description> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:description`, creándolo si no existe.
    pub fn description_mut(&mut self) -> &mut Description {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:description`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido que especifica la descripción del empaquetado
    pub fn add_description(&mut self, attributes: impl IntoAttributes) -> &mut Description {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `detallista:transport` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el pago de transporte de embalaje
    pub fn transport(&self) -> Option<&Transport> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:transport`, creándolo si no existe.
    pub fn transport_mut(&mut self) -> &mut Transport {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:transport`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido que especifica el pago de transporte de embalaje
    pub fn add_transport(&mut self, attributes: impl IntoAttributes) -> &mut Transport {
        ElementChildren::single_child_with(self, attributes)
    }
}

static PALLET_INFORMATION_CHILDREN: [ChildSpec; 3] = [
    ChildSpec {
        name: "detallista:palletQuantity",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &PALLET_QUANTITY_SPEC,
    },
    ChildSpec {
        name: "detallista:description",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &DESCRIPTION_SPEC,
    },
    ChildSpec {
        name: "detallista:transport",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &TRANSPORT_SPEC,
    },
];

static PALLET_INFORMATION_SPEC: ElementSpec = ElementSpec {
    name: "detallista:palletInformation",
    namespace: NAMESPACE,
    rust_type: "PalletInformation",
    documentation: "Nodo opcional que especifica la información de empaquetado",
    attributes: &[],
    children: &PALLET_INFORMATION_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<PalletInformation>,
};

define_element! {
    /// Nodo `detallista:extendedAttributes` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la información adicional de lote del producto facturado
    ///
    /// Se usa dentro de: [`LineItem`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:lotNumber` | de 1 a 10 | [`LotNumber`] |
    pub struct ExtendedAttributes = "detallista:extendedAttributes";
    order = [
        "detallista:lotNumber",
    ];
    spec = EXTENDED_ATTRIBUTES_SPEC, attributes = &[], children = &EXTENDED_ATTRIBUTES_CHILDREN;
}

impl ExtendedAttributes {
    /// Agrega un nuevo nodo hijo `detallista:lotNumber` (de 1 a 10) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido que especifica el No.
    pub fn add_lot_number(&mut self, attributes: impl IntoAttributes) -> &mut LotNumber {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `detallista:lotNumber`, uno por cada conjunto de atributos.
    pub fn multi_lot_number<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_lot_number(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `detallista:lotNumber`.
    pub fn iter_lot_number(&self) -> impl Iterator<Item = &LotNumber> {
        self.node().elements::<LotNumber>()
    }
}

static EXTENDED_ATTRIBUTES_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:lotNumber",
    min_occurs: 1,
    max_occurs: Some(10),
    choice: None,
    element: &LOT_NUMBER_SPEC,
}];

static EXTENDED_ATTRIBUTES_SPEC: ElementSpec = ElementSpec {
    name: "detallista:extendedAttributes",
    namespace: NAMESPACE,
    rust_type: "ExtendedAttributes",
    documentation: "Nodo opcional que especifica la información adicional de lote del producto facturado",
    attributes: &[],
    children: &EXTENDED_ATTRIBUTES_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ExtendedAttributes>,
};

define_element! {
    /// Nodo `detallista:allowanceCharge` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la información de los cargos o descuentos globales por línea de artículo
    ///
    /// Se usa dentro de: [`LineItem`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `allowanceChargeType` | requerido | `xs:NMTOKEN`; longitud de 1 a 16; valores: `ALLOWANCE_GLOBAL`, `CHARGE_GLOBAL` | Atributo para especificar el cargo o descuento |
    /// | `settlementType` | opcional | `xs:NMTOKEN`; longitud de 1 a 29; valores: `OFF_INVOICE`, `CHARGE_TO_BE_PAID_BY_VENDOR`, `CHARGE_TO_BE_PAID_BY_CUSTOMER` | Atributo para especificar la imputación del cargo o descuento |
    /// | `sequenceNumber` | opcional | `xs:string`; longitud de 1 a 15 | Atributo para especificar la secuencia de cálculo |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:specialServicesType` | opcional | [`TotalAllowanceChargeSpecialServicesType`] |
    /// | `detallista:monetaryAmountOrPercentage` | requerido | [`LineItemMonetaryAmountOrPercentage`] |
    pub struct LineItemAllowanceCharge = "detallista:allowanceCharge";
    order = [
        "detallista:specialServicesType",
        "detallista:monetaryAmountOrPercentage",
    ];
    spec = LINE_ITEM_ALLOWANCE_CHARGE_SPEC, attributes = &LINE_ITEM_ALLOWANCE_CHARGE_ATTRIBUTES, children = &LINE_ITEM_ALLOWANCE_CHARGE_CHILDREN;
}

impl LineItemAllowanceCharge {
    /// Nodo hijo `detallista:specialServicesType` (opcional), si existe.
    ///
    /// Nodo opcional que especifica el tipo de descuento o cargo.
    pub fn special_services_type(&self) -> Option<&TotalAllowanceChargeSpecialServicesType> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:specialServicesType`, creándolo si no existe.
    pub fn special_services_type_mut(&mut self) -> &mut TotalAllowanceChargeSpecialServicesType {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:specialServicesType` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo opcional que especifica el tipo de descuento o cargo.
    pub fn add_special_services_type(
        &mut self,
        value: impl Into<String>,
    ) -> &mut TotalAllowanceChargeSpecialServicesType {
        let element = self.special_services_type_mut();
        element.node_mut().set_value(value);
        element
    }

    /// Nodo hijo `detallista:monetaryAmountOrPercentage` (requerido), si existe.
    ///
    /// Nodo requerido que especifica la cantidad monetaria o descuento por linea de articulo
    pub fn monetary_amount_or_percentage(&self) -> Option<&LineItemMonetaryAmountOrPercentage> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:monetaryAmountOrPercentage`, creándolo si no existe.
    pub fn monetary_amount_or_percentage_mut(&mut self) -> &mut LineItemMonetaryAmountOrPercentage {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:monetaryAmountOrPercentage`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido que especifica la cantidad monetaria o descuento por linea de articulo
    pub fn add_monetary_amount_or_percentage(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut LineItemMonetaryAmountOrPercentage {
        ElementChildren::single_child_with(self, attributes)
    }
}

static LINE_ITEM_ALLOWANCE_CHARGE_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "allowanceChargeType",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:NMTOKEN",
            enumeration: &["ALLOWANCE_GLOBAL", "CHARGE_GLOBAL"],
            min_length: Some(1),
            max_length: Some(16),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo para especificar el cargo o descuento",
    },
    AttributeSpec {
        name: "settlementType",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:NMTOKEN",
            enumeration: &[
                "OFF_INVOICE",
                "CHARGE_TO_BE_PAID_BY_VENDOR",
                "CHARGE_TO_BE_PAID_BY_CUSTOMER",
            ],
            min_length: Some(1),
            max_length: Some(29),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo para especificar la imputación del cargo o descuento",
    },
    AttributeSpec {
        name: "sequenceNumber",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(15),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo para especificar la secuencia de cálculo",
    },
];

static LINE_ITEM_ALLOWANCE_CHARGE_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "detallista:specialServicesType",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &TOTAL_ALLOWANCE_CHARGE_SPECIAL_SERVICES_TYPE_SPEC,
    },
    ChildSpec {
        name: "detallista:monetaryAmountOrPercentage",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &LINE_ITEM_MONETARY_AMOUNT_OR_PERCENTAGE_SPEC,
    },
];

static LINE_ITEM_ALLOWANCE_CHARGE_SPEC: ElementSpec = ElementSpec {
    name: "detallista:allowanceCharge",
    namespace: NAMESPACE,
    rust_type: "LineItemAllowanceCharge",
    documentation: "Nodo opcional que especifica la información de los cargos o descuentos globales por línea de artículo",
    attributes: &LINE_ITEM_ALLOWANCE_CHARGE_ATTRIBUTES,
    children: &LINE_ITEM_ALLOWANCE_CHARGE_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<LineItemAllowanceCharge>,
};

define_element! {
    /// Nodo `detallista:tradeItemTaxInformation` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica los impuestos por cada línea de artículo
    ///
    /// Se usa dentro de: [`LineItem`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:taxTypeDescription` | requerido | [`TaxTypeDescription`] |
    /// | `detallista:referenceNumber` | opcional | [`ReferenceNumber`] |
    /// | `detallista:tradeItemTaxAmount` | opcional | [`TradeItemTaxAmount`] |
    /// | `detallista:taxCategory` | opcional | [`TaxCategory`] |
    pub struct TradeItemTaxInformation = "detallista:tradeItemTaxInformation";
    order = [
        "detallista:taxTypeDescription",
        "detallista:referenceNumber",
        "detallista:tradeItemTaxAmount",
        "detallista:taxCategory",
    ];
    spec = TRADE_ITEM_TAX_INFORMATION_SPEC, attributes = &[], children = &TRADE_ITEM_TAX_INFORMATION_CHILDREN;
}

impl TradeItemTaxInformation {
    /// Nodo hijo `detallista:taxTypeDescription` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el tipo de arancel, impuesto o cuota.
    pub fn tax_type_description(&self) -> Option<&TaxTypeDescription> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:taxTypeDescription`, creándolo si no existe.
    pub fn tax_type_description_mut(&mut self) -> &mut TaxTypeDescription {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:taxTypeDescription` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo requerido que especifica el tipo de arancel, impuesto o cuota.
    pub fn add_tax_type_description(
        &mut self,
        value: impl Into<String>,
    ) -> &mut TaxTypeDescription {
        let element = self.tax_type_description_mut();
        element.node_mut().set_value(value);
        element
    }

    /// Nodo hijo `detallista:referenceNumber` (opcional), si existe.
    ///
    /// Nodo opcional que especifica el numero de identificación del impuesto.
    pub fn reference_number(&self) -> Option<&ReferenceNumber> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:referenceNumber`, creándolo si no existe.
    pub fn reference_number_mut(&mut self) -> &mut ReferenceNumber {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:referenceNumber` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo opcional que especifica el numero de identificación del impuesto.
    pub fn add_reference_number(&mut self, value: impl Into<String>) -> &mut ReferenceNumber {
        let element = self.reference_number_mut();
        element.node_mut().set_value(value);
        element
    }

    /// Nodo hijo `detallista:tradeItemTaxAmount` (opcional), si existe.
    ///
    /// Nodo opcional que especifica el importe o porcentaje del descuento
    pub fn trade_item_tax_amount(&self) -> Option<&TradeItemTaxAmount> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:tradeItemTaxAmount`, creándolo si no existe.
    pub fn trade_item_tax_amount_mut(&mut self) -> &mut TradeItemTaxAmount {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:tradeItemTaxAmount`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica el importe o porcentaje del descuento
    pub fn add_trade_item_tax_amount(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut TradeItemTaxAmount {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `detallista:taxCategory` (opcional), si existe.
    ///
    /// Nodo opcional que especifica el identificador de impuesto retenido o transferido
    pub fn tax_category(&self) -> Option<&TaxCategory> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:taxCategory`, creándolo si no existe.
    pub fn tax_category_mut(&mut self) -> &mut TaxCategory {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:taxCategory` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo opcional que especifica el identificador de impuesto retenido o transferido
    pub fn add_tax_category(&mut self, value: impl Into<String>) -> &mut TaxCategory {
        let element = self.tax_category_mut();
        element.node_mut().set_value(value);
        element
    }
}

static TRADE_ITEM_TAX_INFORMATION_CHILDREN: [ChildSpec; 4] = [
    ChildSpec {
        name: "detallista:taxTypeDescription",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &TAX_TYPE_DESCRIPTION_SPEC,
    },
    ChildSpec {
        name: "detallista:referenceNumber",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &REFERENCE_NUMBER_SPEC,
    },
    ChildSpec {
        name: "detallista:tradeItemTaxAmount",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &TRADE_ITEM_TAX_AMOUNT_SPEC,
    },
    ChildSpec {
        name: "detallista:taxCategory",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &TAX_CATEGORY_SPEC,
    },
];

static TRADE_ITEM_TAX_INFORMATION_SPEC: ElementSpec = ElementSpec {
    name: "detallista:tradeItemTaxInformation",
    namespace: NAMESPACE,
    rust_type: "TradeItemTaxInformation",
    documentation: "Nodo opcional que especifica los impuestos por cada línea de artículo",
    attributes: &[],
    children: &TRADE_ITEM_TAX_INFORMATION_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<TradeItemTaxInformation>,
};

define_element! {
    /// Nodo `detallista:totalLineAmount` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica los importes monetarios por línea de articulo
    ///
    /// Se usa dentro de: [`LineItem`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:grossAmount` | opcional | [`GrossAmount`] |
    /// | `detallista:netAmount` | requerido | [`NetAmount`] |
    pub struct TotalLineAmount = "detallista:totalLineAmount";
    order = [
        "detallista:grossAmount",
        "detallista:netAmount",
    ];
    spec = TOTAL_LINE_AMOUNT_SPEC, attributes = &[], children = &TOTAL_LINE_AMOUNT_CHILDREN;
}

impl TotalLineAmount {
    /// Nodo hijo `detallista:grossAmount` (opcional), si existe.
    ///
    /// Nodo opcional que especifica el importe bruto
    pub fn gross_amount(&self) -> Option<&GrossAmount> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:grossAmount`, creándolo si no existe.
    pub fn gross_amount_mut(&mut self) -> &mut GrossAmount {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:grossAmount`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica el importe bruto
    pub fn add_gross_amount(&mut self, attributes: impl IntoAttributes) -> &mut GrossAmount {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `detallista:netAmount` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el importe neto
    pub fn net_amount(&self) -> Option<&NetAmount> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:netAmount`, creándolo si no existe.
    pub fn net_amount_mut(&mut self) -> &mut NetAmount {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:netAmount`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido que especifica el importe neto
    pub fn add_net_amount(&mut self, attributes: impl IntoAttributes) -> &mut NetAmount {
        ElementChildren::single_child_with(self, attributes)
    }
}

static TOTAL_LINE_AMOUNT_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "detallista:grossAmount",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &GROSS_AMOUNT_SPEC,
    },
    ChildSpec {
        name: "detallista:netAmount",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &NET_AMOUNT_SPEC,
    },
];

static TOTAL_LINE_AMOUNT_SPEC: ElementSpec = ElementSpec {
    name: "detallista:totalLineAmount",
    namespace: NAMESPACE,
    rust_type: "TotalLineAmount",
    documentation: "Nodo requerido que especifica los importes monetarios por línea de articulo",
    attributes: &[],
    children: &TOTAL_LINE_AMOUNT_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<TotalLineAmount>,
};

define_element! {
    /// Nodo `detallista:Amount` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica el monto
    ///
    /// Se usa dentro de: [`TotalAmount`], [`TotalAllowanceCharge`], [`GrossPrice`], [`NetPrice`], [`GrossAmount`], [`NetAmount`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:decimal`); establécelo con `set_value`.
    pub struct Amount = "detallista:Amount";
    spec = AMOUNT_SPEC, attributes = &[], children = &[];
}

static AMOUNT_SPEC: ElementSpec = ElementSpec {
    name: "detallista:Amount",
    namespace: NAMESPACE,
    rust_type: "Amount",
    documentation: "Nodo requerido que especifica el monto",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:decimal",
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<Amount>,
};

define_element! {
    /// Nodo `detallista:specialServicesType` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica el tipo de descuento o cargo. Este atributo sólo se utiliza si el comprador conoce el tipo de descuento o cargo.
    ///
    /// Se usa dentro de: [`TotalAllowanceCharge`], [`LineItemAllowanceCharge`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:NMTOKEN`; longitud de 1 a 3; valores: `AA`, `ADS`, `ADO`, `ABZ`, `DA`, `EAA`, `PI`, `TAE`, `SAB`, `RAA`, `PAD`, `FG`, `FA`, `TD`, `TS`, `TX`, `ZZZ`, `VAB`, `UM`, `DI`, `ADT`, `AJ`, `CAC`, `COD`, `EAB`, `FC`, `FI`, `HD`, `QD`); establécelo con `set_value`.
    pub struct TotalAllowanceChargeSpecialServicesType = "detallista:specialServicesType";
    spec = TOTAL_ALLOWANCE_CHARGE_SPECIAL_SERVICES_TYPE_SPEC, attributes = &[], children = &[];
}

static TOTAL_ALLOWANCE_CHARGE_SPECIAL_SERVICES_TYPE_SPEC: ElementSpec = ElementSpec {
    name: "detallista:specialServicesType",
    namespace: NAMESPACE,
    rust_type: "TotalAllowanceChargeSpecialServicesType",
    documentation: "Nodo opcional que especifica el tipo de descuento o cargo. Este atributo sólo se utiliza si el comprador conoce el tipo de descuento o cargo.",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &[
            "AA", "ADS", "ADO", "ABZ", "DA", "EAA", "PI", "TAE", "SAB", "RAA", "PAD", "FG", "FA",
            "TD", "TS", "TX", "ZZZ", "VAB", "UM", "DI", "ADT", "AJ", "CAC", "COD", "EAB", "FC",
            "FI", "HD", "QD",
        ],
        min_length: Some(1),
        max_length: Some(3),
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<TotalAllowanceChargeSpecialServicesType>,
};

define_element! {
    /// Nodo `detallista:personOrDepartmentName` (Detallista 1.0).
    ///
    /// Etiqueta que especifica el contacto de compras
    ///
    /// Se usa dentro de: [`ContactInformation`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:text` | requerido | [`PersonOrDepartmentNameText`] |
    pub struct PersonOrDepartmentName = "detallista:personOrDepartmentName";
    order = [
        "detallista:text",
    ];
    spec = PERSON_OR_DEPARTMENT_NAME_SPEC, attributes = &[], children = &PERSON_OR_DEPARTMENT_NAME_CHILDREN;
}

impl PersonOrDepartmentName {
    /// Nodo hijo `detallista:text` (requerido), si existe.
    ///
    /// Contacto de Nodo requerido que especifica el contacto de compras
    pub fn text(&self) -> Option<&PersonOrDepartmentNameText> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:text`, creándolo si no existe.
    pub fn text_mut(&mut self) -> &mut PersonOrDepartmentNameText {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:text` (creándolo si no existe) y lo devuelve.
    ///
    /// Contacto de Nodo requerido que especifica el contacto de compras
    pub fn add_text(&mut self, value: impl Into<String>) -> &mut PersonOrDepartmentNameText {
        let element = self.text_mut();
        element.node_mut().set_value(value);
        element
    }
}

static PERSON_OR_DEPARTMENT_NAME_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:text",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &PERSON_OR_DEPARTMENT_NAME_TEXT_SPEC,
}];

static PERSON_OR_DEPARTMENT_NAME_SPEC: ElementSpec = ElementSpec {
    name: "detallista:personOrDepartmentName",
    namespace: NAMESPACE,
    rust_type: "PersonOrDepartmentName",
    documentation: "Etiqueta que especifica el contacto de compras",
    attributes: &[],
    children: &PERSON_OR_DEPARTMENT_NAME_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<PersonOrDepartmentName>,
};

define_element! {
    /// Nodo `detallista:name` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la razón social de la empresa a donde se va a embarcar en caso de ser diferente al comprador, o el nombre de la bodega o centro de distribución
    ///
    /// Se usa dentro de: [`NameAndAddress`], [`InvoiceCreatorNameAndAddress`], [`CustomsNameAndAddress`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`; longitud de 1 a 35); establécelo con `set_value`.
    pub struct Name = "detallista:name";
    spec = NAME_SPEC, attributes = &[], children = &[];
}

static NAME_SPEC: ElementSpec = ElementSpec {
    name: "detallista:name",
    namespace: NAMESPACE,
    rust_type: "Name",
    documentation: "Nodo opcional que especifica la razón social de la empresa a donde se va a embarcar en caso de ser diferente al comprador, o el nombre de la bodega o centro de distribución",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        min_length: Some(1),
        max_length: Some(35),
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<Name>,
};

define_element! {
    /// Nodo `detallista:streetAddressOne` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica el domicilio a donde se embarcara la mercancía: Calle, número exterior, número interior y colonias
    ///
    /// Se usa dentro de: [`NameAndAddress`], [`InvoiceCreatorNameAndAddress`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`; longitud de 1 a 35); establécelo con `set_value`.
    pub struct StreetAddressOne = "detallista:streetAddressOne";
    spec = STREET_ADDRESS_ONE_SPEC, attributes = &[], children = &[];
}

static STREET_ADDRESS_ONE_SPEC: ElementSpec = ElementSpec {
    name: "detallista:streetAddressOne",
    namespace: NAMESPACE,
    rust_type: "StreetAddressOne",
    documentation: "Nodo opcional que especifica el domicilio a donde se embarcara la mercancía: Calle, número exterior, número interior y colonias",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        min_length: Some(1),
        max_length: Some(35),
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<StreetAddressOne>,
};

define_element! {
    /// Nodo `detallista:city` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la ciudad donde se encuentra el domicilio a donde se embarcará la mercancía
    ///
    /// Se usa dentro de: [`NameAndAddress`], [`InvoiceCreatorNameAndAddress`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`; longitud de 1 a 35); establécelo con `set_value`.
    pub struct City = "detallista:city";
    spec = CITY_SPEC, attributes = &[], children = &[];
}

static CITY_SPEC: ElementSpec = ElementSpec {
    name: "detallista:city",
    namespace: NAMESPACE,
    rust_type: "City",
    documentation: "Nodo opcional que especifica la ciudad donde se encuentra el domicilio a donde se embarcará la mercancía",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        min_length: Some(1),
        max_length: Some(35),
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<City>,
};

define_element! {
    /// Nodo `detallista:postalCode` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica el codigo postal del domicilio a donde se embarcara la mercancía
    ///
    /// Se usa dentro de: [`NameAndAddress`], [`InvoiceCreatorNameAndAddress`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`; longitud de 1 a 9); establécelo con `set_value`.
    pub struct PostalCode = "detallista:postalCode";
    spec = POSTAL_CODE_SPEC, attributes = &[], children = &[];
}

static POSTAL_CODE_SPEC: ElementSpec = ElementSpec {
    name: "detallista:postalCode",
    namespace: NAMESPACE,
    rust_type: "PostalCode",
    documentation: "Nodo opcional que especifica el codigo postal del domicilio a donde se embarcara la mercancía",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        min_length: Some(1),
        max_length: Some(9),
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<PostalCode>,
};

define_element! {
    /// Nodo `detallista:paymentTimePeriod` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica el periodo de pago de la factura
    ///
    /// Se usa dentro de: [`NetPayment`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:timePeriodDue` | requerido | [`TimePeriodDue`] |
    pub struct PaymentTimePeriod = "detallista:paymentTimePeriod";
    order = [
        "detallista:timePeriodDue",
    ];
    spec = PAYMENT_TIME_PERIOD_SPEC, attributes = &[], children = &PAYMENT_TIME_PERIOD_CHILDREN;
}

impl PaymentTimePeriod {
    /// Nodo hijo `detallista:timePeriodDue` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el tiempo de pago
    pub fn time_period_due(&self) -> Option<&TimePeriodDue> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:timePeriodDue`, creándolo si no existe.
    pub fn time_period_due_mut(&mut self) -> &mut TimePeriodDue {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:timePeriodDue`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido que especifica el tiempo de pago
    pub fn add_time_period_due(&mut self, attributes: impl IntoAttributes) -> &mut TimePeriodDue {
        ElementChildren::single_child_with(self, attributes)
    }
}

static PAYMENT_TIME_PERIOD_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:timePeriodDue",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &TIME_PERIOD_DUE_SPEC,
}];

static PAYMENT_TIME_PERIOD_SPEC: ElementSpec = ElementSpec {
    name: "detallista:paymentTimePeriod",
    namespace: NAMESPACE,
    rust_type: "PaymentTimePeriod",
    documentation: "Nodo opcional que especifica el periodo de pago de la factura",
    attributes: &[],
    children: &PAYMENT_TIME_PERIOD_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<PaymentTimePeriod>,
};

define_element! {
    /// Nodo `detallista:percentage` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica el valor de los porcentajes que serán descontados o cargados si la factura no se paga dentro del término. El porcentaje será en base al valor de la factura
    ///
    /// Se usa dentro de: [`DiscountPayment`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`; longitud de 1 a 5); establécelo con `set_value`.
    pub struct Percentage = "detallista:percentage";
    spec = PERCENTAGE_SPEC, attributes = &[], children = &[];
}

static PERCENTAGE_SPEC: ElementSpec = ElementSpec {
    name: "detallista:percentage",
    namespace: NAMESPACE,
    rust_type: "Percentage",
    documentation: "Nodo requerido que especifica el valor de los porcentajes que serán descontados o cargados si la factura no se paga dentro del término. El porcentaje será en base al valor de la factura",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        min_length: Some(1),
        max_length: Some(5),
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<Percentage>,
};

define_element! {
    /// Nodo `detallista:rate` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la tarifa
    ///
    /// Se usa dentro de: [`MonetaryAmountOrPercentage`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `base` | requerido | `xs:NMTOKEN`; longitud 13; valores: `INVOICE_VALUE` | Atributo para especificar la base del porcentaje que se aplicara |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:percentage` | requerido | [`RatePercentage`] |
    pub struct Rate = "detallista:rate";
    order = [
        "detallista:percentage",
    ];
    spec = RATE_SPEC, attributes = &RATE_ATTRIBUTES, children = &RATE_CHILDREN;
}

impl Rate {
    /// Nodo hijo `detallista:percentage` (requerido), si existe.
    ///
    /// Nodo opcional que especifica el porcentaje de descuento que se está aplicando según se ha indicado en el campo anterior a toda la factura
    pub fn percentage(&self) -> Option<&RatePercentage> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:percentage`, creándolo si no existe.
    pub fn percentage_mut(&mut self) -> &mut RatePercentage {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:percentage` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo opcional que especifica el porcentaje de descuento que se está aplicando según se ha indicado en el campo anterior a toda la factura
    pub fn add_percentage(&mut self, value: impl Into<String>) -> &mut RatePercentage {
        let element = self.percentage_mut();
        element.node_mut().set_value(value);
        element
    }
}

static RATE_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "base",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &["INVOICE_VALUE"],
        length: Some(13),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo para especificar la base del porcentaje que se aplicara",
}];

static RATE_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:percentage",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &RATE_PERCENTAGE_SPEC,
}];

static RATE_SPEC: ElementSpec = ElementSpec {
    name: "detallista:rate",
    namespace: NAMESPACE,
    rust_type: "Rate",
    documentation: "Nodo opcional que especifica la tarifa",
    attributes: &RATE_ATTRIBUTES,
    children: &RATE_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Rate>,
};

define_element! {
    /// Nodo `detallista:gtin` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica el código EAN del artículo solicitado
    ///
    /// Se usa dentro de: [`TradeItemIdentification`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`; longitud de 1 a 14); establécelo con `set_value`.
    pub struct Gtin = "detallista:gtin";
    spec = GTIN_SPEC, attributes = &[], children = &[];
}

static GTIN_SPEC: ElementSpec = ElementSpec {
    name: "detallista:gtin",
    namespace: NAMESPACE,
    rust_type: "Gtin",
    documentation: "Nodo requerido que especifica el código EAN del artículo solicitado",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        min_length: Some(1),
        max_length: Some(14),
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<Gtin>,
};

define_element! {
    /// Nodo `detallista:longText` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica la descripción del artículo solicitado
    ///
    /// Se usa dentro de: [`TradeItemDescriptionInformation`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`; longitud de 1 a 35); establécelo con `set_value`.
    pub struct LongText = "detallista:longText";
    spec = LONG_TEXT_SPEC, attributes = &[], children = &[];
}

static LONG_TEXT_SPEC: ElementSpec = ElementSpec {
    name: "detallista:longText",
    namespace: NAMESPACE,
    rust_type: "LongText",
    documentation: "Nodo requerido que especifica la descripción del artículo solicitado",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        min_length: Some(1),
        max_length: Some(35),
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<LongText>,
};

define_element! {
    /// Nodo `detallista:referenceIdentification` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la referencia adicional de los productos
    ///
    /// Se usa dentro de: [`LineItemAdditionalInformation`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `type` | requerido | `xs:NMTOKEN`; longitud 2; valores: `ON` | Atributo para especificar el tipo de referencia |
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`); establécelo con `set_value`.
    pub struct LineItemReferenceIdentification = "detallista:referenceIdentification";
    spec = LINE_ITEM_REFERENCE_IDENTIFICATION_SPEC, attributes = &LINE_ITEM_REFERENCE_IDENTIFICATION_ATTRIBUTES, children = &[];
}

static LINE_ITEM_REFERENCE_IDENTIFICATION_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "type",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &["ON"],
        length: Some(2),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo para especificar el tipo de referencia",
}];

static LINE_ITEM_REFERENCE_IDENTIFICATION_SPEC: ElementSpec = ElementSpec {
    name: "detallista:referenceIdentification",
    namespace: NAMESPACE,
    rust_type: "LineItemReferenceIdentification",
    documentation: "Nodo opcional que especifica la referencia adicional de los productos",
    attributes: &LINE_ITEM_REFERENCE_IDENTIFICATION_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<LineItemReferenceIdentification>,
};

define_element! {
    /// Nodo `detallista:alternatePartyIdentification` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica la identificación del no. pedimento a nivel detalle
    ///
    /// Se usa dentro de: [`LineItemCustoms`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `type` | requerido | `xs:NMTOKEN`; longitud 2; valores: `TN` | Atributo para especificar el codigo de identificación secundaria |
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`); establécelo con `set_value`.
    pub struct CustomsAlternatePartyIdentification = "detallista:alternatePartyIdentification";
    spec = CUSTOMS_ALTERNATE_PARTY_IDENTIFICATION_SPEC, attributes = &CUSTOMS_ALTERNATE_PARTY_IDENTIFICATION_ATTRIBUTES, children = &[];
}

static CUSTOMS_ALTERNATE_PARTY_IDENTIFICATION_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "type",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &["TN"],
        length: Some(2),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo para especificar el codigo de identificación secundaria",
}];

static CUSTOMS_ALTERNATE_PARTY_IDENTIFICATION_SPEC: ElementSpec = ElementSpec {
    name: "detallista:alternatePartyIdentification",
    namespace: NAMESPACE,
    rust_type: "CustomsAlternatePartyIdentification",
    documentation: "Nodo requerido que especifica la identificación del no. pedimento a nivel detalle",
    attributes: &CUSTOMS_ALTERNATE_PARTY_IDENTIFICATION_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<CustomsAlternatePartyIdentification>,
};

define_element! {
    /// Nodo `detallista:nameAndAddress` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica la etiqueta padre que indica que se empezará a definir el nombre y dirección de la ubicación donde esta la aduana
    ///
    /// Se usa dentro de: [`LineItemCustoms`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:name` | requerido | [`Name`] |
    pub struct CustomsNameAndAddress = "detallista:nameAndAddress";
    order = [
        "detallista:name",
    ];
    spec = CUSTOMS_NAME_AND_ADDRESS_SPEC, attributes = &[], children = &CUSTOMS_NAME_AND_ADDRESS_CHILDREN;
}

impl CustomsNameAndAddress {
    /// Nodo hijo `detallista:name` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el nombre de la Aduana
    pub fn get_name(&self) -> Option<&Name> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:name`, creándolo si no existe.
    pub fn name_mut(&mut self) -> &mut Name {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:name` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo requerido que especifica el nombre de la Aduana
    pub fn add_name(&mut self, value: impl Into<String>) -> &mut Name {
        let element = self.name_mut();
        element.node_mut().set_value(value);
        element
    }
}

static CUSTOMS_NAME_AND_ADDRESS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:name",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &NAME_SPEC,
}];

static CUSTOMS_NAME_AND_ADDRESS_SPEC: ElementSpec = ElementSpec {
    name: "detallista:nameAndAddress",
    namespace: NAMESPACE,
    rust_type: "CustomsNameAndAddress",
    documentation: "Nodo requerido que especifica la etiqueta padre que indica que se empezará a definir el nombre y dirección de la ubicación donde esta la aduana",
    attributes: &[],
    children: &CUSTOMS_NAME_AND_ADDRESS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<CustomsNameAndAddress>,
};

define_element! {
    /// Nodo `detallista:serialShippingContainerCode` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica la información de Rangos de identificación de productos
    ///
    /// Se usa dentro de: [`LogisticUnits`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `type` | requerido | `xs:NMTOKEN`; longitud de 1 a 3; valores: `BJ`, `SRV` | Atributo para especificar el codigo del numero de identidad |
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`); establécelo con `set_value`.
    pub struct SerialShippingContainerCode = "detallista:serialShippingContainerCode";
    spec = SERIAL_SHIPPING_CONTAINER_CODE_SPEC, attributes = &SERIAL_SHIPPING_CONTAINER_CODE_ATTRIBUTES, children = &[];
}

static SERIAL_SHIPPING_CONTAINER_CODE_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "type",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &["BJ", "SRV"],
        min_length: Some(1),
        max_length: Some(3),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo para especificar el codigo del numero de identidad",
}];

static SERIAL_SHIPPING_CONTAINER_CODE_SPEC: ElementSpec = ElementSpec {
    name: "detallista:serialShippingContainerCode",
    namespace: NAMESPACE,
    rust_type: "SerialShippingContainerCode",
    documentation: "Nodo requerido que especifica la información de Rangos de identificación de productos",
    attributes: &SERIAL_SHIPPING_CONTAINER_CODE_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<SerialShippingContainerCode>,
};

define_element! {
    /// Nodo `detallista:palletQuantity` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica el numero de paquetes
    ///
    /// Se usa dentro de: [`PalletInformation`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`; longitud de 1 a 15); establécelo con `set_value`.
    pub struct PalletQuantity = "detallista:palletQuantity";
    spec = PALLET_QUANTITY_SPEC, attributes = &[], children = &[];
}

static PALLET_QUANTITY_SPEC: ElementSpec = ElementSpec {
    name: "detallista:palletQuantity",
    namespace: NAMESPACE,
    rust_type: "PalletQuantity",
    documentation: "Nodo requerido que especifica el numero de paquetes",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        min_length: Some(1),
        max_length: Some(15),
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<PalletQuantity>,
};

define_element! {
    /// Nodo `detallista:description` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica la descripción del empaquetado
    ///
    /// Se usa dentro de: [`PalletInformation`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `type` | requerido | `xs:NMTOKEN`; longitud de 1 a 35; valores: `EXCHANGE_PALLETS`, `RETURN_PALLETS`, `PALLET_80x100`, `CASE`, `BOX` | Atributo para especificar el tipo de empaquetado |
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`); establécelo con `set_value`.
    pub struct Description = "detallista:description";
    spec = DESCRIPTION_SPEC, attributes = &DESCRIPTION_ATTRIBUTES, children = &[];
}

static DESCRIPTION_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "type",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &[
            "EXCHANGE_PALLETS",
            "RETURN_PALLETS",
            "PALLET_80x100",
            "CASE",
            "BOX",
        ],
        min_length: Some(1),
        max_length: Some(35),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo para especificar el tipo de empaquetado",
}];

static DESCRIPTION_SPEC: ElementSpec = ElementSpec {
    name: "detallista:description",
    namespace: NAMESPACE,
    rust_type: "Description",
    documentation: "Nodo requerido que especifica la descripción del empaquetado",
    attributes: &DESCRIPTION_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<Description>,
};

define_element! {
    /// Nodo `detallista:transport` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica el pago de transporte de embalaje
    ///
    /// Se usa dentro de: [`PalletInformation`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:methodOfPayment` | requerido | [`MethodOfPayment`] |
    pub struct Transport = "detallista:transport";
    order = [
        "detallista:methodOfPayment",
    ];
    spec = TRANSPORT_SPEC, attributes = &[], children = &TRANSPORT_CHILDREN;
}

impl Transport {
    /// Nodo hijo `detallista:methodOfPayment` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el metodo de pago
    pub fn method_of_payment(&self) -> Option<&MethodOfPayment> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:methodOfPayment`, creándolo si no existe.
    pub fn method_of_payment_mut(&mut self) -> &mut MethodOfPayment {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:methodOfPayment` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo requerido que especifica el metodo de pago
    pub fn add_method_of_payment(&mut self, value: impl Into<String>) -> &mut MethodOfPayment {
        let element = self.method_of_payment_mut();
        element.node_mut().set_value(value);
        element
    }
}

static TRANSPORT_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:methodOfPayment",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &METHOD_OF_PAYMENT_SPEC,
}];

static TRANSPORT_SPEC: ElementSpec = ElementSpec {
    name: "detallista:transport",
    namespace: NAMESPACE,
    rust_type: "Transport",
    documentation: "Nodo requerido que especifica el pago de transporte de embalaje",
    attributes: &[],
    children: &TRANSPORT_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Transport>,
};

define_element! {
    /// Nodo `detallista:lotNumber` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica el No. De lote
    ///
    /// Se usa dentro de: [`ExtendedAttributes`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `productionDate` | opcional | `xs:date` | Atributo para especificar la fecha de producción |
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`); establécelo con `set_value`.
    pub struct LotNumber = "detallista:lotNumber";
    spec = LOT_NUMBER_SPEC, attributes = &LOT_NUMBER_ATTRIBUTES, children = &[];
}

static LOT_NUMBER_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "productionDate",
    required: false,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:date",
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo para especificar la fecha de producción",
}];

static LOT_NUMBER_SPEC: ElementSpec = ElementSpec {
    name: "detallista:lotNumber",
    namespace: NAMESPACE,
    rust_type: "LotNumber",
    documentation: "Nodo requerido que especifica el No. De lote",
    attributes: &LOT_NUMBER_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<LotNumber>,
};

define_element! {
    /// Nodo `detallista:monetaryAmountOrPercentage` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica la cantidad monetaria o descuento por linea de articulo
    ///
    /// Se usa dentro de: [`LineItemAllowanceCharge`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:percentagePerUnit` | requerido | [`PercentagePerUnit`] |
    /// | `detallista:ratePerUnit` | opcional | [`RatePerUnit`] |
    pub struct LineItemMonetaryAmountOrPercentage = "detallista:monetaryAmountOrPercentage";
    order = [
        "detallista:percentagePerUnit",
        "detallista:ratePerUnit",
    ];
    spec = LINE_ITEM_MONETARY_AMOUNT_OR_PERCENTAGE_SPEC, attributes = &[], children = &LINE_ITEM_MONETARY_AMOUNT_OR_PERCENTAGE_CHILDREN;
}

impl LineItemMonetaryAmountOrPercentage {
    /// Nodo hijo `detallista:percentagePerUnit` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el porcentaje del cargo o descuento
    pub fn percentage_per_unit(&self) -> Option<&PercentagePerUnit> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:percentagePerUnit`, creándolo si no existe.
    pub fn percentage_per_unit_mut(&mut self) -> &mut PercentagePerUnit {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:percentagePerUnit` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo requerido que especifica el porcentaje del cargo o descuento
    pub fn add_percentage_per_unit(&mut self, value: impl Into<String>) -> &mut PercentagePerUnit {
        let element = self.percentage_per_unit_mut();
        element.node_mut().set_value(value);
        element
    }

    /// Nodo hijo `detallista:ratePerUnit` (opcional), si existe.
    ///
    /// Nodo opcional que especifica la Tarifa por unidad
    pub fn rate_per_unit(&self) -> Option<&RatePerUnit> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:ratePerUnit`, creándolo si no existe.
    pub fn rate_per_unit_mut(&mut self) -> &mut RatePerUnit {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `detallista:ratePerUnit`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional que especifica la Tarifa por unidad
    pub fn add_rate_per_unit(&mut self, attributes: impl IntoAttributes) -> &mut RatePerUnit {
        ElementChildren::single_child_with(self, attributes)
    }
}

static LINE_ITEM_MONETARY_AMOUNT_OR_PERCENTAGE_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "detallista:percentagePerUnit",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &PERCENTAGE_PER_UNIT_SPEC,
    },
    ChildSpec {
        name: "detallista:ratePerUnit",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &RATE_PER_UNIT_SPEC,
    },
];

static LINE_ITEM_MONETARY_AMOUNT_OR_PERCENTAGE_SPEC: ElementSpec = ElementSpec {
    name: "detallista:monetaryAmountOrPercentage",
    namespace: NAMESPACE,
    rust_type: "LineItemMonetaryAmountOrPercentage",
    documentation: "Nodo requerido que especifica la cantidad monetaria o descuento por linea de articulo",
    attributes: &[],
    children: &LINE_ITEM_MONETARY_AMOUNT_OR_PERCENTAGE_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<LineItemMonetaryAmountOrPercentage>,
};

define_element! {
    /// Nodo `detallista:taxTypeDescription` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica el tipo de arancel, impuesto o cuota.
    ///
    /// Se usa dentro de: [`TradeItemTaxInformation`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:NMTOKEN`; longitud 3; valores: `GST`, `VAT`, `LAC`, `AAA`, `ADD`, `FRE`, `LOC`, `STT`, `OTH`); establécelo con `set_value`.
    pub struct TaxTypeDescription = "detallista:taxTypeDescription";
    spec = TAX_TYPE_DESCRIPTION_SPEC, attributes = &[], children = &[];
}

static TAX_TYPE_DESCRIPTION_SPEC: ElementSpec = ElementSpec {
    name: "detallista:taxTypeDescription",
    namespace: NAMESPACE,
    rust_type: "TaxTypeDescription",
    documentation: "Nodo requerido que especifica el tipo de arancel, impuesto o cuota.",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &[
            "GST", "VAT", "LAC", "AAA", "ADD", "FRE", "LOC", "STT", "OTH",
        ],
        length: Some(3),
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<TaxTypeDescription>,
};

define_element! {
    /// Nodo `detallista:referenceNumber` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica el numero de identificación del impuesto. Numero asignado al comprador por una jurisdicción de impuesto
    ///
    /// Se usa dentro de: [`TradeItemTaxInformation`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`; longitud de 1 a 20); establécelo con `set_value`.
    pub struct ReferenceNumber = "detallista:referenceNumber";
    spec = REFERENCE_NUMBER_SPEC, attributes = &[], children = &[];
}

static REFERENCE_NUMBER_SPEC: ElementSpec = ElementSpec {
    name: "detallista:referenceNumber",
    namespace: NAMESPACE,
    rust_type: "ReferenceNumber",
    documentation: "Nodo opcional que especifica el numero de identificación del impuesto. Numero asignado al comprador por una jurisdicción de impuesto",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        min_length: Some(1),
        max_length: Some(20),
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<ReferenceNumber>,
};

define_element! {
    /// Nodo `detallista:tradeItemTaxAmount` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica el importe o porcentaje del descuento
    ///
    /// Se usa dentro de: [`TradeItemTaxInformation`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:taxPercentage` | requerido | [`TaxPercentage`] |
    /// | `detallista:taxAmount` | requerido | [`TaxAmount`] |
    pub struct TradeItemTaxAmount = "detallista:tradeItemTaxAmount";
    order = [
        "detallista:taxPercentage",
        "detallista:taxAmount",
    ];
    spec = TRADE_ITEM_TAX_AMOUNT_SPEC, attributes = &[], children = &TRADE_ITEM_TAX_AMOUNT_CHILDREN;
}

impl TradeItemTaxAmount {
    /// Nodo hijo `detallista:taxPercentage` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el porcentaje del impuesto
    pub fn tax_percentage(&self) -> Option<&TaxPercentage> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:taxPercentage`, creándolo si no existe.
    pub fn tax_percentage_mut(&mut self) -> &mut TaxPercentage {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:taxPercentage` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo requerido que especifica el porcentaje del impuesto
    pub fn add_tax_percentage(&mut self, value: impl Into<String>) -> &mut TaxPercentage {
        let element = self.tax_percentage_mut();
        element.node_mut().set_value(value);
        element
    }

    /// Nodo hijo `detallista:taxAmount` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el monto del impuesto
    pub fn tax_amount(&self) -> Option<&TaxAmount> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:taxAmount`, creándolo si no existe.
    pub fn tax_amount_mut(&mut self) -> &mut TaxAmount {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:taxAmount` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo requerido que especifica el monto del impuesto
    pub fn add_tax_amount(&mut self, value: impl Into<String>) -> &mut TaxAmount {
        let element = self.tax_amount_mut();
        element.node_mut().set_value(value);
        element
    }
}

static TRADE_ITEM_TAX_AMOUNT_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "detallista:taxPercentage",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &TAX_PERCENTAGE_SPEC,
    },
    ChildSpec {
        name: "detallista:taxAmount",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &TAX_AMOUNT_SPEC,
    },
];

static TRADE_ITEM_TAX_AMOUNT_SPEC: ElementSpec = ElementSpec {
    name: "detallista:tradeItemTaxAmount",
    namespace: NAMESPACE,
    rust_type: "TradeItemTaxAmount",
    documentation: "Nodo opcional que especifica el importe o porcentaje del descuento",
    attributes: &[],
    children: &TRADE_ITEM_TAX_AMOUNT_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<TradeItemTaxAmount>,
};

define_element! {
    /// Nodo `detallista:taxCategory` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica el identificador de impuesto retenido o transferido
    ///
    /// Se usa dentro de: [`TradeItemTaxInformation`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:NMTOKEN`; longitud de 0 a 11; valores: `TRANSFERIDO`, `RETENIDO`); establécelo con `set_value`.
    pub struct TaxCategory = "detallista:taxCategory";
    spec = TAX_CATEGORY_SPEC, attributes = &[], children = &[];
}

static TAX_CATEGORY_SPEC: ElementSpec = ElementSpec {
    name: "detallista:taxCategory",
    namespace: NAMESPACE,
    rust_type: "TaxCategory",
    documentation: "Nodo opcional que especifica el identificador de impuesto retenido o transferido",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &["TRANSFERIDO", "RETENIDO"],
        min_length: Some(0),
        max_length: Some(11),
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<TaxCategory>,
};

define_element! {
    /// Nodo `detallista:grossAmount` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica el importe bruto
    ///
    /// Se usa dentro de: [`TotalLineAmount`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:Amount` | requerido | [`Amount`] |
    pub struct GrossAmount = "detallista:grossAmount";
    order = [
        "detallista:Amount",
    ];
    spec = GROSS_AMOUNT_SPEC, attributes = &[], children = &GROSS_AMOUNT_CHILDREN;
}

impl GrossAmount {
    /// Nodo hijo `detallista:Amount` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el importe bruto de la línea de artículo
    pub fn amount(&self) -> Option<&Amount> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:Amount`, creándolo si no existe.
    pub fn amount_mut(&mut self) -> &mut Amount {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:Amount` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo requerido que especifica el importe bruto de la línea de artículo
    pub fn add_amount(&mut self, value: impl Into<String>) -> &mut Amount {
        let element = self.amount_mut();
        element.node_mut().set_value(value);
        element
    }
}

static GROSS_AMOUNT_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:Amount",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &AMOUNT_SPEC,
}];

static GROSS_AMOUNT_SPEC: ElementSpec = ElementSpec {
    name: "detallista:grossAmount",
    namespace: NAMESPACE,
    rust_type: "GrossAmount",
    documentation: "Nodo opcional que especifica el importe bruto",
    attributes: &[],
    children: &GROSS_AMOUNT_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<GrossAmount>,
};

define_element! {
    /// Nodo `detallista:netAmount` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica el importe neto
    ///
    /// Se usa dentro de: [`TotalLineAmount`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:Amount` | requerido | [`Amount`] |
    pub struct NetAmount = "detallista:netAmount";
    order = [
        "detallista:Amount",
    ];
    spec = NET_AMOUNT_SPEC, attributes = &[], children = &NET_AMOUNT_CHILDREN;
}

impl NetAmount {
    /// Nodo hijo `detallista:Amount` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el importe neto de la línea de artículo
    pub fn amount(&self) -> Option<&Amount> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:Amount`, creándolo si no existe.
    pub fn amount_mut(&mut self) -> &mut Amount {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:Amount` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo requerido que especifica el importe neto de la línea de artículo
    pub fn add_amount(&mut self, value: impl Into<String>) -> &mut Amount {
        let element = self.amount_mut();
        element.node_mut().set_value(value);
        element
    }
}

static NET_AMOUNT_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:Amount",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &AMOUNT_SPEC,
}];

static NET_AMOUNT_SPEC: ElementSpec = ElementSpec {
    name: "detallista:netAmount",
    namespace: NAMESPACE,
    rust_type: "NetAmount",
    documentation: "Nodo requerido que especifica el importe neto",
    attributes: &[],
    children: &NET_AMOUNT_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<NetAmount>,
};

define_element! {
    /// Nodo `detallista:text` (Detallista 1.0).
    ///
    /// Contacto de Nodo requerido que especifica el contacto de compras
    ///
    /// Se usa dentro de: [`PersonOrDepartmentName`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`; longitud de 1 a 35); establécelo con `set_value`.
    pub struct PersonOrDepartmentNameText = "detallista:text";
    spec = PERSON_OR_DEPARTMENT_NAME_TEXT_SPEC, attributes = &[], children = &[];
}

static PERSON_OR_DEPARTMENT_NAME_TEXT_SPEC: ElementSpec = ElementSpec {
    name: "detallista:text",
    namespace: NAMESPACE,
    rust_type: "PersonOrDepartmentNameText",
    documentation: "Contacto de Nodo requerido que especifica el contacto de compras",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        min_length: Some(1),
        max_length: Some(35),
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<PersonOrDepartmentNameText>,
};

define_element! {
    /// Nodo `detallista:timePeriodDue` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica el tiempo de pago
    ///
    /// Se usa dentro de: [`PaymentTimePeriod`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `timePeriod` | requerido | `xs:NMTOKEN`; longitud de 1 a 6; valores: `DAYS` | Atributo para especificar el tipo de periodo |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:value` | requerido | [`Value`] |
    pub struct TimePeriodDue = "detallista:timePeriodDue";
    order = [
        "detallista:value",
    ];
    spec = TIME_PERIOD_DUE_SPEC, attributes = &TIME_PERIOD_DUE_ATTRIBUTES, children = &TIME_PERIOD_DUE_CHILDREN;
}

impl TimePeriodDue {
    /// Nodo hijo `detallista:value` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el numero de periodos
    pub fn get_value(&self) -> Option<&Value> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:value`, creándolo si no existe.
    pub fn value_mut(&mut self) -> &mut Value {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:value` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo requerido que especifica el numero de periodos
    pub fn add_value(&mut self, value: impl Into<String>) -> &mut Value {
        let element = self.value_mut();
        element.node_mut().set_value(value);
        element
    }
}

static TIME_PERIOD_DUE_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "timePeriod",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &["DAYS"],
        min_length: Some(1),
        max_length: Some(6),
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo para especificar el tipo de periodo",
}];

static TIME_PERIOD_DUE_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:value",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &VALUE_SPEC,
}];

static TIME_PERIOD_DUE_SPEC: ElementSpec = ElementSpec {
    name: "detallista:timePeriodDue",
    namespace: NAMESPACE,
    rust_type: "TimePeriodDue",
    documentation: "Nodo requerido que especifica el tiempo de pago",
    attributes: &TIME_PERIOD_DUE_ATTRIBUTES,
    children: &TIME_PERIOD_DUE_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<TimePeriodDue>,
};

define_element! {
    /// Nodo `detallista:percentage` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica el porcentaje de descuento que se está aplicando según se ha indicado en el campo anterior a toda la factura
    ///
    /// Se usa dentro de: [`Rate`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:decimal`); establécelo con `set_value`.
    pub struct RatePercentage = "detallista:percentage";
    spec = RATE_PERCENTAGE_SPEC, attributes = &[], children = &[];
}

static RATE_PERCENTAGE_SPEC: ElementSpec = ElementSpec {
    name: "detallista:percentage",
    namespace: NAMESPACE,
    rust_type: "RatePercentage",
    documentation: "Nodo opcional que especifica el porcentaje de descuento que se está aplicando según se ha indicado en el campo anterior a toda la factura",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:decimal",
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<RatePercentage>,
};

define_element! {
    /// Nodo `detallista:methodOfPayment` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica el metodo de pago
    ///
    /// Se usa dentro de: [`Transport`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:NMTOKEN`; longitud de 1 a 17; valores: `PREPAID_BY_SELLER`, `PAID_BY_BUYER`); establécelo con `set_value`.
    pub struct MethodOfPayment = "detallista:methodOfPayment";
    spec = METHOD_OF_PAYMENT_SPEC, attributes = &[], children = &[];
}

static METHOD_OF_PAYMENT_SPEC: ElementSpec = ElementSpec {
    name: "detallista:methodOfPayment",
    namespace: NAMESPACE,
    rust_type: "MethodOfPayment",
    documentation: "Nodo requerido que especifica el metodo de pago",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:NMTOKEN",
        enumeration: &["PREPAID_BY_SELLER", "PAID_BY_BUYER"],
        min_length: Some(1),
        max_length: Some(17),
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<MethodOfPayment>,
};

define_element! {
    /// Nodo `detallista:percentagePerUnit` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica el porcentaje del cargo o descuento
    ///
    /// Se usa dentro de: [`LineItemMonetaryAmountOrPercentage`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`; longitud de 1 a 5); establécelo con `set_value`.
    pub struct PercentagePerUnit = "detallista:percentagePerUnit";
    spec = PERCENTAGE_PER_UNIT_SPEC, attributes = &[], children = &[];
}

static PERCENTAGE_PER_UNIT_SPEC: ElementSpec = ElementSpec {
    name: "detallista:percentagePerUnit",
    namespace: NAMESPACE,
    rust_type: "PercentagePerUnit",
    documentation: "Nodo requerido que especifica el porcentaje del cargo o descuento",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        min_length: Some(1),
        max_length: Some(5),
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<PercentagePerUnit>,
};

define_element! {
    /// Nodo `detallista:ratePerUnit` (Detallista 1.0).
    ///
    /// Nodo opcional que especifica la Tarifa por unidad
    ///
    /// Se usa dentro de: [`LineItemMonetaryAmountOrPercentage`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `detallista:amountPerUnit` | requerido | [`AmountPerUnit`] |
    pub struct RatePerUnit = "detallista:ratePerUnit";
    order = [
        "detallista:amountPerUnit",
    ];
    spec = RATE_PER_UNIT_SPEC, attributes = &[], children = &RATE_PER_UNIT_CHILDREN;
}

impl RatePerUnit {
    /// Nodo hijo `detallista:amountPerUnit` (requerido), si existe.
    ///
    /// Nodo requerido que especifica el importe monetario del cargo o descuento por unidad
    pub fn amount_per_unit(&self) -> Option<&AmountPerUnit> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `detallista:amountPerUnit`, creándolo si no existe.
    pub fn amount_per_unit_mut(&mut self) -> &mut AmountPerUnit {
        ElementChildren::child_mut(self)
    }

    /// Establece el contenido de texto del nodo hijo `detallista:amountPerUnit` (creándolo si no existe) y lo devuelve.
    ///
    /// Nodo requerido que especifica el importe monetario del cargo o descuento por unidad
    pub fn add_amount_per_unit(&mut self, value: impl Into<String>) -> &mut AmountPerUnit {
        let element = self.amount_per_unit_mut();
        element.node_mut().set_value(value);
        element
    }
}

static RATE_PER_UNIT_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "detallista:amountPerUnit",
    min_occurs: 1,
    max_occurs: Some(1),
    choice: None,
    element: &AMOUNT_PER_UNIT_SPEC,
}];

static RATE_PER_UNIT_SPEC: ElementSpec = ElementSpec {
    name: "detallista:ratePerUnit",
    namespace: NAMESPACE,
    rust_type: "RatePerUnit",
    documentation: "Nodo opcional que especifica la Tarifa por unidad",
    attributes: &[],
    children: &RATE_PER_UNIT_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<RatePerUnit>,
};

define_element! {
    /// Nodo `detallista:taxPercentage` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica el porcentaje del impuesto
    ///
    /// Se usa dentro de: [`TradeItemTaxAmount`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:decimal`); establécelo con `set_value`.
    pub struct TaxPercentage = "detallista:taxPercentage";
    spec = TAX_PERCENTAGE_SPEC, attributes = &[], children = &[];
}

static TAX_PERCENTAGE_SPEC: ElementSpec = ElementSpec {
    name: "detallista:taxPercentage",
    namespace: NAMESPACE,
    rust_type: "TaxPercentage",
    documentation: "Nodo requerido que especifica el porcentaje del impuesto",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:decimal",
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<TaxPercentage>,
};

define_element! {
    /// Nodo `detallista:taxAmount` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica el monto del impuesto
    ///
    /// Se usa dentro de: [`TradeItemTaxAmount`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:decimal`); establécelo con `set_value`.
    pub struct TaxAmount = "detallista:taxAmount";
    spec = TAX_AMOUNT_SPEC, attributes = &[], children = &[];
}

static TAX_AMOUNT_SPEC: ElementSpec = ElementSpec {
    name: "detallista:taxAmount",
    namespace: NAMESPACE,
    rust_type: "TaxAmount",
    documentation: "Nodo requerido que especifica el monto del impuesto",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:decimal",
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<TaxAmount>,
};

define_element! {
    /// Nodo `detallista:value` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica el numero de periodos
    ///
    /// Se usa dentro de: [`TimePeriodDue`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`; longitud de 1 a 5); establécelo con `set_value`.
    pub struct Value = "detallista:value";
    spec = VALUE_SPEC, attributes = &[], children = &[];
}

static VALUE_SPEC: ElementSpec = ElementSpec {
    name: "detallista:value",
    namespace: NAMESPACE,
    rust_type: "Value",
    documentation: "Nodo requerido que especifica el numero de periodos",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        min_length: Some(1),
        max_length: Some(5),
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<Value>,
};

define_element! {
    /// Nodo `detallista:amountPerUnit` (Detallista 1.0).
    ///
    /// Nodo requerido que especifica el importe monetario del cargo o descuento por unidad
    ///
    /// Se usa dentro de: [`RatePerUnit`].
    ///
    /// # Contenido
    ///
    /// El nodo tiene contenido de texto (`xs:string`; longitud de 1 a 5); establécelo con `set_value`.
    pub struct AmountPerUnit = "detallista:amountPerUnit";
    spec = AMOUNT_PER_UNIT_SPEC, attributes = &[], children = &[];
}

static AMOUNT_PER_UNIT_SPEC: ElementSpec = ElementSpec {
    name: "detallista:amountPerUnit",
    namespace: NAMESPACE,
    rust_type: "AmountPerUnit",
    documentation: "Nodo requerido que especifica el importe monetario del cargo o descuento por unidad",
    attributes: &[],
    children: &[],
    choices: &[],
    any_children: false,
    text: Some(ValueSpec {
        base: "xs:string",
        min_length: Some(1),
        max_length: Some(5),
        ..ValueSpec::DEFAULT
    }),
    create: crate::elements::new_node::<AmountPerUnit>,
};
