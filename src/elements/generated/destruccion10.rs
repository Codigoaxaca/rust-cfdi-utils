// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Certificado de Destrucción 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/certificadodestruccion/certificadodedestruccion.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/certificadodestruccion` |
//! | Prefijo | `destruccion` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/certificadodestruccion/certificadodedestruccion.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`Certificadodedestruccion`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Certificado de Destrucción 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/certificadodestruccion";
/// Prefijo canónico del SAT para Certificado de Destrucción 1.0.
pub const PREFIX: &str = "destruccion";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/sitio_internet/cfd/certificadodestruccion/certificadodedestruccion.xsd";

/// Metadatos del esquema de Certificado de Destrucción 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "destruccion10",
    title: "Certificado de Destrucción 1.0",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&CERTIFICADODEDESTRUCCION_SPEC],
};

define_element! {
    /// Nodo `destruccion:certificadodedestruccion` (Certificado de Destrucción 1.0).
    ///
    /// Complemento para incorporar la información que integra el certificado de destrucción de vehículos destruidos por los centros de destrucción autorizados por el SAT.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:destruccion="http://www.sat.gob.mx/certificadodestruccion"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/certificadodestruccion http://www.sat.gob.mx/sitio_internet/cfd/certificadodestruccion/certificadodedestruccion.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:string` | Atributo requerido que indica la versión del complemento. |
    /// | `Serie` | requerido | `destruccion:c_TipoSerie` (`xs:string`); valores: `SERIE A`, `SERIE B`, `SERIE C`, `SERIE D`, `SERIE E` | Atributo requerido para expresar la serie de acuerdo al catálogo. |
    /// | `NumFolDesVeh` | requerido | `xs:string`; longitud de 1 a 20 | Atributo requerido que expresa el número de folio para la destrucción del vehículo emitido por el Servicio de Administración Tributaria. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `destruccion:VehiculoDestruido` | requerido | [`VehiculoDestruido`] |
    /// | `destruccion:InformacionAduanera` | opcional | [`InformacionAduanera`] |
    pub struct Certificadodedestruccion = "destruccion:certificadodedestruccion";
    order = [
        "destruccion:VehiculoDestruido",
        "destruccion:InformacionAduanera",
    ];
    fixed = [
        ("xmlns:destruccion", "http://www.sat.gob.mx/certificadodestruccion"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/certificadodestruccion http://www.sat.gob.mx/sitio_internet/cfd/certificadodestruccion/certificadodedestruccion.xsd"),
        ("Version", "1.0"),
    ];
    spec = CERTIFICADODEDESTRUCCION_SPEC, attributes = &CERTIFICADODEDESTRUCCION_ATTRIBUTES, children = &CERTIFICADODEDESTRUCCION_CHILDREN;
}

impl Certificadodedestruccion {
    /// Nodo hijo `destruccion:VehiculoDestruido` (requerido), si existe.
    ///
    /// Nodo requerido para expresar la información del vehículo que se destruyó.
    pub fn vehiculo_destruido(&self) -> Option<&VehiculoDestruido> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `destruccion:VehiculoDestruido`, creándolo si no existe.
    pub fn vehiculo_destruido_mut(&mut self) -> &mut VehiculoDestruido {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `destruccion:VehiculoDestruido`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar la información del vehículo que se destruyó.
    pub fn add_vehiculo_destruido(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut VehiculoDestruido {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `destruccion:InformacionAduanera` (opcional), si existe.
    ///
    /// Nodo opcional para expresar la información aduanera aplicable cuando se trate de un vehículo importado que se destruyó.
    pub fn informacion_aduanera(&self) -> Option<&InformacionAduanera> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `destruccion:InformacionAduanera`, creándolo si no existe.
    pub fn informacion_aduanera_mut(&mut self) -> &mut InformacionAduanera {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `destruccion:InformacionAduanera`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para expresar la información aduanera aplicable cuando se trate de un vehículo importado que se destruyó.
    pub fn add_informacion_aduanera(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut InformacionAduanera {
        ElementChildren::single_child_with(self, attributes)
    }
}

static CERTIFICADODEDESTRUCCION_ATTRIBUTES: [AttributeSpec; 3] = [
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
        documentation: "Atributo requerido que indica la versión del complemento.",
    },
    AttributeSpec {
        name: "Serie",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("destruccion:c_TipoSerie"),
            base: "xs:string",
            enumeration: &["SERIE A", "SERIE B", "SERIE C", "SERIE D", "SERIE E"],
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la serie de acuerdo al catálogo.",
    },
    AttributeSpec {
        name: "NumFolDesVeh",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(20),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que expresa el número de folio para la destrucción del vehículo emitido por el Servicio de Administración Tributaria.",
    },
];

static CERTIFICADODEDESTRUCCION_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "destruccion:VehiculoDestruido",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &VEHICULO_DESTRUIDO_SPEC,
    },
    ChildSpec {
        name: "destruccion:InformacionAduanera",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &INFORMACION_ADUANERA_SPEC,
    },
];

static CERTIFICADODEDESTRUCCION_SPEC: ElementSpec = ElementSpec {
    name: "destruccion:certificadodedestruccion",
    namespace: NAMESPACE,
    rust_type: "Certificadodedestruccion",
    documentation: "Complemento para incorporar la información que integra el certificado de destrucción de vehículos destruidos por los centros de destrucción autorizados por el SAT.",
    attributes: &CERTIFICADODEDESTRUCCION_ATTRIBUTES,
    children: &CERTIFICADODEDESTRUCCION_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Certificadodedestruccion>,
};

define_element! {
    /// Nodo `destruccion:VehiculoDestruido` (Certificado de Destrucción 1.0).
    ///
    /// Nodo requerido para expresar la información del vehículo que se destruyó.
    ///
    /// Se usa dentro de: [`Certificadodedestruccion`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Marca` | requerido | `xs:string`; longitud de 1 a 50 | Atributo requerido para expresar la marca del vehículo que se destruyó. |
    /// | `TipooClase` | requerido | `xs:string`; longitud de 1 a 50 | Atributo requerido para expresar el tipo o clase del vehículo que se destruyó. |
    /// | `Año` | requerido | `xs:int`; mínimo `1900` | Atributo requerido para la expresión del año del vehículo. |
    /// | `Modelo` | opcional | `xs:string` | Atributo opcional para expresar el modelo del vehículo que se destruyó. |
    /// | `NIV` | opcional | `xs:string`; longitud de 1 a 17 | Atributo opcional para expresar el número de identificación vehicular del vehículo (Cuando exista el NIV deberá incluirse este invariablemente). |
    /// | `NumSerie` | opcional | `xs:string`; longitud de 1 a 17 | Atributo opcional para expresar el número de serie de la carrocería del vehículo (en caso de contar con dicho número se deberá ingresar) |
    /// | `NumPlacas` | requerido | `xs:string`; longitud de 1 a 10 | Atributo requerido para expresar el número de placas metálicas de identificación del servicio público federal o, en su caso, del servicio público de autotransporte de pasajero urbano o suburbano. |
    /// | `NumMotor` | opcional | `xs:string`; longitud de 1 a 17 | Atributo opcional para expresar el número de motor del vehículo (en caso de contar con dicho número se deberá ingresar). |
    /// | `NumFolTarjCir` | requerido | `xs:string`; longitud de 1 a 40 | Atributo requerido para expresar el número de folio de la tarjeta de circulación. |
    pub struct VehiculoDestruido = "destruccion:VehiculoDestruido";
    spec = VEHICULO_DESTRUIDO_SPEC, attributes = &VEHICULO_DESTRUIDO_ATTRIBUTES, children = &[];
}

static VEHICULO_DESTRUIDO_ATTRIBUTES: [AttributeSpec; 9] = [
    AttributeSpec {
        name: "Marca",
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
        documentation: "Atributo requerido para expresar la marca del vehículo que se destruyó.",
    },
    AttributeSpec {
        name: "TipooClase",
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
        documentation: "Atributo requerido para expresar el tipo o clase del vehículo que se destruyó.",
    },
    AttributeSpec {
        name: "Año",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:int",
            min_inclusive: Some("1900"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la expresión del año del vehículo.",
    },
    AttributeSpec {
        name: "Modelo",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el modelo del vehículo que se destruyó.",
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
        documentation: "Atributo opcional para expresar el número de identificación vehicular del vehículo (Cuando exista el NIV deberá incluirse este invariablemente).",
    },
    AttributeSpec {
        name: "NumSerie",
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
        documentation: "Atributo opcional para expresar el número de serie de la carrocería del vehículo (en caso de contar con dicho número se deberá ingresar)",
    },
    AttributeSpec {
        name: "NumPlacas",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(10),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el número de placas metálicas de identificación del servicio público federal o, en su caso, del servicio público de autotransporte de pasajero urbano o suburbano.",
    },
    AttributeSpec {
        name: "NumMotor",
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
        documentation: "Atributo opcional para expresar el número de motor del vehículo (en caso de contar con dicho número se deberá ingresar).",
    },
    AttributeSpec {
        name: "NumFolTarjCir",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(40),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el número de folio de la tarjeta de circulación.",
    },
];

static VEHICULO_DESTRUIDO_SPEC: ElementSpec = ElementSpec {
    name: "destruccion:VehiculoDestruido",
    namespace: NAMESPACE,
    rust_type: "VehiculoDestruido",
    documentation: "Nodo requerido para expresar la información del vehículo que se destruyó.",
    attributes: &VEHICULO_DESTRUIDO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<VehiculoDestruido>,
};

define_element! {
    /// Nodo `destruccion:InformacionAduanera` (Certificado de Destrucción 1.0).
    ///
    /// Nodo opcional para expresar la información aduanera aplicable cuando se trate de un vehículo importado que se destruyó.
    ///
    /// Se usa dentro de: [`Certificadodedestruccion`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `NumPedImp` | requerido | `xs:string`; longitud de 1 a 40 | Atributo requerido para expresar el número de documento aduanero que ampara la importación del vehículo a destruir. |
    /// | `Fecha` | requerido | `xs:date` | Atributo requerido para expresar la fecha de expedición del documento aduanero que ampara la importación del vehículo a destruir. |
    /// | `Aduana` | requerido | `xs:string`; longitud mínima 1 | Atributo requerido para precisar la aduana a través de la cual se regularizó la legal estancia en el país del vehículo destruido. |
    pub struct InformacionAduanera = "destruccion:InformacionAduanera";
    spec = INFORMACION_ADUANERA_SPEC, attributes = &INFORMACION_ADUANERA_ATTRIBUTES, children = &[];
}

static INFORMACION_ADUANERA_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "NumPedImp",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(40),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el número de documento aduanero que ampara la importación del vehículo a destruir.",
    },
    AttributeSpec {
        name: "Fecha",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:date",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la fecha de expedición del documento aduanero que ampara la importación del vehículo a destruir.",
    },
    AttributeSpec {
        name: "Aduana",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para precisar la aduana a través de la cual se regularizó la legal estancia en el país del vehículo destruido.",
    },
];

static INFORMACION_ADUANERA_SPEC: ElementSpec = ElementSpec {
    name: "destruccion:InformacionAduanera",
    namespace: NAMESPACE,
    rust_type: "InformacionAduanera",
    documentation: "Nodo opcional para expresar la información aduanera aplicable cuando se trate de un vehículo importado que se destruyó.",
    attributes: &INFORMACION_ADUANERA_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<InformacionAduanera>,
};
