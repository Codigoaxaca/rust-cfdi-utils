// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Venta de Vehículos 1.1.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/ventavehiculos/ventavehiculos11.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/ventavehiculos` |
//! | Prefijo | `ventavehiculos` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/ventavehiculos/ventavehiculos11.xsd> |
//! | Uso | Complemento de concepto (`cfdi:ComplementoConcepto`) |
//! | Elemento raíz | [`VentaVehiculos`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ChoiceSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Venta de Vehículos 1.1.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/ventavehiculos";
/// Prefijo canónico del SAT para Venta de Vehículos 1.1.
pub const PREFIX: &str = "ventavehiculos";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/sitio_internet/cfd/ventavehiculos/ventavehiculos11.xsd";

/// Metadatos del esquema de Venta de Vehículos 1.1.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "ventavehiculos11",
    title: "Venta de Vehículos 1.1",
    kind: SchemaKind::ComplementoConcepto,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&VENTA_VEHICULOS_SPEC],
};

define_element! {
    /// Nodo `ventavehiculos:VentaVehiculos` (Venta de Vehículos 1.1).
    ///
    /// Complemento concepto que permite incorporar a los fabricantes, ensambladores o distribuidores autorizados de automóviles nuevos, así como aquéllos que importen automóviles para permanecer en forma definitiva en la franja fronteriza norte del país y en los Estados de Baja California, Baja California Sur y la región parcial del Estado de Sonora, a un Comprobante Fiscal Digital a través de Internet (CFDI) la clave vehicular que corresponda a la versión enajenada y el número de identificación vehicular que corresponda al vehículo enajenado.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:ventavehiculos="http://www.sat.gob.mx/ventavehiculos"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/ventavehiculos http://www.sat.gob.mx/sitio_internet/cfd/ventavehiculos/ventavehiculos11.xsd"`
    /// - `version="1.1"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `version` | requerido, fijo `1.1` | `xs:anySimpleType` | Atributo requerido con valor prefijado a 1.1 que indica la versión del estándar bajo el que se encuentra expresado el complemento. |
    /// | `ClaveVehicular` | requerido | `xs:string`; longitud mínima 1 | Atributo requerido para precisar Clave vehicular que corresponda a la versión del vehículo enajenado. |
    /// | `Niv` | requerido | `xs:string`; longitud mínima 1 | Atributo requerido para precisar el número de identificación vehicular que corresponda al vehículo enajenado. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `ventavehiculos:InformacionAduanera` | 0 o más, opción A | [`InformacionAduanera`] |
    /// | `ventavehiculos:Parte` | 0 o más, opción A | [`Parte`] |
    ///
    /// Los nodos de la opción A son excluyentes entre sí (se usan requerido de ellos).
    pub struct VentaVehiculos = "ventavehiculos:VentaVehiculos";
    order = [
        "ventavehiculos:InformacionAduanera",
        "ventavehiculos:Parte",
    ];
    fixed = [
        ("xmlns:ventavehiculos", "http://www.sat.gob.mx/ventavehiculos"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/ventavehiculos http://www.sat.gob.mx/sitio_internet/cfd/ventavehiculos/ventavehiculos11.xsd"),
        ("version", "1.1"),
    ];
    spec = VENTA_VEHICULOS_SPEC, attributes = &VENTA_VEHICULOS_ATTRIBUTES, children = &VENTA_VEHICULOS_CHILDREN;
}

impl VentaVehiculos {
    /// Agrega un nuevo nodo hijo `ventavehiculos:InformacionAduanera` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para introducir la información aduanera aplicable cuando se trate de ventas de primera mano de mercancías importadas.
    pub fn add_informacion_aduanera(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut InformacionAduanera {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `ventavehiculos:InformacionAduanera`, uno por cada conjunto de atributos.
    pub fn multi_informacion_aduanera<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_informacion_aduanera(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `ventavehiculos:InformacionAduanera`.
    pub fn iter_informacion_aduanera(&self) -> impl Iterator<Item = &InformacionAduanera> {
        self.node().elements::<InformacionAduanera>()
    }

    /// Agrega un nuevo nodo hijo `ventavehiculos:Parte` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para expresar las partes o componentes que integran la totalidad del concepto expresado en el CFDI.
    pub fn add_parte(&mut self, attributes: impl IntoAttributes) -> &mut Parte {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `ventavehiculos:Parte`, uno por cada conjunto de atributos.
    pub fn multi_parte<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_parte(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `ventavehiculos:Parte`.
    pub fn iter_parte(&self) -> impl Iterator<Item = &Parte> {
        self.node().elements::<Parte>()
    }
}

static VENTA_VEHICULOS_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "version",
        required: true,
        fixed: Some("1.1"),
        default: None,
        value: ValueSpec {
            base: "xs:anySimpleType",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido con valor prefijado a 1.1 que indica la versión del estándar bajo el que se encuentra expresado el complemento.",
    },
    AttributeSpec {
        name: "ClaveVehicular",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para precisar Clave vehicular que corresponda a la versión del vehículo enajenado.",
    },
    AttributeSpec {
        name: "Niv",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para precisar el número de identificación vehicular que corresponda al vehículo enajenado.",
    },
];

static VENTA_VEHICULOS_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "ventavehiculos:InformacionAduanera",
        min_occurs: 0,
        max_occurs: None,
        choice: Some(0),
        element: &INFORMACION_ADUANERA_SPEC,
    },
    ChildSpec {
        name: "ventavehiculos:Parte",
        min_occurs: 0,
        max_occurs: None,
        choice: Some(0),
        element: &PARTE_SPEC,
    },
];

static VENTA_VEHICULOS_SPEC: ElementSpec = ElementSpec {
    name: "ventavehiculos:VentaVehiculos",
    namespace: NAMESPACE,
    rust_type: "VentaVehiculos",
    documentation: "Complemento concepto que permite incorporar a los fabricantes, ensambladores o distribuidores autorizados de automóviles nuevos, así como aquéllos que importen automóviles para permanecer en forma definitiva en la franja fronteriza norte del país y en los Estados de Baja California, Baja California Sur y la región parcial del Estado de Sonora, a un Comprobante Fiscal Digital a través de Internet (CFDI) la clave vehicular que corresponda a la versión enajenada y el número de identificación vehicular que corresponda al vehículo enajenado.",
    attributes: &VENTA_VEHICULOS_ATTRIBUTES,
    children: &VENTA_VEHICULOS_CHILDREN,
    choices: &[ChoiceSpec {
        min_occurs: 1,
        max_occurs: Some(1),
    }],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<VentaVehiculos>,
};

define_element! {
    /// Nodo `ventavehiculos:InformacionAduanera` (Venta de Vehículos 1.1).
    ///
    /// Nodo opcional para introducir la información aduanera aplicable cuando se trate de ventas de primera mano de mercancías importadas.
    ///
    /// Se usa dentro de: [`VentaVehiculos`], [`Parte`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `numero` | requerido | `xs:string`; longitud mínima 1 | Atributo requerido para expresar el número del documento aduanero que ampara la importación del bien. |
    /// | `fecha` | requerido | `xs:date` | Atributo requerido para expresar la fecha de expedición del documento aduanero que ampara la importación del bien. |
    /// | `aduana` | opcional | `xs:string`; longitud mínima 1 | Atributo opcional para precisar la aduana por la que se efectuó la importación del bien. |
    pub struct InformacionAduanera = "ventavehiculos:InformacionAduanera";
    spec = INFORMACION_ADUANERA_SPEC, attributes = &INFORMACION_ADUANERA_ATTRIBUTES, children = &[];
}

static INFORMACION_ADUANERA_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "numero",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el número del documento aduanero que ampara la importación del bien.",
    },
    AttributeSpec {
        name: "fecha",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:date",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la fecha de expedición del documento aduanero que ampara la importación del bien.",
    },
    AttributeSpec {
        name: "aduana",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para precisar la aduana por la que se efectuó la importación del bien.",
    },
];

static INFORMACION_ADUANERA_SPEC: ElementSpec = ElementSpec {
    name: "ventavehiculos:InformacionAduanera",
    namespace: NAMESPACE,
    rust_type: "InformacionAduanera",
    documentation: "Nodo opcional para introducir la información aduanera aplicable cuando se trate de ventas de primera mano de mercancías importadas.",
    attributes: &INFORMACION_ADUANERA_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<InformacionAduanera>,
};

define_element! {
    /// Nodo `ventavehiculos:Parte` (Venta de Vehículos 1.1).
    ///
    /// Nodo opcional para expresar las partes o componentes que integran la totalidad del concepto expresado en el CFDI.
    ///
    /// Se usa dentro de: [`VentaVehiculos`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `cantidad` | requerido | `xs:decimal` | Atributo requerido para precisar la cantidad de bienes o servicios del tipo particular definido por la presente parte. |
    /// | `unidad` | opcional | `xs:string`; longitud mínima 1 | Atributo opcional para precisar la unidad de medida aplicable para la cantidad expresada en la parte. |
    /// | `noIdentificacion` | opcional | `xs:string`; longitud mínima 1 | Atributo opcional para expresar el número de serie del bien o identificador del servicio amparado por la presente parte. |
    /// | `descripcion` | requerido | `xs:string`; longitud mínima 1 | Atributo requerido para precisar la descripción del bien o servicio cubierto por la presente parte. |
    /// | `valorUnitario` | opcional | `ventavehiculos:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo opcional para precisar el valor o precio unitario del bien o servicio cubierto por la presente parte. |
    /// | `importe` | opcional | `ventavehiculos:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo opcional para precisar el importe total de los bienes o servicios de la presente parte. Debe ser equivalente al resultado de multiplicar la cantidad por el valor unitario expresado en la parte. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `ventavehiculos:InformacionAduanera` | 0 o más | [`InformacionAduanera`] |
    pub struct Parte = "ventavehiculos:Parte";
    order = [
        "ventavehiculos:InformacionAduanera",
    ];
    spec = PARTE_SPEC, attributes = &PARTE_ATTRIBUTES, children = &PARTE_CHILDREN;
}

impl Parte {
    /// Agrega un nuevo nodo hijo `ventavehiculos:InformacionAduanera` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para introducir la información aduanera aplicable cuando se trate de partes o componentes importados vendidos de primera mano.
    pub fn add_informacion_aduanera(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut InformacionAduanera {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `ventavehiculos:InformacionAduanera`, uno por cada conjunto de atributos.
    pub fn multi_informacion_aduanera<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_informacion_aduanera(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `ventavehiculos:InformacionAduanera`.
    pub fn iter_informacion_aduanera(&self) -> impl Iterator<Item = &InformacionAduanera> {
        self.node().elements::<InformacionAduanera>()
    }
}

static PARTE_ATTRIBUTES: [AttributeSpec; 6] = [
    AttributeSpec {
        name: "cantidad",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para precisar la cantidad de bienes o servicios del tipo particular definido por la presente parte.",
    },
    AttributeSpec {
        name: "unidad",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para precisar la unidad de medida aplicable para la cantidad expresada en la parte.",
    },
    AttributeSpec {
        name: "noIdentificacion",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el número de serie del bien o identificador del servicio amparado por la presente parte.",
    },
    AttributeSpec {
        name: "descripcion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para precisar la descripción del bien o servicio cubierto por la presente parte.",
    },
    AttributeSpec {
        name: "valorUnitario",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("ventavehiculos:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para precisar el valor o precio unitario del bien o servicio cubierto por la presente parte.",
    },
    AttributeSpec {
        name: "importe",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("ventavehiculos:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para precisar el importe total de los bienes o servicios de la presente parte. Debe ser equivalente al resultado de multiplicar la cantidad por el valor unitario expresado en la parte.",
    },
];

static PARTE_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "ventavehiculos:InformacionAduanera",
    min_occurs: 0,
    max_occurs: None,
    choice: None,
    element: &INFORMACION_ADUANERA_SPEC,
}];

static PARTE_SPEC: ElementSpec = ElementSpec {
    name: "ventavehiculos:Parte",
    namespace: NAMESPACE,
    rust_type: "Parte",
    documentation: "Nodo opcional para expresar las partes o componentes que integran la totalidad del concepto expresado en el CFDI.",
    attributes: &PARTE_ATTRIBUTES,
    children: &PARTE_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Parte>,
};
