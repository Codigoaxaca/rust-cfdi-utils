// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Renovación y Sustitución de Vehículos 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/renovacionysustitucionvehiculos/renovacionysustitucionvehiculos.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/renovacionysustitucionvehiculos` |
//! | Prefijo | `decreto` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/renovacionysustitucionvehiculos/renovacionysustitucionvehiculos.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`Renovacionysustitucionvehiculos`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Renovación y Sustitución de Vehículos 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/renovacionysustitucionvehiculos";
/// Prefijo canónico del SAT para Renovación y Sustitución de Vehículos 1.0.
pub const PREFIX: &str = "decreto";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str = "http://www.sat.gob.mx/sitio_internet/cfd/renovacionysustitucionvehiculos/renovacionysustitucionvehiculos.xsd";

/// Metadatos del esquema de Renovación y Sustitución de Vehículos 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "decreto10",
    title: "Renovación y Sustitución de Vehículos 1.0",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&RENOVACIONYSUSTITUCIONVEHICULOS_SPEC],
};

define_element! {
    /// Nodo `decreto:renovacionysustitucionvehiculos` (Renovación y Sustitución de Vehículos 1.0).
    ///
    /// Complemento para incorporar la información relativa a los estímulos por la renovación del parque vehicular del autotransporte y por el que se otorgan medidas para la sustitución de vehículos de autotransporte de pasaje y carga.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:decreto="http://www.sat.gob.mx/renovacionysustitucionvehiculos"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/renovacionysustitucionvehiculos http://www.sat.gob.mx/sitio_internet/cfd/renovacionysustitucionvehiculos/renovacionysustitucionvehiculos.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:string` | Atributo requerido que indica la versión del complemento. |
    /// | `TipoDeDecreto` | requerido | `decreto:c_TipoDecreto` (`xs:string`); valores: `01`, `02` | Atributo requerido que indica el Decreto de cuya aplicación se trate, de acuerdo con el catálogo “1. Tipo de Decreto”. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `decreto:DecretoRenovVehicular` | opcional | [`DecretoRenovVehicular`] |
    /// | `decreto:DecretoSustitVehicular` | opcional | [`DecretoSustitVehicular`] |
    pub struct Renovacionysustitucionvehiculos = "decreto:renovacionysustitucionvehiculos";
    order = [
        "decreto:DecretoRenovVehicular",
        "decreto:DecretoSustitVehicular",
    ];
    fixed = [
        ("xmlns:decreto", "http://www.sat.gob.mx/renovacionysustitucionvehiculos"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/renovacionysustitucionvehiculos http://www.sat.gob.mx/sitio_internet/cfd/renovacionysustitucionvehiculos/renovacionysustitucionvehiculos.xsd"),
        ("Version", "1.0"),
    ];
    spec = RENOVACIONYSUSTITUCIONVEHICULOS_SPEC, attributes = &RENOVACIONYSUSTITUCIONVEHICULOS_ATTRIBUTES, children = &RENOVACIONYSUSTITUCIONVEHICULOS_CHILDREN;
}

impl Renovacionysustitucionvehiculos {
    /// Nodo hijo `decreto:DecretoRenovVehicular` (opcional), si existe.
    ///
    /// Nodo opcional para expresar los datos aplicables al estimulo por la aplicación del Decreto por el que se fomenta la renovación del parque vehicular del autotransporte.
    pub fn decreto_renov_vehicular(&self) -> Option<&DecretoRenovVehicular> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `decreto:DecretoRenovVehicular`, creándolo si no existe.
    pub fn decreto_renov_vehicular_mut(&mut self) -> &mut DecretoRenovVehicular {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `decreto:DecretoRenovVehicular`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para expresar los datos aplicables al estimulo por la aplicación del Decreto por el que se fomenta la renovación del parque vehicular del autotransporte.
    pub fn add_decreto_renov_vehicular(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut DecretoRenovVehicular {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `decreto:DecretoSustitVehicular` (opcional), si existe.
    ///
    /// Nodo opcional para expresar los datos aplicables al estimulo por la aplicación del Decreto por el que se otorgan medidas para la sustitución de vehículos de autotransporte de pasaje y carga.
    pub fn decreto_sustit_vehicular(&self) -> Option<&DecretoSustitVehicular> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `decreto:DecretoSustitVehicular`, creándolo si no existe.
    pub fn decreto_sustit_vehicular_mut(&mut self) -> &mut DecretoSustitVehicular {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `decreto:DecretoSustitVehicular`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para expresar los datos aplicables al estimulo por la aplicación del Decreto por el que se otorgan medidas para la sustitución de vehículos de autotransporte de pasaje y carga.
    pub fn add_decreto_sustit_vehicular(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut DecretoSustitVehicular {
        ElementChildren::single_child_with(self, attributes)
    }
}

static RENOVACIONYSUSTITUCIONVEHICULOS_ATTRIBUTES: [AttributeSpec; 2] = [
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
        name: "TipoDeDecreto",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("decreto:c_TipoDecreto"),
            base: "xs:string",
            enumeration: &["01", "02"],
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que indica el Decreto de cuya aplicación se trate, de acuerdo con el catálogo “1. Tipo de Decreto”.",
    },
];

static RENOVACIONYSUSTITUCIONVEHICULOS_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "decreto:DecretoRenovVehicular",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &DECRETO_RENOV_VEHICULAR_SPEC,
    },
    ChildSpec {
        name: "decreto:DecretoSustitVehicular",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &DECRETO_SUSTIT_VEHICULAR_SPEC,
    },
];

static RENOVACIONYSUSTITUCIONVEHICULOS_SPEC: ElementSpec = ElementSpec {
    name: "decreto:renovacionysustitucionvehiculos",
    namespace: NAMESPACE,
    rust_type: "Renovacionysustitucionvehiculos",
    documentation: "Complemento para incorporar la información relativa a los estímulos por la renovación del parque vehicular del autotransporte y por el que se otorgan medidas para la sustitución de vehículos de autotransporte de pasaje y carga.",
    attributes: &RENOVACIONYSUSTITUCIONVEHICULOS_ATTRIBUTES,
    children: &RENOVACIONYSUSTITUCIONVEHICULOS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Renovacionysustitucionvehiculos>,
};

define_element! {
    /// Nodo `decreto:DecretoRenovVehicular` (Renovación y Sustitución de Vehículos 1.0).
    ///
    /// Nodo opcional para expresar los datos aplicables al estimulo por la aplicación del Decreto por el que se fomenta la renovación del parque vehicular del autotransporte.
    ///
    /// Se usa dentro de: [`Renovacionysustitucionvehiculos`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `VehEnaj` | requerido | `decreto:c_VehiculoEnajenado` (`xs:string`); valores: `01`, `02` | Atributo requerido para expresar si el vehículo que el fabricante, ensamblador o distribuidor autorizado enajena al permisionario es nuevo o seminuevo, de acuerdo con el catálogo “2. Vehículo enajenado”. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `decreto:VehiculosUsadosEnajenadoPermAlFab` | 1 o más | [`VehiculosUsadosEnajenadoPermAlFab`] |
    /// | `decreto:VehiculoNuvoSemEnajenadoFabAlPerm` | requerido | [`VehiculoNuvoSemEnajenadoFabAlPerm`] |
    pub struct DecretoRenovVehicular = "decreto:DecretoRenovVehicular";
    order = [
        "decreto:VehiculosUsadosEnajenadoPermAlFab",
        "decreto:VehiculoNuvoSemEnajenadoFabAlPerm",
    ];
    spec = DECRETO_RENOV_VEHICULAR_SPEC, attributes = &DECRETO_RENOV_VEHICULAR_ATTRIBUTES, children = &DECRETO_RENOV_VEHICULAR_CHILDREN;
}

impl DecretoRenovVehicular {
    /// Agrega un nuevo nodo hijo `decreto:VehiculosUsadosEnajenadoPermAlFab` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Datos del vehículo o vehículos usados que enajena el permisionario a cuenta del precio del vehículo nuevo o seminuevo (pueden enajenarse 1 o más vehículos, por lo que de ser 2 o más se deberán llenar tantos elementos como vehículos usados se enajenen).
    pub fn add_vehiculos_usados_enajenado_perm_al_fab(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut VehiculosUsadosEnajenadoPermAlFab {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `decreto:VehiculosUsadosEnajenadoPermAlFab`, uno por cada conjunto de atributos.
    pub fn multi_vehiculos_usados_enajenado_perm_al_fab<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_vehiculos_usados_enajenado_perm_al_fab(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `decreto:VehiculosUsadosEnajenadoPermAlFab`.
    pub fn iter_vehiculos_usados_enajenado_perm_al_fab(
        &self,
    ) -> impl Iterator<Item = &VehiculosUsadosEnajenadoPermAlFab> {
        self.node().elements::<VehiculosUsadosEnajenadoPermAlFab>()
    }

    /// Nodo hijo `decreto:VehiculoNuvoSemEnajenadoFabAlPerm` (requerido), si existe.
    ///
    /// Datos del vehículo nuevo o seminuevo que enajena el fabricante, ensamblador o distribuidor autorizado al permisionario.
    pub fn vehiculo_nuvo_sem_enajenado_fab_al_perm(
        &self,
    ) -> Option<&VehiculoNuvoSemEnajenadoFabAlPerm> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `decreto:VehiculoNuvoSemEnajenadoFabAlPerm`, creándolo si no existe.
    pub fn vehiculo_nuvo_sem_enajenado_fab_al_perm_mut(
        &mut self,
    ) -> &mut VehiculoNuvoSemEnajenadoFabAlPerm {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `decreto:VehiculoNuvoSemEnajenadoFabAlPerm`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Datos del vehículo nuevo o seminuevo que enajena el fabricante, ensamblador o distribuidor autorizado al permisionario.
    pub fn add_vehiculo_nuvo_sem_enajenado_fab_al_perm(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut VehiculoNuvoSemEnajenadoFabAlPerm {
        ElementChildren::single_child_with(self, attributes)
    }
}

static DECRETO_RENOV_VEHICULAR_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "VehEnaj",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        type_name: Some("decreto:c_VehiculoEnajenado"),
        base: "xs:string",
        enumeration: &["01", "02"],
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo requerido para expresar si el vehículo que el fabricante, ensamblador o distribuidor autorizado enajena al permisionario es nuevo o seminuevo, de acuerdo con el catálogo “2. Vehículo enajenado”.",
}];

static DECRETO_RENOV_VEHICULAR_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "decreto:VehiculosUsadosEnajenadoPermAlFab",
        min_occurs: 1,
        max_occurs: None,
        choice: None,
        element: &VEHICULOS_USADOS_ENAJENADO_PERM_AL_FAB_SPEC,
    },
    ChildSpec {
        name: "decreto:VehiculoNuvoSemEnajenadoFabAlPerm",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &VEHICULO_NUVO_SEM_ENAJENADO_FAB_AL_PERM_SPEC,
    },
];

static DECRETO_RENOV_VEHICULAR_SPEC: ElementSpec = ElementSpec {
    name: "decreto:DecretoRenovVehicular",
    namespace: NAMESPACE,
    rust_type: "DecretoRenovVehicular",
    documentation: "Nodo opcional para expresar los datos aplicables al estimulo por la aplicación del Decreto por el que se fomenta la renovación del parque vehicular del autotransporte.",
    attributes: &DECRETO_RENOV_VEHICULAR_ATTRIBUTES,
    children: &DECRETO_RENOV_VEHICULAR_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DecretoRenovVehicular>,
};

define_element! {
    /// Nodo `decreto:DecretoSustitVehicular` (Renovación y Sustitución de Vehículos 1.0).
    ///
    /// Nodo opcional para expresar los datos aplicables al estimulo por la aplicación del Decreto por el que se otorgan medidas para la sustitución de vehículos de autotransporte de pasaje y carga.
    ///
    /// Se usa dentro de: [`Renovacionysustitucionvehiculos`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `VehEnaj` | requerido | `decreto:c_VehiculoEnajenado` (`xs:string`); valores: `01`, `02` | Atributo requerido para expresar si el vehículo que el fabricante, ensamblador o distribuidor autorizado enajena al permisionario es nuevo o seminuevo, de acuerdo con el catálogo “2. Vehículo enajenado”. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `decreto:VehiculoUsadoEnajenadoPermAlFab` | requerido | [`VehiculoUsadoEnajenadoPermAlFab`] |
    /// | `decreto:VehiculoNuvoSemEnajenadoFabAlPerm` | requerido | [`VehiculoNuvoSemEnajenadoFabAlPerm`] |
    pub struct DecretoSustitVehicular = "decreto:DecretoSustitVehicular";
    order = [
        "decreto:VehiculoUsadoEnajenadoPermAlFab",
        "decreto:VehiculoNuvoSemEnajenadoFabAlPerm",
    ];
    spec = DECRETO_SUSTIT_VEHICULAR_SPEC, attributes = &DECRETO_SUSTIT_VEHICULAR_ATTRIBUTES, children = &DECRETO_SUSTIT_VEHICULAR_CHILDREN;
}

impl DecretoSustitVehicular {
    /// Nodo hijo `decreto:VehiculoUsadoEnajenadoPermAlFab` (requerido), si existe.
    ///
    /// Datos del vehículo usado que enajena el permisionario a cuenta del precio del vehículo nuevo o seminuevo.
    pub fn vehiculo_usado_enajenado_perm_al_fab(&self) -> Option<&VehiculoUsadoEnajenadoPermAlFab> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `decreto:VehiculoUsadoEnajenadoPermAlFab`, creándolo si no existe.
    pub fn vehiculo_usado_enajenado_perm_al_fab_mut(
        &mut self,
    ) -> &mut VehiculoUsadoEnajenadoPermAlFab {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `decreto:VehiculoUsadoEnajenadoPermAlFab`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Datos del vehículo usado que enajena el permisionario a cuenta del precio del vehículo nuevo o seminuevo.
    pub fn add_vehiculo_usado_enajenado_perm_al_fab(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut VehiculoUsadoEnajenadoPermAlFab {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `decreto:VehiculoNuvoSemEnajenadoFabAlPerm` (requerido), si existe.
    ///
    /// Datos del vehículo nuevo o seminuevo que enajena el fabricante, ensamblador o distribuidor autorizado al permisionario.
    pub fn vehiculo_nuvo_sem_enajenado_fab_al_perm(
        &self,
    ) -> Option<&VehiculoNuvoSemEnajenadoFabAlPerm> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `decreto:VehiculoNuvoSemEnajenadoFabAlPerm`, creándolo si no existe.
    pub fn vehiculo_nuvo_sem_enajenado_fab_al_perm_mut(
        &mut self,
    ) -> &mut VehiculoNuvoSemEnajenadoFabAlPerm {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `decreto:VehiculoNuvoSemEnajenadoFabAlPerm`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Datos del vehículo nuevo o seminuevo que enajena el fabricante, ensamblador o distribuidor autorizado al permisionario.
    pub fn add_vehiculo_nuvo_sem_enajenado_fab_al_perm(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut VehiculoNuvoSemEnajenadoFabAlPerm {
        ElementChildren::single_child_with(self, attributes)
    }
}

static DECRETO_SUSTIT_VEHICULAR_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "VehEnaj",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        type_name: Some("decreto:c_VehiculoEnajenado"),
        base: "xs:string",
        enumeration: &["01", "02"],
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo requerido para expresar si el vehículo que el fabricante, ensamblador o distribuidor autorizado enajena al permisionario es nuevo o seminuevo, de acuerdo con el catálogo “2. Vehículo enajenado”.",
}];

static DECRETO_SUSTIT_VEHICULAR_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "decreto:VehiculoUsadoEnajenadoPermAlFab",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &VEHICULO_USADO_ENAJENADO_PERM_AL_FAB_SPEC,
    },
    ChildSpec {
        name: "decreto:VehiculoNuvoSemEnajenadoFabAlPerm",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &VEHICULO_NUVO_SEM_ENAJENADO_FAB_AL_PERM_SPEC,
    },
];

static DECRETO_SUSTIT_VEHICULAR_SPEC: ElementSpec = ElementSpec {
    name: "decreto:DecretoSustitVehicular",
    namespace: NAMESPACE,
    rust_type: "DecretoSustitVehicular",
    documentation: "Nodo opcional para expresar los datos aplicables al estimulo por la aplicación del Decreto por el que se otorgan medidas para la sustitución de vehículos de autotransporte de pasaje y carga.",
    attributes: &DECRETO_SUSTIT_VEHICULAR_ATTRIBUTES,
    children: &DECRETO_SUSTIT_VEHICULAR_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DecretoSustitVehicular>,
};

define_element! {
    /// Nodo `decreto:VehiculosUsadosEnajenadoPermAlFab` (Renovación y Sustitución de Vehículos 1.0).
    ///
    /// Datos del vehículo o vehículos usados que enajena el permisionario a cuenta del precio del vehículo nuevo o seminuevo (pueden enajenarse 1 o más vehículos, por lo que de ser 2 o más se deberán llenar tantos elementos como vehículos usados se enajenen).
    ///
    /// Se usa dentro de: [`DecretoRenovVehicular`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `PrecioVehUsado` | requerido | `decreto:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido que expresa el precio del vehículo usado que el permisionario enajena al fabricante, ensamblador o distribuidor autorizado a cuenta del precio del vehículo nuevo o seminuevo. |
    /// | `TipoVeh` | requerido | `decreto:c_TipoVehiculo_r` (`xs:string`); valores: `01`, `02`, `03`, `04`, `05`, `06`, `07`, `08` | Atributo requerido para expresar, según el Decreto, el tipo de vehículo usado que enajena el permisionario, de acuerdo con el catálogo “3. Tipo de Vehículo conforme al Decreto por el que se fomenta la renovación del parque vehicular del autotransporte”. |
    /// | `Marca` | requerido | `xs:string`; longitud de 1 a 50 | Atributo requerido para expresar la marca del vehículo usado que se enajena. |
    /// | `TipooClase` | requerido | `xs:string`; longitud de 1 a 50 | Atributo requerido para expresar el tipo o clase del vehículo usado que se enajena. |
    /// | `Año` | requerido | `xs:int`; mínimo `1900` | Atributo requerido para la expresión del año ó año modelo del vehículo usado que se enajena. |
    /// | `Modelo` | opcional | `xs:string` | Atributo opcional para la expresión del modelo del vehículo usado que se enajena. |
    /// | `NIV` | opcional | `xs:string`; longitud de 1 a 17 | Atributo opcional para expresar el número de identificación vehicular del vehículo usado que se enajena. (Cuando exista el NIV deberá incluirse este invariablemente). |
    /// | `NumSerie` | opcional | `xs:string`; longitud de 1 a 17 | Atributo opcional para expresar el número de serie de la carrocería del vehículo usado que se enajena. (En caso de contar con dicho número se deberá ingresar convirtiéndose en requerido). |
    /// | `NumPlacas` | requerido | `xs:string`; longitud de 1 a 10 | Atributo requerido para expresar el número de placas metálicas de identificación del servicio público federal o, en su caso, del servicio público de autotransporte de pasajeros urbano o suburbano del vehículo usado que se enajena. |
    /// | `NumMotor` | opcional | `xs:string`; longitud de 1 a 17 | Atributo opcional para expresar el número de motor del vehículo usado que se enajena (En caso de contar con dicho número se deberá ingresar volviéndose requerido). |
    /// | `NumFolTarjCir` | requerido | `xs:string`; longitud de 1 a 40 | Atributo requerido para expresar el número de folio de la tarjeta de circulación del vehículo usado que se enajena. |
    /// | `NumPedIm` | opcional | `xs:string`; longitud de 1 a 40 | Atributo opcional para expresar el número de documento aduanero con el cual se importó en definitiva el vehículo usado, en su caso. |
    /// | `Aduana` | opcional | `xs:string`; longitud mínima 1 | Atributo opcional para precisar la aduana por la que se efectuó la importación del vehículo usado, en su caso. |
    /// | `FechaRegulVeh` | opcional | `xs:date` | Atributo opcional para expresar la fecha del pedimento en el que se regularizó la legal importación definitiva del vehículo usado, en su caso. Se expresa en la forma aaaa-mm-dd de acuerdo a especificación ISO 8601. |
    /// | `Foliofiscal` | requerido | `xs:string`; longitud de 1 a 36 | Atributo requerido para expresar el número de folio fiscal del CFDI expedido por el Centro de Destrucción Autorizado al que se ha incorporado el Complemento Certificado de Destrucción del vehículo usado que enajena el permisionario. |
    pub struct VehiculosUsadosEnajenadoPermAlFab = "decreto:VehiculosUsadosEnajenadoPermAlFab";
    spec = VEHICULOS_USADOS_ENAJENADO_PERM_AL_FAB_SPEC, attributes = &VEHICULOS_USADOS_ENAJENADO_PERM_AL_FAB_ATTRIBUTES, children = &[];
}

static VEHICULOS_USADOS_ENAJENADO_PERM_AL_FAB_ATTRIBUTES: [AttributeSpec; 15] = [
    AttributeSpec {
        name: "PrecioVehUsado",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("decreto:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que expresa el precio del vehículo usado que el permisionario enajena al fabricante, ensamblador o distribuidor autorizado a cuenta del precio del vehículo nuevo o seminuevo.",
    },
    AttributeSpec {
        name: "TipoVeh",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("decreto:c_TipoVehiculo_r"),
            base: "xs:string",
            enumeration: &["01", "02", "03", "04", "05", "06", "07", "08"],
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar, según el Decreto, el tipo de vehículo usado que enajena el permisionario, de acuerdo con el catálogo “3. Tipo de Vehículo conforme al Decreto por el que se fomenta la renovación del parque vehicular del autotransporte”.",
    },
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
        documentation: "Atributo requerido para expresar la marca del vehículo usado que se enajena.",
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
        documentation: "Atributo requerido para expresar el tipo o clase del vehículo usado que se enajena.",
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
        documentation: "Atributo requerido para la expresión del año ó año modelo del vehículo usado que se enajena.",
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
        documentation: "Atributo opcional para la expresión del modelo del vehículo usado que se enajena.",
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
        documentation: "Atributo opcional para expresar el número de identificación vehicular del vehículo usado que se enajena. (Cuando exista el NIV deberá incluirse este invariablemente).",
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
        documentation: "Atributo opcional para expresar el número de serie de la carrocería del vehículo usado que se enajena. (En caso de contar con dicho número se deberá ingresar convirtiéndose en requerido).",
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
        documentation: "Atributo requerido para expresar el número de placas metálicas de identificación del servicio público federal o, en su caso, del servicio público de autotransporte de pasajeros urbano o suburbano del vehículo usado que se enajena.",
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
        documentation: "Atributo opcional para expresar el número de motor del vehículo usado que se enajena (En caso de contar con dicho número se deberá ingresar volviéndose requerido).",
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
        documentation: "Atributo requerido para expresar el número de folio de la tarjeta de circulación del vehículo usado que se enajena.",
    },
    AttributeSpec {
        name: "NumPedIm",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(40),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el número de documento aduanero con el cual se importó en definitiva el vehículo usado, en su caso.",
    },
    AttributeSpec {
        name: "Aduana",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para precisar la aduana por la que se efectuó la importación del vehículo usado, en su caso.",
    },
    AttributeSpec {
        name: "FechaRegulVeh",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:date",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar la fecha del pedimento en el que se regularizó la legal importación definitiva del vehículo usado, en su caso. Se expresa en la forma aaaa-mm-dd de acuerdo a especificación ISO 8601.",
    },
    AttributeSpec {
        name: "Foliofiscal",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(36),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el número de folio fiscal del CFDI expedido por el Centro de Destrucción Autorizado al que se ha incorporado el Complemento Certificado de Destrucción del vehículo usado que enajena el permisionario.",
    },
];

static VEHICULOS_USADOS_ENAJENADO_PERM_AL_FAB_SPEC: ElementSpec = ElementSpec {
    name: "decreto:VehiculosUsadosEnajenadoPermAlFab",
    namespace: NAMESPACE,
    rust_type: "VehiculosUsadosEnajenadoPermAlFab",
    documentation: "Datos del vehículo o vehículos usados que enajena el permisionario a cuenta del precio del vehículo nuevo o seminuevo (pueden enajenarse 1 o más vehículos, por lo que de ser 2 o más se deberán llenar tantos elementos como vehículos usados se enajenen).",
    attributes: &VEHICULOS_USADOS_ENAJENADO_PERM_AL_FAB_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<VehiculosUsadosEnajenadoPermAlFab>,
};

define_element! {
    /// Nodo `decreto:VehiculoNuvoSemEnajenadoFabAlPerm` (Renovación y Sustitución de Vehículos 1.0).
    ///
    /// Datos del vehículo nuevo o seminuevo que enajena el fabricante, ensamblador o distribuidor autorizado al permisionario.
    ///
    /// Se usa dentro de: [`DecretoRenovVehicular`], [`DecretoSustitVehicular`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Año` | requerido | `xs:int`; mínimo `1900` | Atributo requerido para la expresión del año ó año modelo del vehículo nuevo o seminuevo que enajena el fabricante, ensamblador o distribuidor autorizado. |
    /// | `Modelo` | opcional | `xs:string` | Atributo opcional para expresar el modelo del vehículo nuevo o seminuevo que enajena el fabricante, ensamblador o distribuidor autorizado. |
    /// | `NumPlacas` | requerido | `xs:string`; longitud de 1 a 10 | Atributo requerido para expresar el número de placa metálicas de identificación del servicio público federal o, en su caso, del servicio público de autotransporte de pasajeros urbano o suburbano del vehículo nuevo o seminuevo que enajena el fabricante, ensamblador o distribuidor autorizado. |
    /// | `RFC` | opcional | `decreto:t_RFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z,Ñ,&]{3,4}[0-9]{2}[0-1][0-9][0-3][0-9][A-Z,0-9][A-Z,0-9][0-9,A-Z]` | Atributo opcional para la Clave del Registro Federal de Contribuyentes del arrendatario, en el caso de que el adquiriente del vehículo nuevo o seminuevo sea una arrendadora financiera. |
    pub struct VehiculoNuvoSemEnajenadoFabAlPerm = "decreto:VehiculoNuvoSemEnajenadoFabAlPerm";
    spec = VEHICULO_NUVO_SEM_ENAJENADO_FAB_AL_PERM_SPEC, attributes = &VEHICULO_NUVO_SEM_ENAJENADO_FAB_AL_PERM_ATTRIBUTES, children = &[];
}

static VEHICULO_NUVO_SEM_ENAJENADO_FAB_AL_PERM_ATTRIBUTES: [AttributeSpec; 4] = [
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
        documentation: "Atributo requerido para la expresión del año ó año modelo del vehículo nuevo o seminuevo que enajena el fabricante, ensamblador o distribuidor autorizado.",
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
        documentation: "Atributo opcional para expresar el modelo del vehículo nuevo o seminuevo que enajena el fabricante, ensamblador o distribuidor autorizado.",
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
        documentation: "Atributo requerido para expresar el número de placa metálicas de identificación del servicio público federal o, en su caso, del servicio público de autotransporte de pasajeros urbano o suburbano del vehículo nuevo o seminuevo que enajena el fabricante, ensamblador o distribuidor autorizado.",
    },
    AttributeSpec {
        name: "RFC",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("decreto:t_RFC"),
            base: "xs:string",
            patterns: &["[A-Z,Ñ,&]{3,4}[0-9]{2}[0-1][0-9][0-3][0-9][A-Z,0-9][A-Z,0-9][0-9,A-Z]"],
            min_length: Some(12),
            max_length: Some(13),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para la Clave del Registro Federal de Contribuyentes del arrendatario, en el caso de que el adquiriente del vehículo nuevo o seminuevo sea una arrendadora financiera.",
    },
];

static VEHICULO_NUVO_SEM_ENAJENADO_FAB_AL_PERM_SPEC: ElementSpec = ElementSpec {
    name: "decreto:VehiculoNuvoSemEnajenadoFabAlPerm",
    namespace: NAMESPACE,
    rust_type: "VehiculoNuvoSemEnajenadoFabAlPerm",
    documentation: "Datos del vehículo nuevo o seminuevo que enajena el fabricante, ensamblador o distribuidor autorizado al permisionario.",
    attributes: &VEHICULO_NUVO_SEM_ENAJENADO_FAB_AL_PERM_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<VehiculoNuvoSemEnajenadoFabAlPerm>,
};

define_element! {
    /// Nodo `decreto:VehiculoUsadoEnajenadoPermAlFab` (Renovación y Sustitución de Vehículos 1.0).
    ///
    /// Datos del vehículo usado que enajena el permisionario a cuenta del precio del vehículo nuevo o seminuevo.
    ///
    /// Se usa dentro de: [`DecretoSustitVehicular`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `PrecioVehUsado` | requerido | `decreto:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido que expresa el precio del vehículo usado que el permisionario enajena al fabricante, ensamblador o distribuidor autorizado a cuenta del precio del vehículo nuevo o seminuevo. |
    /// | `TipoVeh` | requerido | `decreto:c_TipoVehiculo_s` (`xs:string`); valores: `01`, `02`, `03`, `04`, `05`, `06` | Atributo requerido que expresar, según el Decreto, las características del vehículo usado que el permisionario enajena al fabricante, ensamblador o distribuidor autorizado a cuenta del precio del vehículo nuevo o seminuevo, de acuerdo con el catálogo “4. Tipo de vehículo conforme al Decreto por el que se otorgan medidas para la sustitución de vehículos de autotransporte de pasaje y carga”. |
    /// | `Marca` | requerido | `xs:string`; longitud de 1 a 50 | Atributo requerido para expresar la marca del vehículo usado que se enajena. |
    /// | `TipooClase` | requerido | `xs:string`; longitud de 1 a 50 | Atributo requerido para expresar el tipo o clase del vehículo usado que se enajena. |
    /// | `Año` | requerido | `xs:int`; mínimo `1900` | Atributo requerido para la expresión del año ó año modelo del vehículo usado que se enajena. |
    /// | `Modelo` | opcional | `xs:string` | Atributo opcional para la expresión del modelo del vehículo usado que se enajena. |
    /// | `NIV` | opcional | `xs:string`; longitud de 1 a 17 | Atributo opcional para expresar el número de identificación vehicular del vehículo usado que se enajena. (Cuando exista el NIV deberá incluirse este invariablemente). |
    /// | `NumSerie` | opcional | `xs:string`; longitud de 1 a 17 | Atributo opcional para expresar el número de serie de la carrocería del vehículo usado que se enajena. (En caso de contar con dicho número se deberá ingresar convirtiéndose en requerido). |
    /// | `NumPlacas` | requerido | `xs:string`; longitud de 1 a 10 | Atributo requerido para expresar el número de placas metálicas de identificación del servicio público federal o, en su caso, del servicio público de autotransporte de pasajeros urbano o suburbano del vehículo usado que se enajena. |
    /// | `NumMotor` | opcional | `xs:string`; longitud de 1 a 17 | Atributo opcional para expresar el número de motor del vehículo usado que se enajena (En caso de contar con dicho número se deberá ingresar volviéndose requerido). |
    /// | `NumFolTarjCir` | requerido | `xs:string`; longitud de 1 a 40 | Atributo requerido para expresar el número de folio de la tarjeta de circulación del vehículo usado que se enajena. |
    /// | `NumFolAvisoint` | requerido | `xs:string`; longitud de 1 a 20 | Atributo requerido para expresar el número de folio del acuse de recibo del Aviso de Intención para acceder al programa de destrucción. |
    /// | `NumPedIm` | requerido | `xs:string`; longitud de 1 a 40 | Atributo requerido para expresar el número de documento aduanero con el cual se importó en definitiva el vehículo usado. |
    /// | `Aduana` | requerido | `xs:string`; longitud mínima 1 | Atributo requerido para precisar la aduana por la que se efectuó la importación del vehículo usado. |
    /// | `FechaRegulVeh` | requerido | `xs:date` | Atributo requerido para expresar la fecha del pedimento en el que se regularizó la legal importación definitiva del vehículo usado. Se expresa en la forma aaaa-mm-dd de acuerdo a a especificación ISO 8601 |
    /// | `Foliofiscal` | requerido | `xs:string`; longitud de 1 a 36 | Atributo requerido para expresar el número de folio fiscal del CFDI expedido por el Centro de Destrucción Autorizado al que se ha incorporado el Complemento Certificado de Destrucción del vehículo usado que enajena el permisionario. |
    pub struct VehiculoUsadoEnajenadoPermAlFab = "decreto:VehiculoUsadoEnajenadoPermAlFab";
    spec = VEHICULO_USADO_ENAJENADO_PERM_AL_FAB_SPEC, attributes = &VEHICULO_USADO_ENAJENADO_PERM_AL_FAB_ATTRIBUTES, children = &[];
}

static VEHICULO_USADO_ENAJENADO_PERM_AL_FAB_ATTRIBUTES: [AttributeSpec; 16] = [
    AttributeSpec {
        name: "PrecioVehUsado",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("decreto:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que expresa el precio del vehículo usado que el permisionario enajena al fabricante, ensamblador o distribuidor autorizado a cuenta del precio del vehículo nuevo o seminuevo.",
    },
    AttributeSpec {
        name: "TipoVeh",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("decreto:c_TipoVehiculo_s"),
            base: "xs:string",
            enumeration: &["01", "02", "03", "04", "05", "06"],
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que expresar, según el Decreto, las características del vehículo usado que el permisionario enajena al fabricante, ensamblador o distribuidor autorizado a cuenta del precio del vehículo nuevo o seminuevo, de acuerdo con el catálogo “4. Tipo de vehículo conforme al Decreto por el que se otorgan medidas para la sustitución de vehículos de autotransporte de pasaje y carga”.",
    },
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
        documentation: "Atributo requerido para expresar la marca del vehículo usado que se enajena.",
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
        documentation: "Atributo requerido para expresar el tipo o clase del vehículo usado que se enajena.",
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
        documentation: "Atributo requerido para la expresión del año ó año modelo del vehículo usado que se enajena.",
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
        documentation: "Atributo opcional para la expresión del modelo del vehículo usado que se enajena.",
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
        documentation: "Atributo opcional para expresar el número de identificación vehicular del vehículo usado que se enajena. (Cuando exista el NIV deberá incluirse este invariablemente).",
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
        documentation: "Atributo opcional para expresar el número de serie de la carrocería del vehículo usado que se enajena. (En caso de contar con dicho número se deberá ingresar convirtiéndose en requerido).",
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
        documentation: "Atributo requerido para expresar el número de placas metálicas de identificación del servicio público federal o, en su caso, del servicio público de autotransporte de pasajeros urbano o suburbano del vehículo usado que se enajena.",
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
        documentation: "Atributo opcional para expresar el número de motor del vehículo usado que se enajena (En caso de contar con dicho número se deberá ingresar volviéndose requerido).",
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
        documentation: "Atributo requerido para expresar el número de folio de la tarjeta de circulación del vehículo usado que se enajena.",
    },
    AttributeSpec {
        name: "NumFolAvisoint",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(20),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el número de folio del acuse de recibo del Aviso de Intención para acceder al programa de destrucción.",
    },
    AttributeSpec {
        name: "NumPedIm",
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
        documentation: "Atributo requerido para expresar el número de documento aduanero con el cual se importó en definitiva el vehículo usado.",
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
        documentation: "Atributo requerido para precisar la aduana por la que se efectuó la importación del vehículo usado.",
    },
    AttributeSpec {
        name: "FechaRegulVeh",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:date",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la fecha del pedimento en el que se regularizó la legal importación definitiva del vehículo usado. Se expresa en la forma aaaa-mm-dd de acuerdo a a especificación ISO 8601",
    },
    AttributeSpec {
        name: "Foliofiscal",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(36),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el número de folio fiscal del CFDI expedido por el Centro de Destrucción Autorizado al que se ha incorporado el Complemento Certificado de Destrucción del vehículo usado que enajena el permisionario.",
    },
];

static VEHICULO_USADO_ENAJENADO_PERM_AL_FAB_SPEC: ElementSpec = ElementSpec {
    name: "decreto:VehiculoUsadoEnajenadoPermAlFab",
    namespace: NAMESPACE,
    rust_type: "VehiculoUsadoEnajenadoPermAlFab",
    documentation: "Datos del vehículo usado que enajena el permisionario a cuenta del precio del vehículo nuevo o seminuevo.",
    attributes: &VEHICULO_USADO_ENAJENADO_PERM_AL_FAB_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<VehiculoUsadoEnajenadoPermAlFab>,
};
