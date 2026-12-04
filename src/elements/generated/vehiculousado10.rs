// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Vehículo Usado 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/vehiculousado/vehiculousado.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/vehiculousado` |
//! | Prefijo | `vehiculousado` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/vehiculousado/vehiculousado.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`VehiculoUsado`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Vehículo Usado 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/vehiculousado";
/// Prefijo canónico del SAT para Vehículo Usado 1.0.
pub const PREFIX: &str = "vehiculousado";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/sitio_internet/cfd/vehiculousado/vehiculousado.xsd";

/// Metadatos del esquema de Vehículo Usado 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "vehiculousado10",
    title: "Vehículo Usado 1.0",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&VEHICULO_USADO_SPEC],
};

define_element! {
    /// Nodo `vehiculousado:VehiculoUsado` (Vehículo Usado 1.0).
    ///
    /// Complemento opcional que permite incorporar información a los contribuyentes que enajenen vehículos nuevos a personas físicas que no tributen en los términos de las Secciones I y II del Capítulo II del Título IV de la ley del ISR, y que reciban en contraprestación como resultados de esa enajenación un vehículo usado y dinero
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:vehiculousado="http://www.sat.gob.mx/vehiculousado"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/vehiculousado http://www.sat.gob.mx/sitio_internet/cfd/vehiculousado/vehiculousado.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:string` | Atributo requerido para expresar la versión del complemento |
    /// | `montoAdquisicion` | requerido | `vehiculousado:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el monto de adquisición del vehículo usado según factura original, primera venta |
    /// | `montoEnajenacion` | requerido | `vehiculousado:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el monto de enajenación del vehículo usado |
    /// | `claveVehicular` | requerido | `xs:string`; longitud de 1 a 7 | Atributo requerido para expresar la clave vehicular del vehículo usado |
    /// | `marca` | requerido | `xs:string`; longitud de 1 a 50 | Atributo requerido para expresar la marca del vehículo usado |
    /// | `tipo` | requerido | `xs:string`; longitud de 1 a 50 | Atributo requerido para expresar el tipo del vehículo usado |
    /// | `modelo` | requerido | `xs:string`; patrón `[0-9]{4}` | Atributo requerido para expresar el año modelo del vehículo usado |
    /// | `numeroMotor` | opcional | `xs:string`; longitud de 1 a 17 | Atributo opcional para expresar el número de motor del vehículo usado (en caso de contar con dicho número se deberá ingresar) |
    /// | `numeroSerie` | opcional | `xs:string`; longitud de 1 a 17 | Atributo opcional para expresar el número de serie de la carrocería del vehículo usado (en caso de contar con dicho número se deberá ingresar) |
    /// | `NIV` | opcional | `xs:string`; longitud de 1 a 17 | Atributo opcional para expresar el número de identificación vehicular del vehículo usado (Cuando exista el NIV deberá incluirse este invariablemente) |
    /// | `valor` | requerido | `vehiculousado:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el valor del vehículo, establecido en la Guía EBC o Libro Azul (Guía de Información a Comerciantes de Automóviles y Camiones y Aseguradores de la República Mexicana) vigente, emitida por la Asociación Nacional de Comerciantes en Automóviles y Camiones nuevos y usados A.C. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `vehiculousado:InformacionAduanera` | 0 o más | [`InformacionAduanera`] |
    pub struct VehiculoUsado = "vehiculousado:VehiculoUsado";
    order = [
        "vehiculousado:InformacionAduanera",
    ];
    fixed = [
        ("xmlns:vehiculousado", "http://www.sat.gob.mx/vehiculousado"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/vehiculousado http://www.sat.gob.mx/sitio_internet/cfd/vehiculousado/vehiculousado.xsd"),
        ("Version", "1.0"),
    ];
    spec = VEHICULO_USADO_SPEC, attributes = &VEHICULO_USADO_ATTRIBUTES, children = &VEHICULO_USADO_CHILDREN;
}

impl VehiculoUsado {
    /// Agrega un nuevo nodo hijo `vehiculousado:InformacionAduanera` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para introducir la información aduanera aplicable cuando se trate de ventas de primera mano de mercancías importadas.
    pub fn add_informacion_aduanera(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut InformacionAduanera {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `vehiculousado:InformacionAduanera`, uno por cada conjunto de atributos.
    pub fn multi_informacion_aduanera<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_informacion_aduanera(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `vehiculousado:InformacionAduanera`.
    pub fn iter_informacion_aduanera(&self) -> impl Iterator<Item = &InformacionAduanera> {
        self.node().elements::<InformacionAduanera>()
    }
}

static VEHICULO_USADO_ATTRIBUTES: [AttributeSpec; 11] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("1.0"),
        default: None,
        value: ValueSpec {
            base: "xs:string",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la versión del complemento",
    },
    AttributeSpec {
        name: "montoAdquisicion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("vehiculousado:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el monto de adquisición del vehículo usado según factura original, primera venta",
    },
    AttributeSpec {
        name: "montoEnajenacion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("vehiculousado:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el monto de enajenación del vehículo usado",
    },
    AttributeSpec {
        name: "claveVehicular",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(7),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave vehicular del vehículo usado",
    },
    AttributeSpec {
        name: "marca",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(50),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la marca del vehículo usado",
    },
    AttributeSpec {
        name: "tipo",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(50),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el tipo del vehículo usado",
    },
    AttributeSpec {
        name: "modelo",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[0-9]{4}"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el año modelo del vehículo usado",
    },
    AttributeSpec {
        name: "numeroMotor",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(17),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el número de motor del vehículo usado (en caso de contar con dicho número se deberá ingresar)",
    },
    AttributeSpec {
        name: "numeroSerie",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(17),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el número de serie de la carrocería del vehículo usado (en caso de contar con dicho número se deberá ingresar)",
    },
    AttributeSpec {
        name: "NIV",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(17),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el número de identificación vehicular del vehículo usado (Cuando exista el NIV deberá incluirse este invariablemente)",
    },
    AttributeSpec {
        name: "valor",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("vehiculousado:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el valor del vehículo, establecido en la Guía EBC o Libro Azul (Guía de Información a Comerciantes de Automóviles y Camiones y Aseguradores de la República Mexicana) vigente, emitida por la Asociación Nacional de Comerciantes en Automóviles y Camiones nuevos y usados A.C.",
    },
];

static VEHICULO_USADO_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "vehiculousado:InformacionAduanera",
    min_occurs: 0,
    max_occurs: None,
    choice: None,
    element: &INFORMACION_ADUANERA_SPEC,
}];

static VEHICULO_USADO_SPEC: ElementSpec = ElementSpec {
    name: "vehiculousado:VehiculoUsado",
    namespace: NAMESPACE,
    rust_type: "VehiculoUsado",
    documentation: "Complemento opcional que permite incorporar información a los contribuyentes que enajenen vehículos nuevos a personas físicas que no tributen en los términos de las Secciones I y II del Capítulo II del Título IV de la ley del ISR, y que reciban en contraprestación como resultados de esa enajenación un vehículo usado y dinero",
    attributes: &VEHICULO_USADO_ATTRIBUTES,
    children: &VEHICULO_USADO_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<VehiculoUsado>,
};

define_element! {
    /// Nodo `vehiculousado:InformacionAduanera` (Vehículo Usado 1.0).
    ///
    /// Nodo opcional para introducir la información aduanera aplicable cuando se trate de ventas de primera mano de mercancías importadas.
    ///
    /// Se usa dentro de: [`VehiculoUsado`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `numero` | requerido | `xs:string`; longitud mínima 1 | Atributo requerido para expresar el número del documento aduanero que ampara la importación del bien. |
    /// | `fecha` | requerido | `xs:date` | Atributo requerido para expresar la fecha de expedición del documento aduanero que ampara la importación del bien. |
    /// | `aduana` | opcional | `xs:string`; longitud mínima 1 | Atributo opcional para precisar la aduana por la que se efectuó la importación del bien. |
    pub struct InformacionAduanera = "vehiculousado:InformacionAduanera";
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
    name: "vehiculousado:InformacionAduanera",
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
