// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Carta Porte 3.1.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/CartaPorte/CartaPorte31.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/CartaPorte31` |
//! | Prefijo | `cartaporte31` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/CartaPorte/CartaPorte31.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`CartaPorte`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Carta Porte 3.1.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/CartaPorte31";
/// Prefijo canónico del SAT para Carta Porte 3.1.
pub const PREFIX: &str = "cartaporte31";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/sitio_internet/cfd/CartaPorte/CartaPorte31.xsd";

/// Metadatos del esquema de Carta Porte 3.1.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "cartaporte31",
    title: "Carta Porte 3.1",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&CARTA_PORTE_SPEC],
};

define_element! {
    /// Nodo `cartaporte31:CartaPorte` (Carta Porte 3.1).
    ///
    /// Complemento para incorporar al Comprobante Fiscal Digital por Internet (CFDI), la información relacionada a los bienes y/o mercancías, ubicaciones de origen, puntos intermedios y destinos, así como lo referente al medio por el que se transportan; que circulen por vía terrestre, férrea, aérea o naveguen por vía marítima; además de incluir el traslado de hidrocarburos y petrolíferos.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:cartaporte31="http://www.sat.gob.mx/CartaPorte31"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/CartaPorte31 http://www.sat.gob.mx/sitio_internet/cfd/CartaPorte/CartaPorte31.xsd"`
    /// - `Version="3.1"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `3.1` | `xs:anySimpleType` | Atributo requerido con valor prefijado en el cual se indica la versión del complemento Carta Porte. |
    /// | `IdCCP` | requerido | `xs:string`; longitud 36; patrón `[C]{3}[a-f0-9A-F]{5}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{12}` | Atributo requerido para expresar los 36 caracteres del folio del complemento Carta Porte (IdCCP) de la transacción de timbrado conforme al estándar RFC 4122, para la identificación del CFDI con complemento Carta Porte. |
    /// | `TranspInternac` | requerido | `xs:string`; valores: `Sí`, `No` | Atributo requerido para expresar si los bienes y/o mercancías que son transportadas ingresan o salen del territorio nacional. |
    /// | `EntradaSalidaMerc` | opcional | `xs:string`; valores: `Entrada`, `Salida` | Atributo condicional para precisar si los bienes y/o mercancías ingresan o salen del territorio nacional. |
    /// | `PaisOrigenDestino` | opcional | `catCFDI:c_Pais` (catálogo) | Atributo condicional para registrar la clave del país de origen o destino de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte. |
    /// | `ViaEntradaSalida` | opcional | `catCartaPorte:c_CveTransporte` (catálogo) | Atributo condicional para registrar la vía de ingreso o salida de los bienes y/o mercancías en territorio nacional. |
    /// | `TotalDistRec` | opcional | `xs:decimal`; mínimo `0.01`; máximo `99999` | Atributo condicional para indicar en kilómetros, la suma de las distancias recorridas, registradas en el atributo “DistanciaRecorrida”, para el traslado de los bienes y/o mercancías. |
    /// | `RegistroISTMO` | opcional | `xs:string`; valores: `Sí` | Atributo opcional para registrar las regiones, sí el traslado de los bienes y/o mercancías se realiza al interior de los Polos de Desarrollo para el Bienestar del istmo de Tehuantepec. |
    /// | `UbicacionPoloOrigen` | opcional | `catCartaPorte:c_RegistroISTMO` (catálogo) | Atributo condicional para registrar la región en donde inicia el traslado de los bienes y/o mercancias al interior de los Polos de Desarrollo para el Bienestar del istmo de Tehuantepec. |
    /// | `UbicacionPoloDestino` | opcional | `catCartaPorte:c_RegistroISTMO` (catálogo) | Atributo condicional para registrar la región en donde termina el traslado de los bienes y/o mercancias al interior de los Polos de Desarrollo para el Bienestar del istmo de Tehuantepec. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cartaporte31:RegimenesAduaneros` | opcional | [`RegimenesAduaneros`] |
    /// | `cartaporte31:Ubicaciones` | requerido | [`Ubicaciones`] |
    /// | `cartaporte31:Mercancias` | requerido | [`Mercancias`] |
    /// | `cartaporte31:FiguraTransporte` | opcional | [`FiguraTransporte`] |
    pub struct CartaPorte = "cartaporte31:CartaPorte";
    order = [
        "cartaporte31:RegimenesAduaneros",
        "cartaporte31:Ubicaciones",
        "cartaporte31:Mercancias",
        "cartaporte31:FiguraTransporte",
    ];
    fixed = [
        ("xmlns:cartaporte31", "http://www.sat.gob.mx/CartaPorte31"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/CartaPorte31 http://www.sat.gob.mx/sitio_internet/cfd/CartaPorte/CartaPorte31.xsd"),
        ("Version", "3.1"),
    ];
    spec = CARTA_PORTE_SPEC, attributes = &CARTA_PORTE_ATTRIBUTES, children = &CARTA_PORTE_CHILDREN;
}

impl CartaPorte {
    /// Nodo hijo `cartaporte31:RegimenesAduaneros` (opcional), si existe.
    ///
    /// Nodo condicional para registrar los distintos tipos de regímenes aduaneros a los cuales se destinan los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.
    pub fn regimenes_aduaneros(&self) -> Option<&RegimenesAduaneros> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cartaporte31:RegimenesAduaneros`, creándolo si no existe.
    pub fn regimenes_aduaneros_mut(&mut self) -> &mut RegimenesAduaneros {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cartaporte31:RegimenesAduaneros`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para registrar los distintos tipos de regímenes aduaneros a los cuales se destinan los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.
    pub fn add_regimenes_aduaneros(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut RegimenesAduaneros {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `cartaporte31:Ubicaciones` (requerido), si existe.
    ///
    /// Nodo requerido para registrar las distintas ubicaciones que sirven para indicar el domicilio del origen y/o destino que tienen los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.
    pub fn ubicaciones(&self) -> Option<&Ubicaciones> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cartaporte31:Ubicaciones`, creándolo si no existe.
    pub fn ubicaciones_mut(&mut self) -> &mut Ubicaciones {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cartaporte31:Ubicaciones`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para registrar las distintas ubicaciones que sirven para indicar el domicilio del origen y/o destino que tienen los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.
    pub fn add_ubicaciones(&mut self, attributes: impl IntoAttributes) -> &mut Ubicaciones {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `cartaporte31:Mercancias` (requerido), si existe.
    ///
    /// Nodo requerido para registrar la información de los bienes y/o mercancías que se trasladan en los distintos medios de transporte.
    pub fn mercancias(&self) -> Option<&Mercancias> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cartaporte31:Mercancias`, creándolo si no existe.
    pub fn mercancias_mut(&mut self) -> &mut Mercancias {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cartaporte31:Mercancias`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para registrar la información de los bienes y/o mercancías que se trasladan en los distintos medios de transporte.
    pub fn add_mercancias(&mut self, attributes: impl IntoAttributes) -> &mut Mercancias {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `cartaporte31:FiguraTransporte` (opcional), si existe.
    ///
    /// Nodo condicional para indicar los datos de la(s) figura(s) del transporte que interviene(n) en el traslado de los bienes y/o mercancías realizado a través de los distintos medios de transporte dentro del territorio nacional, cuando el dueño de dicho medio sea diferente del emisor del comprobante con el complemento Carta Porte.
    pub fn figura_transporte(&self) -> Option<&FiguraTransporte> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cartaporte31:FiguraTransporte`, creándolo si no existe.
    pub fn figura_transporte_mut(&mut self) -> &mut FiguraTransporte {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cartaporte31:FiguraTransporte`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para indicar los datos de la(s) figura(s) del transporte que interviene(n) en el traslado de los bienes y/o mercancías realizado a través de los distintos medios de transporte dentro del territorio nacional, cuando el dueño de dicho medio sea diferente del emisor del comprobante con el complemento Carta Porte.
    pub fn add_figura_transporte(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut FiguraTransporte {
        ElementChildren::single_child_with(self, attributes)
    }
}

static CARTA_PORTE_ATTRIBUTES: [AttributeSpec; 10] = [
    AttributeSpec {
        name: "Version",
        required: true,
        fixed: Some("3.1"),
        default: None,
        value: ValueSpec {
            base: "xs:anySimpleType",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido con valor prefijado en el cual se indica la versión del complemento Carta Porte.",
    },
    AttributeSpec {
        name: "IdCCP",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &[
                "[C]{3}[a-f0-9A-F]{5}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{12}",
            ],
            length: Some(36),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar los 36 caracteres del folio del complemento Carta Porte (IdCCP) de la transacción de timbrado conforme al estándar RFC 4122, para la identificación del CFDI con complemento Carta Porte.",
    },
    AttributeSpec {
        name: "TranspInternac",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["Sí", "No"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar si los bienes y/o mercancías que son transportadas ingresan o salen del territorio nacional.",
    },
    AttributeSpec {
        name: "EntradaSalidaMerc",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["Entrada", "Salida"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para precisar si los bienes y/o mercancías ingresan o salen del territorio nacional.",
    },
    AttributeSpec {
        name: "PaisOrigenDestino",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Pais"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar la clave del país de origen o destino de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "ViaEntradaSalida",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_CveTransporte"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar la vía de ingreso o salida de los bienes y/o mercancías en territorio nacional.",
    },
    AttributeSpec {
        name: "TotalDistRec",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            min_inclusive: Some("0.01"),
            max_inclusive: Some("99999"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para indicar en kilómetros, la suma de las distancias recorridas, registradas en el atributo “DistanciaRecorrida”, para el traslado de los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "RegistroISTMO",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["Sí"],
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar las regiones, sí el traslado de los bienes y/o mercancías se realiza al interior de los Polos de Desarrollo para el Bienestar del istmo de Tehuantepec.",
    },
    AttributeSpec {
        name: "UbicacionPoloOrigen",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_RegistroISTMO"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar la región en donde inicia el traslado de los bienes y/o mercancias al interior de los Polos de Desarrollo para el Bienestar del istmo de Tehuantepec.",
    },
    AttributeSpec {
        name: "UbicacionPoloDestino",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_RegistroISTMO"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar la región en donde termina el traslado de los bienes y/o mercancias al interior de los Polos de Desarrollo para el Bienestar del istmo de Tehuantepec.",
    },
];

static CARTA_PORTE_CHILDREN: [ChildSpec; 4] = [
    ChildSpec {
        name: "cartaporte31:RegimenesAduaneros",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &REGIMENES_ADUANEROS_SPEC,
    },
    ChildSpec {
        name: "cartaporte31:Ubicaciones",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &UBICACIONES_SPEC,
    },
    ChildSpec {
        name: "cartaporte31:Mercancias",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &MERCANCIAS_SPEC,
    },
    ChildSpec {
        name: "cartaporte31:FiguraTransporte",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &FIGURA_TRANSPORTE_SPEC,
    },
];

static CARTA_PORTE_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:CartaPorte",
    namespace: NAMESPACE,
    rust_type: "CartaPorte",
    documentation: "Complemento para incorporar al Comprobante Fiscal Digital por Internet (CFDI), la información relacionada a los bienes y/o mercancías, ubicaciones de origen, puntos intermedios y destinos, así como lo referente al medio por el que se transportan; que circulen por vía terrestre, férrea, aérea o naveguen por vía marítima; además de incluir el traslado de hidrocarburos y petrolíferos.",
    attributes: &CARTA_PORTE_ATTRIBUTES,
    children: &CARTA_PORTE_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<CartaPorte>,
};

define_element! {
    /// Nodo `cartaporte31:RegimenesAduaneros` (Carta Porte 3.1).
    ///
    /// Nodo condicional para registrar los distintos tipos de regímenes aduaneros a los cuales se destinan los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.
    ///
    /// Se usa dentro de: [`CartaPorte`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cartaporte31:RegimenAduaneroCCP` | de 1 a 10 | [`RegimenAduaneroCCP`] |
    pub struct RegimenesAduaneros = "cartaporte31:RegimenesAduaneros";
    order = [
        "cartaporte31:RegimenAduaneroCCP",
    ];
    spec = REGIMENES_ADUANEROS_SPEC, attributes = &[], children = &REGIMENES_ADUANEROS_CHILDREN;
}

impl RegimenesAduaneros {
    /// Agrega un nuevo nodo hijo `cartaporte31:RegimenAduaneroCCP` (de 1 a 10) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar el régimen aduanero al cual se destina el bien y/o mercancía.
    pub fn add_regimen_aduanero_ccp(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut RegimenAduaneroCCP {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cartaporte31:RegimenAduaneroCCP`, uno por cada conjunto de atributos.
    pub fn multi_regimen_aduanero_ccp<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_regimen_aduanero_ccp(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cartaporte31:RegimenAduaneroCCP`.
    pub fn iter_regimen_aduanero_ccp(&self) -> impl Iterator<Item = &RegimenAduaneroCCP> {
        self.node().elements::<RegimenAduaneroCCP>()
    }
}

static REGIMENES_ADUANEROS_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "cartaporte31:RegimenAduaneroCCP",
    min_occurs: 1,
    max_occurs: Some(10),
    choice: None,
    element: &REGIMEN_ADUANERO_CCP_SPEC,
}];

static REGIMENES_ADUANEROS_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:RegimenesAduaneros",
    namespace: NAMESPACE,
    rust_type: "RegimenesAduaneros",
    documentation: "Nodo condicional para registrar los distintos tipos de regímenes aduaneros a los cuales se destinan los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.",
    attributes: &[],
    children: &REGIMENES_ADUANEROS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<RegimenesAduaneros>,
};

define_element! {
    /// Nodo `cartaporte31:Ubicaciones` (Carta Porte 3.1).
    ///
    /// Nodo requerido para registrar las distintas ubicaciones que sirven para indicar el domicilio del origen y/o destino que tienen los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.
    ///
    /// Se usa dentro de: [`CartaPorte`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cartaporte31:Ubicacion` | 2 o más | [`Ubicacion`] |
    pub struct Ubicaciones = "cartaporte31:Ubicaciones";
    order = [
        "cartaporte31:Ubicacion",
    ];
    spec = UBICACIONES_SPEC, attributes = &[], children = &UBICACIONES_CHILDREN;
}

impl Ubicaciones {
    /// Agrega un nuevo nodo hijo `cartaporte31:Ubicacion` (2 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para registrar la ubicación que sirve para indicar el domicilio del origen y/o destino parcial o final, que tienen los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.
    pub fn add_ubicacion(&mut self, attributes: impl IntoAttributes) -> &mut Ubicacion {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cartaporte31:Ubicacion`, uno por cada conjunto de atributos.
    pub fn multi_ubicacion<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_ubicacion(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cartaporte31:Ubicacion`.
    pub fn iter_ubicacion(&self) -> impl Iterator<Item = &Ubicacion> {
        self.node().elements::<Ubicacion>()
    }
}

static UBICACIONES_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "cartaporte31:Ubicacion",
    min_occurs: 2,
    max_occurs: None,
    choice: None,
    element: &UBICACION_SPEC,
}];

static UBICACIONES_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:Ubicaciones",
    namespace: NAMESPACE,
    rust_type: "Ubicaciones",
    documentation: "Nodo requerido para registrar las distintas ubicaciones que sirven para indicar el domicilio del origen y/o destino que tienen los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.",
    attributes: &[],
    children: &UBICACIONES_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Ubicaciones>,
};

define_element! {
    /// Nodo `cartaporte31:Mercancias` (Carta Porte 3.1).
    ///
    /// Nodo requerido para registrar la información de los bienes y/o mercancías que se trasladan en los distintos medios de transporte.
    ///
    /// Se usa dentro de: [`CartaPorte`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `PesoBrutoTotal` | requerido | `xs:decimal`; hasta 3 decimales; mínimo `0.001` | Atributo requerido para registrar la suma del peso bruto total estimado de los bienes y/o mercancías que se trasladan en los distintos medios de transporte. |
    /// | `UnidadPeso` | requerido | `catCartaPorte:c_ClaveUnidadPeso` (catálogo) | Atributo requerido para registrar la clave de la unidad de medida estandarizada del peso de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte. |
    /// | `PesoNetoTotal` | opcional | `xs:decimal`; hasta 3 decimales; mínimo `0.001` | Atributo condicional para registrar la suma de los valores indicados en el atributo “PesoNeto” del nodo “DetalleMercancia”. |
    /// | `NumTotalMercancias` | requerido | `xs:int`; mínimo `1` | Atributo requerido para registrar el número total de los bienes y/o mercancías que se trasladan en los distintos medios de transporte, identificándose por cada nodo "Mercancia" registrado en el complemento. |
    /// | `CargoPorTasacion` | opcional | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo opcional para expresar el monto del importe pagado por la tasación de los bienes y/o mercancías que se trasladan vía aérea. |
    /// | `LogisticaInversaRecoleccionDevolucion` | opcional | `xs:string`; valores: `Sí` | Atributo condicional para expresar si se hace uso de alguno de los servicios de logística inversa, recolección o devolución para el traslado de los bienes y/o mercancías. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cartaporte31:Mercancia` | 1 o más | [`Mercancia`] |
    /// | `cartaporte31:Autotransporte` | opcional | [`Autotransporte`] |
    /// | `cartaporte31:TransporteMaritimo` | opcional | [`TransporteMaritimo`] |
    /// | `cartaporte31:TransporteAereo` | opcional | [`TransporteAereo`] |
    /// | `cartaporte31:TransporteFerroviario` | opcional | [`TransporteFerroviario`] |
    pub struct Mercancias = "cartaporte31:Mercancias";
    order = [
        "cartaporte31:Mercancia",
        "cartaporte31:Autotransporte",
        "cartaporte31:TransporteMaritimo",
        "cartaporte31:TransporteAereo",
        "cartaporte31:TransporteFerroviario",
    ];
    spec = MERCANCIAS_SPEC, attributes = &MERCANCIAS_ATTRIBUTES, children = &MERCANCIAS_CHILDREN;
}

impl Mercancias {
    /// Agrega un nuevo nodo hijo `cartaporte31:Mercancia` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para registrar detalladamente la información de los bienes y/o mercancías que se trasladan en los distintos medios de transporte.
    pub fn add_mercancia(&mut self, attributes: impl IntoAttributes) -> &mut Mercancia {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cartaporte31:Mercancia`, uno por cada conjunto de atributos.
    pub fn multi_mercancia<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_mercancia(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cartaporte31:Mercancia`.
    pub fn iter_mercancia(&self) -> impl Iterator<Item = &Mercancia> {
        self.node().elements::<Mercancia>()
    }

    /// Nodo hijo `cartaporte31:Autotransporte` (opcional), si existe.
    ///
    /// Nodo condicional para registrar la información que permita la identificación del autotransporte de carga, por medio del cual se trasladan los bienes y/o mercancías, que transitan a través de las carreteras del territorio nacional.
    pub fn autotransporte(&self) -> Option<&Autotransporte> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cartaporte31:Autotransporte`, creándolo si no existe.
    pub fn autotransporte_mut(&mut self) -> &mut Autotransporte {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cartaporte31:Autotransporte`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para registrar la información que permita la identificación del autotransporte de carga, por medio del cual se trasladan los bienes y/o mercancías, que transitan a través de las carreteras del territorio nacional.
    pub fn add_autotransporte(&mut self, attributes: impl IntoAttributes) -> &mut Autotransporte {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `cartaporte31:TransporteMaritimo` (opcional), si existe.
    ///
    /// Nodo condicional para registrar la información que permita la identificación de la embarcación a través de la cual se trasladan los bienes y/o mercancías por vía marítima.
    pub fn transporte_maritimo(&self) -> Option<&TransporteMaritimo> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cartaporte31:TransporteMaritimo`, creándolo si no existe.
    pub fn transporte_maritimo_mut(&mut self) -> &mut TransporteMaritimo {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cartaporte31:TransporteMaritimo`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para registrar la información que permita la identificación de la embarcación a través de la cual se trasladan los bienes y/o mercancías por vía marítima.
    pub fn add_transporte_maritimo(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut TransporteMaritimo {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `cartaporte31:TransporteAereo` (opcional), si existe.
    ///
    /// Nodo condicional para registrar la información que permita la identificación del transporte aéreo por medio del cual se trasladan los bienes y/o mercancías.
    pub fn transporte_aereo(&self) -> Option<&TransporteAereo> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cartaporte31:TransporteAereo`, creándolo si no existe.
    pub fn transporte_aereo_mut(&mut self) -> &mut TransporteAereo {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cartaporte31:TransporteAereo`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para registrar la información que permita la identificación del transporte aéreo por medio del cual se trasladan los bienes y/o mercancías.
    pub fn add_transporte_aereo(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut TransporteAereo {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `cartaporte31:TransporteFerroviario` (opcional), si existe.
    ///
    /// Nodo condicional para registrar la información que permita la identificación del carro o contenedor en el que se trasladan los bienes y/o mercancías por vía férrea.
    pub fn transporte_ferroviario(&self) -> Option<&TransporteFerroviario> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cartaporte31:TransporteFerroviario`, creándolo si no existe.
    pub fn transporte_ferroviario_mut(&mut self) -> &mut TransporteFerroviario {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cartaporte31:TransporteFerroviario`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para registrar la información que permita la identificación del carro o contenedor en el que se trasladan los bienes y/o mercancías por vía férrea.
    pub fn add_transporte_ferroviario(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut TransporteFerroviario {
        ElementChildren::single_child_with(self, attributes)
    }
}

static MERCANCIAS_ATTRIBUTES: [AttributeSpec; 6] = [
    AttributeSpec {
        name: "PesoBrutoTotal",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(3),
            min_inclusive: Some("0.001"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la suma del peso bruto total estimado de los bienes y/o mercancías que se trasladan en los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "UnidadPeso",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_ClaveUnidadPeso"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la clave de la unidad de medida estandarizada del peso de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "PesoNetoTotal",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(3),
            min_inclusive: Some("0.001"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar la suma de los valores indicados en el atributo “PesoNeto” del nodo “DetalleMercancia”.",
    },
    AttributeSpec {
        name: "NumTotalMercancias",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:int",
            min_inclusive: Some("1"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el número total de los bienes y/o mercancías que se trasladan en los distintos medios de transporte, identificándose por cada nodo \"Mercancia\" registrado en el complemento.",
    },
    AttributeSpec {
        name: "CargoPorTasacion",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Importe"),
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,6})?"],
            fraction_digits: Some(6),
            min_inclusive: Some("0.000000"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el monto del importe pagado por la tasación de los bienes y/o mercancías que se trasladan vía aérea.",
    },
    AttributeSpec {
        name: "LogisticaInversaRecoleccionDevolucion",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["Sí"],
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar si se hace uso de alguno de los servicios de logística inversa, recolección o devolución para el traslado de los bienes y/o mercancías.",
    },
];

static MERCANCIAS_CHILDREN: [ChildSpec; 5] = [
    ChildSpec {
        name: "cartaporte31:Mercancia",
        min_occurs: 1,
        max_occurs: None,
        choice: None,
        element: &MERCANCIA_SPEC,
    },
    ChildSpec {
        name: "cartaporte31:Autotransporte",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &AUTOTRANSPORTE_SPEC,
    },
    ChildSpec {
        name: "cartaporte31:TransporteMaritimo",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &TRANSPORTE_MARITIMO_SPEC,
    },
    ChildSpec {
        name: "cartaporte31:TransporteAereo",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &TRANSPORTE_AEREO_SPEC,
    },
    ChildSpec {
        name: "cartaporte31:TransporteFerroviario",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &TRANSPORTE_FERROVIARIO_SPEC,
    },
];

static MERCANCIAS_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:Mercancias",
    namespace: NAMESPACE,
    rust_type: "Mercancias",
    documentation: "Nodo requerido para registrar la información de los bienes y/o mercancías que se trasladan en los distintos medios de transporte.",
    attributes: &MERCANCIAS_ATTRIBUTES,
    children: &MERCANCIAS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Mercancias>,
};

define_element! {
    /// Nodo `cartaporte31:FiguraTransporte` (Carta Porte 3.1).
    ///
    /// Nodo condicional para indicar los datos de la(s) figura(s) del transporte que interviene(n) en el traslado de los bienes y/o mercancías realizado a través de los distintos medios de transporte dentro del territorio nacional, cuando el dueño de dicho medio sea diferente del emisor del comprobante con el complemento Carta Porte.
    ///
    /// Se usa dentro de: [`CartaPorte`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cartaporte31:TiposFigura` | 1 o más | [`TiposFigura`] |
    pub struct FiguraTransporte = "cartaporte31:FiguraTransporte";
    order = [
        "cartaporte31:TiposFigura",
    ];
    spec = FIGURA_TRANSPORTE_SPEC, attributes = &[], children = &FIGURA_TRANSPORTE_CHILDREN;
}

impl FiguraTransporte {
    /// Agrega un nuevo nodo hijo `cartaporte31:TiposFigura` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para indicar los datos del(los) tipo(s) de figura(s) que participan en el traslado de los bienes y/o mercancías en los distintos medios de transporte.
    pub fn add_tipos_figura(&mut self, attributes: impl IntoAttributes) -> &mut TiposFigura {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cartaporte31:TiposFigura`, uno por cada conjunto de atributos.
    pub fn multi_tipos_figura<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_tipos_figura(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cartaporte31:TiposFigura`.
    pub fn iter_tipos_figura(&self) -> impl Iterator<Item = &TiposFigura> {
        self.node().elements::<TiposFigura>()
    }
}

static FIGURA_TRANSPORTE_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "cartaporte31:TiposFigura",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &TIPOS_FIGURA_SPEC,
}];

static FIGURA_TRANSPORTE_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:FiguraTransporte",
    namespace: NAMESPACE,
    rust_type: "FiguraTransporte",
    documentation: "Nodo condicional para indicar los datos de la(s) figura(s) del transporte que interviene(n) en el traslado de los bienes y/o mercancías realizado a través de los distintos medios de transporte dentro del territorio nacional, cuando el dueño de dicho medio sea diferente del emisor del comprobante con el complemento Carta Porte.",
    attributes: &[],
    children: &FIGURA_TRANSPORTE_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<FiguraTransporte>,
};

define_element! {
    /// Nodo `cartaporte31:RegimenAduaneroCCP` (Carta Porte 3.1).
    ///
    /// Nodo requerido para expresar el régimen aduanero al cual se destina el bien y/o mercancía.
    ///
    /// Se usa dentro de: [`RegimenesAduaneros`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `RegimenAduanero` | requerido | `catCartaPorte:c_RegimenAduanero` (catálogo) | Atributo requerido para expresar el tipo de régimen aplicado por la aduana a los bienes y/o mercancías de procedencia extranjera. |
    pub struct RegimenAduaneroCCP = "cartaporte31:RegimenAduaneroCCP";
    spec = REGIMEN_ADUANERO_CCP_SPEC, attributes = &REGIMEN_ADUANERO_CCP_ATTRIBUTES, children = &[];
}

static REGIMEN_ADUANERO_CCP_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "RegimenAduanero",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        type_name: Some("catCartaPorte:c_RegimenAduanero"),
        base: "xs:string",
        catalog: true,
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo requerido para expresar el tipo de régimen aplicado por la aduana a los bienes y/o mercancías de procedencia extranjera.",
}];

static REGIMEN_ADUANERO_CCP_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:RegimenAduaneroCCP",
    namespace: NAMESPACE,
    rust_type: "RegimenAduaneroCCP",
    documentation: "Nodo requerido para expresar el régimen aduanero al cual se destina el bien y/o mercancía.",
    attributes: &REGIMEN_ADUANERO_CCP_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<RegimenAduaneroCCP>,
};

define_element! {
    /// Nodo `cartaporte31:Ubicacion` (Carta Porte 3.1).
    ///
    /// Nodo requerido para registrar la ubicación que sirve para indicar el domicilio del origen y/o destino parcial o final, que tienen los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.
    ///
    /// Se usa dentro de: [`Ubicaciones`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TipoUbicacion` | requerido | `xs:string`; valores: `Origen`, `Destino` | Atributo requerido para precisar si el tipo de ubicación corresponde al origen o destino de las ubicaciones para el traslado de los bienes y/o mercancías en los distintos medios de transporte. |
    /// | `IDUbicacion` | opcional | `xs:string`; patrón `(OR\|DE)[0-9]{6}` | Atributo condicional para registrar una clave que sirva para identificar el punto de salida o entrada de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte, la cual estará integrada de la siguiente forma: para origen el acrónimo “OR” o para destino el acrónimo “DE” seguido de 6 dígitos numéricos asignados por el contribuyente que emite el comprobante para su identificación. |
    /// | `RFCRemitenteDestinatario` | requerido | `tdCFDI:t_RFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z&Ñ]{3,4}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[A-Z0-9]{2}[0-9A]` | Atributo requerido para registrar el RFC del remitente o destinatario de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte. |
    /// | `NombreRemitenteDestinatario` | opcional | `xs:string`; longitud de 1 a 254; patrón `[^\|]{1,254}` | Atributo opcional para registrar el nombre del remitente o destinatario de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte. |
    /// | `NumRegIdTrib` | opcional | `xs:string`; longitud de 6 a 40; patrón `[^\|]{6,40}` | Atributo condicional para registrar el número de identificación o registro fiscal del país de residencia, para los efectos fiscales del remitente o destinatario de los bienes y/o mercancías que se trasladan cuando se trate de residentes en el extranjero. |
    /// | `ResidenciaFiscal` | opcional | `catCFDI:c_Pais` (catálogo) | Atributo condicional para registrar la clave del país de residencia para efectos fiscales del remitente o destinatario de los bienes y/o mercancías, conforme el catálogo de CFDI c\_Pais publicado en el portal del SAT en Internet de acuerdo a la especificación ISO 3166-1. |
    /// | `NumEstacion` | opcional | `catCartaPorte:c_Estaciones` (catálogo) | Atributo condicional para registrar la clave de la estación de origen o destino para el traslado de los bienes y/o mercancías que se realiza a través de los distintos medios de transporte, esto de acuerdo al valor de la columna “Clave identificación” del catálogo c\_Estaciones del complemento Carta Porte que permita asociarla al tipo de transporte. |
    /// | `NombreEstacion` | opcional | `xs:string`; longitud de 1 a 50; patrón `[^\|]{1,50}` | Atributo condicional para registrar el nombre de la estación de origen o destino por la que se pasa para efectuar el traslado de los bienes y/o mercancías a través de los distintos medios de transporte, conforme al catálogo c\_Estaciones del complemento Carta Porte. |
    /// | `NavegacionTrafico` | opcional | `xs:string`; valores: `Altura`, `Cabotaje` | Atributo condicional para registrar el tipo de puerto de origen o destino en el cual se documentan los bienes y/o mercancías que se trasladan vía marítima. |
    /// | `FechaHoraSalidaLlegada` | requerido | `tdCFDI:t_FechaH` (`xs:dateTime`); patrón `(20[1-9][0-9])-(0[1-9]\|1[0-2])-(0[1-9]\|[12][0-9]\|3[01])T(([01][0-9]\|2[0-3]):[0-5][0-9]:[0-5][0-9])` | Atributo requerido para registrar la fecha y hora estimada en la que salen o llegan los bienes y/o mercancías de origen o al destino, respectivamente. Se expresa en la forma AAAA-MM-DDThh:mm:ss. |
    /// | `TipoEstacion` | opcional | `catCartaPorte:c_TipoEstacion` (catálogo) | Atributo condicional para registrar el tipo de estación por el que pasan los bienes y/o mercancías durante su traslado a través de los distintos medios de transporte. |
    /// | `DistanciaRecorrida` | opcional | `xs:decimal`; mínimo `0.01`; máximo `99999` | Atributo condicional para registrar en kilómetros la distancia recorrida entre la ubicación de origen y la de destino parcial o final, por los distintos medios de transporte que trasladan los bienes y/o mercancías. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cartaporte31:Domicilio` | opcional | [`Domicilio`] |
    pub struct Ubicacion = "cartaporte31:Ubicacion";
    order = [
        "cartaporte31:Domicilio",
    ];
    spec = UBICACION_SPEC, attributes = &UBICACION_ATTRIBUTES, children = &UBICACION_CHILDREN;
}

impl Ubicacion {
    /// Nodo hijo `cartaporte31:Domicilio` (opcional), si existe.
    ///
    /// Nodo condicional para registrar información del domicilio de origen y/o destino de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.
    pub fn domicilio(&self) -> Option<&Domicilio> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cartaporte31:Domicilio`, creándolo si no existe.
    pub fn domicilio_mut(&mut self) -> &mut Domicilio {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cartaporte31:Domicilio`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para registrar información del domicilio de origen y/o destino de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.
    pub fn add_domicilio(&mut self, attributes: impl IntoAttributes) -> &mut Domicilio {
        ElementChildren::single_child_with(self, attributes)
    }
}

static UBICACION_ATTRIBUTES: [AttributeSpec; 12] = [
    AttributeSpec {
        name: "TipoUbicacion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["Origen", "Destino"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para precisar si el tipo de ubicación corresponde al origen o destino de las ubicaciones para el traslado de los bienes y/o mercancías en los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "IDUbicacion",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["(OR|DE)[0-9]{6}"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar una clave que sirva para identificar el punto de salida o entrada de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte, la cual estará integrada de la siguiente forma: para origen el acrónimo “OR” o para destino el acrónimo “DE” seguido de 6 dígitos numéricos asignados por el contribuyente que emite el comprobante para su identificación.",
    },
    AttributeSpec {
        name: "RFCRemitenteDestinatario",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_RFC"),
            base: "xs:string",
            patterns: &[
                "[A-Z&Ñ]{3,4}[0-9]{2}(0[1-9]|1[012])(0[1-9]|[12][0-9]|3[01])[A-Z0-9]{2}[0-9A]",
            ],
            min_length: Some(12),
            max_length: Some(13),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el RFC del remitente o destinatario de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "NombreRemitenteDestinatario",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,254}"],
            min_length: Some(1),
            max_length: Some(254),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar el nombre del remitente o destinatario de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "NumRegIdTrib",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{6,40}"],
            min_length: Some(6),
            max_length: Some(40),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar el número de identificación o registro fiscal del país de residencia, para los efectos fiscales del remitente o destinatario de los bienes y/o mercancías que se trasladan cuando se trate de residentes en el extranjero.",
    },
    AttributeSpec {
        name: "ResidenciaFiscal",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Pais"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar la clave del país de residencia para efectos fiscales del remitente o destinatario de los bienes y/o mercancías, conforme el catálogo de CFDI c_Pais publicado en el portal del SAT en Internet de acuerdo a la especificación ISO 3166-1.",
    },
    AttributeSpec {
        name: "NumEstacion",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_Estaciones"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar la clave de la estación de origen o destino para el traslado de los bienes y/o mercancías que se realiza a través de los distintos medios de transporte, esto de acuerdo al valor de la columna “Clave identificación” del catálogo c_Estaciones del complemento Carta Porte que permita asociarla al tipo de transporte.",
    },
    AttributeSpec {
        name: "NombreEstacion",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,50}"],
            min_length: Some(1),
            max_length: Some(50),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar el nombre de la estación de origen o destino por la que se pasa para efectuar el traslado de los bienes y/o mercancías a través de los distintos medios de transporte, conforme al catálogo c_Estaciones del complemento Carta Porte.",
    },
    AttributeSpec {
        name: "NavegacionTrafico",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["Altura", "Cabotaje"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar el tipo de puerto de origen o destino en el cual se documentan los bienes y/o mercancías que se trasladan vía marítima.",
    },
    AttributeSpec {
        name: "FechaHoraSalidaLlegada",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_FechaH"),
            base: "xs:dateTime",
            patterns: &[
                "(20[1-9][0-9])-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T(([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9])",
            ],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la fecha y hora estimada en la que salen o llegan los bienes y/o mercancías de origen o al destino, respectivamente. Se expresa en la forma AAAA-MM-DDThh:mm:ss.",
    },
    AttributeSpec {
        name: "TipoEstacion",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_TipoEstacion"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar el tipo de estación por el que pasan los bienes y/o mercancías durante su traslado a través de los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "DistanciaRecorrida",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            min_inclusive: Some("0.01"),
            max_inclusive: Some("99999"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar en kilómetros la distancia recorrida entre la ubicación de origen y la de destino parcial o final, por los distintos medios de transporte que trasladan los bienes y/o mercancías.",
    },
];

static UBICACION_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "cartaporte31:Domicilio",
    min_occurs: 0,
    max_occurs: Some(1),
    choice: None,
    element: &DOMICILIO_SPEC,
}];

static UBICACION_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:Ubicacion",
    namespace: NAMESPACE,
    rust_type: "Ubicacion",
    documentation: "Nodo requerido para registrar la ubicación que sirve para indicar el domicilio del origen y/o destino parcial o final, que tienen los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.",
    attributes: &UBICACION_ATTRIBUTES,
    children: &UBICACION_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Ubicacion>,
};

define_element! {
    /// Nodo `cartaporte31:Mercancia` (Carta Porte 3.1).
    ///
    /// Nodo requerido para registrar detalladamente la información de los bienes y/o mercancías que se trasladan en los distintos medios de transporte.
    ///
    /// Se usa dentro de: [`Mercancias`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `BienesTransp` | requerido | `catCartaPorte:c_ClaveProdServCP` (catálogo) | Atributo requerido para registrar la clave de producto de los bienes y/o mercancías que se trasladan en los distintos medios de transporte. |
    /// | `ClaveSTCC` | opcional | `xs:string`; longitud de 6 a 7; patrón `[0-9\|]{6,7}` | Atributo opcional para expresar la clave de producto de la STCC (por sus siglas en inglés, Standard Transportation Commodity Code), cuando el medio de transporte utilizado para el traslado de los bienes y/o mercancías sea ferroviario. |
    /// | `Descripcion` | requerido | `xs:string`; longitud de 1 a 1000; patrón `[^\|]{1,1000}` | Atributo requerido para detallar las características de los bienes y/o mercancías que se trasladan en los distintos medios de transporte. |
    /// | `Cantidad` | requerido | `xs:decimal`; hasta 6 decimales; mínimo `0.000001` | Atributo requerido para expresar la cantidad total de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte. |
    /// | `ClaveUnidad` | requerido | `catCFDI:c_ClaveUnidad` (catálogo) | Atributo requerido para registrar la clave de la unidad de medida estandarizada aplicable para la cantidad de los bienes y/o mercancías que se trasladan en los distintos medios de transporte. La unidad debe corresponder con la descripción de los bienes y/o mercancías registrados. |
    /// | `Unidad` | opcional | `xs:string`; longitud de 1 a 20; patrón `[^\|]{1,20}` | Atributo opcional para registrar la unidad de medida propia para la cantidad de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte. La unidad debe corresponder con la descripción de los bienes y/o mercancías. |
    /// | `Dimensiones` | opcional | `xs:string`; patrón `([0-9]{1,3}[/]){2}([0-9]{1,3})(cm\|plg)` | Atributo opcional para expresar las medidas del empaque de los bienes y/o mercancías que se trasladan en los distintos medios de transporte. Se debe registrar la longitud, la altura y la anchura en centímetros o en pulgadas, separados dichos valores con una diagonal, i.e. 30/40/30cm. |
    /// | `MaterialPeligroso` | opcional | `xs:string`; valores: `Sí`, `No` | Atributo condicional para precisar que los bienes y/o mercancías que se trasladan son considerados o clasificados como material peligroso. |
    /// | `CveMaterialPeligroso` | opcional | `catCartaPorte:c_MaterialPeligroso` (catálogo) | Atributo condicional para indicar la clave del tipo de material peligroso que se transporta de acuerdo a la NOM-002-SCT/2011. |
    /// | `Embalaje` | opcional | `catCartaPorte:c_TipoEmbalaje` (catálogo) | Atributo condicional para precisar la clave del tipo de embalaje que se requiere para transportar el material o residuo peligroso. |
    /// | `DescripEmbalaje` | opcional | `xs:string`; longitud de 1 a 100; patrón `[^\|]{1,100}` | Atributo opcional para expresar la descripción del embalaje de los bienes y/o mercancías que se trasladan y que se consideran material o residuo peligroso. |
    /// | `SectorCOFEPRIS` | opcional | `catCartaPorte:c_SectorCOFEPRIS` (catálogo) | Atributo opcional para expresar la clasificación del producto que se traslada a través de los distintos medios de transporte y que debe contar con autorización por la autoridad correspondiente. |
    /// | `NombreIngredienteActivo` | opcional | `xs:string`; longitud de 1 a 1000; patrón `[^\|]{1,1000}` | Atributo condicional para expresar el nombre común del ingrediente activo de los precursores, químicos de uso dual, plaguicidas o fertilizantes que se trasladan a través de los distintos medios de transporte. |
    /// | `NomQuimico` | opcional | `xs:string`; longitud de 1 a 150; patrón `[^\|]{1,150}` | Atributo condicional para expresar el nombre de la sustancia activa de los precursores, químicos de uso dual o sustancias tóxicas que se traslada a través de los distintos medios de transporte. |
    /// | `DenominacionGenericaProd` | opcional | `xs:string`; longitud de 1 a 50; patrón `[^\|]{1,50}` | Atributo condicional para expresar el fármaco o la sustancia activa del medicamento, psicotrópico o estupefaciente que se traslada a través de los distintos medios de transporte. |
    /// | `DenominacionDistintivaProd` | opcional | `xs:string`; longitud de 1 a 50; patrón `[^\|]{1,50}` | Atributo condicional para expresar la marca con la que se comercializa el producto o nombre que le asigna el laboratorio o fabricante a sus especialidades farmacéuticas con el fin de distinguirlas de otras similares del medicamento, psicotrópico o estupefaciente que se traslada a través de los distintos medios de transporte. |
    /// | `Fabricante` | opcional | `xs:string`; longitud de 1 a 240; patrón `[^\|]{1,240}` | Atributo condicional para expresar el nombre o razón social del establecimiento que realiza la fabricación o manufactura del medicamento, precursor, químico de uso dual, psicotrópico o estupefaciente que se traslada a través de los distintos medios de transporte. |
    /// | `FechaCaducidad` | opcional | `tdCFDI:t_Fecha` (`xs:date`); patrón `((19\|20)[0-9][0-9])-(0[1-9]\|1[0-2])-(0[1-9]\|[12][0-9]\|3[01])` | Atributo condicional para registrar la fecha de caducidad del medicamento, psicotrópico o estupefaciente; o para expresar la fecha de reanálisis del precursor o químico de uso dual que se traslada a través de los distintos medios de transporte. Se expresa en la forma AAAA-MM-DD. |
    /// | `LoteMedicamento` | opcional | `xs:string`; longitud de 1 a 10; patrón `[^\|]{1,10}` | Atributo condicional para expresar la denominación que identifica y confiere trazabilidad del medicamento, precursor, químico de uso dual, psicotrópico o estupefaciente elaborado en un ciclo de producción, bajo condiciones equivalentes de operación y durante un periodo. |
    /// | `FormaFarmaceutica` | opcional | `catCartaPorte:c_FormaFarmaceutica` (catálogo) | Atributo condicional para expresar la forma farmacéutica o mezcla del medicamento, precursor, químico de uso dual, psicotrópico o estupefaciente que presenta ciertas características físicas para su adecuada dosificación, conservación y administración. |
    /// | `CondicionesEspTransp` | opcional | `catCartaPorte:c_CondicionesEspeciales` (catálogo) | Atributo condicional para expresar la condición en la cual es necesario mantener el medicamento, precursor, químico de uso dual, psicotrópicos o estupefacientes durante el traslado y almacenamiento. |
    /// | `RegistroSanitarioFolioAutorizacion` | opcional | `xs:string`; longitud de 1 a 15; patrón `[^\|]{1,15}` | Atributo condicional para expresar el registro sanitario o folio de autorización con el que cuenta la empresa para el traslado del medicamento, psicotrópico o estupefaciente. |
    /// | `PermisoImportacion` | opcional | `xs:string`; longitud de 1 a 6; patrón `[^\|]{1,6}` | Atributo condicional para registrar el folio del permiso de importación con el que cuenta el medicamento, precursor, químico de uso dual, psicotrópico o estupefaciente. |
    /// | `FolioImpoVUCEM` | opcional | `xs:string`; longitud de 1 a 25; patrón `[^\|]{1,25}` | Atributo condicional para registrar el número de folio de importación VUCEM para la identificación del documento, para el traslado de medicamentos, precursores o químicos de uso dual, sustancias tóxicas, plaguicidas o fertilizantes. |
    /// | `NumCAS` | opcional | `xs:string`; longitud de 1 a 15; patrón `[^\|]{1,15}` | Atributo condicional para expresar el número Chemical Abstracts Service (CAS) con el que se identifica el compuesto químico de la sustancia tóxica. |
    /// | `RazonSocialEmpImp` | opcional | `xs:string`; longitud de 1 a 80; patrón `[^\|]{1,80}` | Atributo condicional para expresar el nombre o razón social de la empresa importadora de las sustancias tóxicas. |
    /// | `NumRegSanPlagCOFEPRIS` | opcional | `xs:string`; longitud de 1 a 60; patrón `[^\|]{1,60}` | Atributo condicional para expresar el número de registro sanitario para plaguicidas o fertilizantes cuya importación, comercialización y uso están permitidos en México, mismo que emite la Comisión Intersecretarial para el Control del Proceso y Uso de Plaguicidas, Fertilizantes y Sustancias Tóxicas (CICLOPLAFEST). |
    /// | `DatosFabricante` | opcional | `xs:string`; longitud de 1 a 600; patrón `[^\|]{1,600}` | Atributo condicional para registrar el país y nombre o razón social de quien produce o fabrica el ingrediente activo del plaguicida o fertilizante. |
    /// | `DatosFormulador` | opcional | `xs:string`; longitud de 1 a 600; patrón `[^\|]{1,600}` | Atributo condicional para registrar el país y nombre o razón social de quien formula el ingrediente activo del plaguicida o fertilizante. |
    /// | `DatosMaquilador` | opcional | `xs:string`; longitud de 1 a 600; patrón `[^\|]{1,600}` | Atributo condicional para registrar el país y nombre o razón social de quien maquila el ingrediente activo del plaguicida o fertilizante. |
    /// | `UsoAutorizado` | opcional | `xs:string`; longitud de 1 a 1000; patrón `[^\|]{1,1000}` | Atributo condicional para registrar el uso autorizado del plaguicida o fertilizante de acuerdo a la regulación del país. |
    /// | `PesoEnKg` | requerido | `xs:decimal`; hasta 3 decimales; mínimo `0.001` | Atributo requerido para indicar en kilogramos el peso estimado de los bienes y/o mercancías que se trasladan en los distintos medios de transporte. |
    /// | `ValorMercancia` | opcional | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo condicional para expresar el monto del valor de los bienes y/o mercancías que se trasladan en los distintos medios de transporte, de acuerdo al valor mercado, al valor pactado en la contraprestación o bien al valor estimado que determine el contribuyente. |
    /// | `Moneda` | opcional | `catCFDI:c_Moneda` (catálogo) | Atributo condicional para identificar la clave de la moneda utilizada para expresar el valor de los bienes y/o mercancías que se trasladan en los distintos medios de transporte. Cuando se usa moneda nacional se registra MXN, de acuerdo a la especificación ISO 4217. |
    /// | `FraccionArancelaria` | opcional | `catComExt:c_FraccionArancelaria` (catálogo) | Atributo opcional que sirve para expresar la clave de la fracción arancelaria que corresponde con la descripción de los bienes y/o mercancías que se trasladan en los distintos medios de transporte. |
    /// | `UUIDComercioExt` | opcional | `xs:string`; patrón `[a-f0-9A-F]{8}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{12}` | Atributo opcional para expresar el folio fiscal (UUID) del comprobante de comercio exterior que se relaciona. |
    /// | `TipoMateria` | opcional | `catCartaPorte:c_TipoMateria` (catálogo) | Atributo condicional para expresar el estado de la materia o producto al realizar una operación de comercio exterior a través de los distintos medios de transporte. |
    /// | `DescripcionMateria` | opcional | `xs:string`; longitud de 1 a 50; patrón `[^\|]{1,50}` | Atributo condicional para expresar la descripción del estado de la materia o producto al realizar una operación de comercio exterior a través de los distintos medios de transporte. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cartaporte31:DocumentacionAduanera` | 0 o más | [`DocumentacionAduanera`] |
    /// | `cartaporte31:GuiasIdentificacion` | 0 o más | [`GuiasIdentificacion`] |
    /// | `cartaporte31:CantidadTransporta` | 0 o más | [`CantidadTransporta`] |
    /// | `cartaporte31:DetalleMercancia` | opcional | [`DetalleMercancia`] |
    pub struct Mercancia = "cartaporte31:Mercancia";
    order = [
        "cartaporte31:DocumentacionAduanera",
        "cartaporte31:GuiasIdentificacion",
        "cartaporte31:CantidadTransporta",
        "cartaporte31:DetalleMercancia",
    ];
    spec = MERCANCIA_SPEC, attributes = &MERCANCIA_ATTRIBUTES, children = &MERCANCIA_CHILDREN;
}

impl Mercancia {
    /// Agrega un nuevo nodo hijo `cartaporte31:DocumentacionAduanera` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para registrar la información del(los) documento(s) aduanero(s) que se encuentra(n) asociado(s) al traslado de los bienes y/o mercancías por los distintos medios de transporte de procedencia extranjera para acreditar la legal estancia o tenencia durante su traslado en territorio nacional.
    pub fn add_documentacion_aduanera(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut DocumentacionAduanera {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cartaporte31:DocumentacionAduanera`, uno por cada conjunto de atributos.
    pub fn multi_documentacion_aduanera<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_documentacion_aduanera(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cartaporte31:DocumentacionAduanera`.
    pub fn iter_documentacion_aduanera(&self) -> impl Iterator<Item = &DocumentacionAduanera> {
        self.node().elements::<DocumentacionAduanera>()
    }

    /// Agrega un nuevo nodo hijo `cartaporte31:GuiasIdentificacion` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para registrar la información del(los) número(s) de guía(s) que se encuentre(n) asociado(s) al(los) paquete(s) que se traslada(n) dentro del territorio nacional.
    pub fn add_guias_identificacion(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut GuiasIdentificacion {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cartaporte31:GuiasIdentificacion`, uno por cada conjunto de atributos.
    pub fn multi_guias_identificacion<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_guias_identificacion(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cartaporte31:GuiasIdentificacion`.
    pub fn iter_guias_identificacion(&self) -> impl Iterator<Item = &GuiasIdentificacion> {
        self.node().elements::<GuiasIdentificacion>()
    }

    /// Agrega un nuevo nodo hijo `cartaporte31:CantidadTransporta` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para registrar la cantidad de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte, que será captada o distribuida en distintos puntos, a fin de identificar el punto de origen y destino correspondiente.
    pub fn add_cantidad_transporta(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut CantidadTransporta {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cartaporte31:CantidadTransporta`, uno por cada conjunto de atributos.
    pub fn multi_cantidad_transporta<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_cantidad_transporta(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cartaporte31:CantidadTransporta`.
    pub fn iter_cantidad_transporta(&self) -> impl Iterator<Item = &CantidadTransporta> {
        self.node().elements::<CantidadTransporta>()
    }

    /// Nodo hijo `cartaporte31:DetalleMercancia` (opcional), si existe.
    ///
    /// Nodo condicional para registrar especificaciones de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.
    pub fn detalle_mercancia(&self) -> Option<&DetalleMercancia> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cartaporte31:DetalleMercancia`, creándolo si no existe.
    pub fn detalle_mercancia_mut(&mut self) -> &mut DetalleMercancia {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cartaporte31:DetalleMercancia`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para registrar especificaciones de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.
    pub fn add_detalle_mercancia(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut DetalleMercancia {
        ElementChildren::single_child_with(self, attributes)
    }
}

static MERCANCIA_ATTRIBUTES: [AttributeSpec; 38] = [
    AttributeSpec {
        name: "BienesTransp",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_ClaveProdServCP"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la clave de producto de los bienes y/o mercancías que se trasladan en los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "ClaveSTCC",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[0-9|]{6,7}"],
            min_length: Some(6),
            max_length: Some(7),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar la clave de producto de la STCC (por sus siglas en inglés, Standard Transportation Commodity Code), cuando el medio de transporte utilizado para el traslado de los bienes y/o mercancías sea ferroviario.",
    },
    AttributeSpec {
        name: "Descripcion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,1000}"],
            min_length: Some(1),
            max_length: Some(1000),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para detallar las características de los bienes y/o mercancías que se trasladan en los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "Cantidad",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(6),
            min_inclusive: Some("0.000001"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la cantidad total de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "ClaveUnidad",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_ClaveUnidad"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la clave de la unidad de medida estandarizada aplicable para la cantidad de los bienes y/o mercancías que se trasladan en los distintos medios de transporte. La unidad debe corresponder con la descripción de los bienes y/o mercancías registrados.",
    },
    AttributeSpec {
        name: "Unidad",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,20}"],
            min_length: Some(1),
            max_length: Some(20),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar la unidad de medida propia para la cantidad de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte. La unidad debe corresponder con la descripción de los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "Dimensiones",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["([0-9]{1,3}[/]){2}([0-9]{1,3})(cm|plg)"],
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar las medidas del empaque de los bienes y/o mercancías que se trasladan en los distintos medios de transporte. Se debe registrar la longitud, la altura y la anchura en centímetros o en pulgadas, separados dichos valores con una diagonal, i.e. 30/40/30cm.",
    },
    AttributeSpec {
        name: "MaterialPeligroso",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            enumeration: &["Sí", "No"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para precisar que los bienes y/o mercancías que se trasladan son considerados o clasificados como material peligroso.",
    },
    AttributeSpec {
        name: "CveMaterialPeligroso",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_MaterialPeligroso"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para indicar la clave del tipo de material peligroso que se transporta de acuerdo a la NOM-002-SCT/2011.",
    },
    AttributeSpec {
        name: "Embalaje",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_TipoEmbalaje"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para precisar la clave del tipo de embalaje que se requiere para transportar el material o residuo peligroso.",
    },
    AttributeSpec {
        name: "DescripEmbalaje",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,100}"],
            min_length: Some(1),
            max_length: Some(100),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar la descripción del embalaje de los bienes y/o mercancías que se trasladan y que se consideran material o residuo peligroso.",
    },
    AttributeSpec {
        name: "SectorCOFEPRIS",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_SectorCOFEPRIS"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar la clasificación del producto que se traslada a través de los distintos medios de transporte y que debe contar con autorización por la autoridad correspondiente.",
    },
    AttributeSpec {
        name: "NombreIngredienteActivo",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,1000}"],
            min_length: Some(1),
            max_length: Some(1000),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el nombre común del ingrediente activo de los precursores, químicos de uso dual, plaguicidas o fertilizantes que se trasladan a través de los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "NomQuimico",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,150}"],
            min_length: Some(1),
            max_length: Some(150),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el nombre de la sustancia activa de los precursores, químicos de uso dual o sustancias tóxicas que se traslada a través de los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "DenominacionGenericaProd",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,50}"],
            min_length: Some(1),
            max_length: Some(50),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el fármaco o la sustancia activa del medicamento, psicotrópico o estupefaciente que se traslada a través de los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "DenominacionDistintivaProd",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,50}"],
            min_length: Some(1),
            max_length: Some(50),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar la marca con la que se comercializa el producto o nombre que le asigna el laboratorio o fabricante a sus especialidades farmacéuticas con el fin de distinguirlas de otras similares del medicamento, psicotrópico o estupefaciente que se traslada a través de los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "Fabricante",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,240}"],
            min_length: Some(1),
            max_length: Some(240),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el nombre o razón social del establecimiento que realiza la fabricación o manufactura del medicamento, precursor, químico de uso dual, psicotrópico o estupefaciente que se traslada a través de los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "FechaCaducidad",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Fecha"),
            base: "xs:date",
            patterns: &["((19|20)[0-9][0-9])-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar la fecha de caducidad del medicamento, psicotrópico o estupefaciente; o para expresar la fecha de reanálisis del precursor o químico de uso dual que se traslada a través de los distintos medios de transporte. Se expresa en la forma AAAA-MM-DD.",
    },
    AttributeSpec {
        name: "LoteMedicamento",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,10}"],
            min_length: Some(1),
            max_length: Some(10),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar la denominación que identifica y confiere trazabilidad del medicamento, precursor, químico de uso dual, psicotrópico o estupefaciente elaborado en un ciclo de producción, bajo condiciones equivalentes de operación y durante un periodo.",
    },
    AttributeSpec {
        name: "FormaFarmaceutica",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_FormaFarmaceutica"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar la forma farmacéutica o mezcla del medicamento, precursor, químico de uso dual, psicotrópico o estupefaciente que presenta ciertas características físicas para su adecuada dosificación, conservación y administración.",
    },
    AttributeSpec {
        name: "CondicionesEspTransp",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_CondicionesEspeciales"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar la condición en la cual es necesario mantener el medicamento, precursor, químico de uso dual, psicotrópicos o estupefacientes durante el traslado y almacenamiento.",
    },
    AttributeSpec {
        name: "RegistroSanitarioFolioAutorizacion",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,15}"],
            min_length: Some(1),
            max_length: Some(15),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el registro sanitario o folio de autorización con el que cuenta la empresa para el traslado del medicamento, psicotrópico o estupefaciente.",
    },
    AttributeSpec {
        name: "PermisoImportacion",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,6}"],
            min_length: Some(1),
            max_length: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar el folio del permiso de importación con el que cuenta el medicamento, precursor, químico de uso dual, psicotrópico o estupefaciente.",
    },
    AttributeSpec {
        name: "FolioImpoVUCEM",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,25}"],
            min_length: Some(1),
            max_length: Some(25),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar el número de folio de importación VUCEM para la identificación del documento, para el traslado de medicamentos, precursores o químicos de uso dual, sustancias tóxicas, plaguicidas o fertilizantes.",
    },
    AttributeSpec {
        name: "NumCAS",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,15}"],
            min_length: Some(1),
            max_length: Some(15),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el número Chemical Abstracts Service (CAS) con el que se identifica el compuesto químico de la sustancia tóxica.",
    },
    AttributeSpec {
        name: "RazonSocialEmpImp",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,80}"],
            min_length: Some(1),
            max_length: Some(80),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el nombre o razón social de la empresa importadora de las sustancias tóxicas.",
    },
    AttributeSpec {
        name: "NumRegSanPlagCOFEPRIS",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,60}"],
            min_length: Some(1),
            max_length: Some(60),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el número de registro sanitario para plaguicidas o fertilizantes cuya importación, comercialización y uso están permitidos en México, mismo que emite la Comisión Intersecretarial para el Control del Proceso y Uso de Plaguicidas, Fertilizantes y Sustancias Tóxicas (CICLOPLAFEST).",
    },
    AttributeSpec {
        name: "DatosFabricante",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,600}"],
            min_length: Some(1),
            max_length: Some(600),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar el país y nombre o razón social de quien produce o fabrica el ingrediente activo del plaguicida o fertilizante.",
    },
    AttributeSpec {
        name: "DatosFormulador",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,600}"],
            min_length: Some(1),
            max_length: Some(600),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar el país y nombre o razón social de quien formula el ingrediente activo del plaguicida o fertilizante.",
    },
    AttributeSpec {
        name: "DatosMaquilador",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,600}"],
            min_length: Some(1),
            max_length: Some(600),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar el país y nombre o razón social de quien maquila el ingrediente activo del plaguicida o fertilizante.",
    },
    AttributeSpec {
        name: "UsoAutorizado",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,1000}"],
            min_length: Some(1),
            max_length: Some(1000),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar el uso autorizado del plaguicida o fertilizante de acuerdo a la regulación del país.",
    },
    AttributeSpec {
        name: "PesoEnKg",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(3),
            min_inclusive: Some("0.001"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para indicar en kilogramos el peso estimado de los bienes y/o mercancías que se trasladan en los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "ValorMercancia",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Importe"),
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,6})?"],
            fraction_digits: Some(6),
            min_inclusive: Some("0.000000"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el monto del valor de los bienes y/o mercancías que se trasladan en los distintos medios de transporte, de acuerdo al valor mercado, al valor pactado en la contraprestación o bien al valor estimado que determine el contribuyente.",
    },
    AttributeSpec {
        name: "Moneda",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Moneda"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para identificar la clave de la moneda utilizada para expresar el valor de los bienes y/o mercancías que se trasladan en los distintos medios de transporte. Cuando se usa moneda nacional se registra MXN, de acuerdo a la especificación ISO 4217.",
    },
    AttributeSpec {
        name: "FraccionArancelaria",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catComExt:c_FraccionArancelaria"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que sirve para expresar la clave de la fracción arancelaria que corresponde con la descripción de los bienes y/o mercancías que se trasladan en los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "UUIDComercioExt",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &[
                "[a-f0-9A-F]{8}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{12}",
            ],
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el folio fiscal (UUID) del comprobante de comercio exterior que se relaciona.",
    },
    AttributeSpec {
        name: "TipoMateria",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_TipoMateria"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el estado de la materia o producto al realizar una operación de comercio exterior a través de los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "DescripcionMateria",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,50}"],
            min_length: Some(1),
            max_length: Some(50),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar la descripción del estado de la materia o producto al realizar una operación de comercio exterior a través de los distintos medios de transporte.",
    },
];

static MERCANCIA_CHILDREN: [ChildSpec; 4] = [
    ChildSpec {
        name: "cartaporte31:DocumentacionAduanera",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &DOCUMENTACION_ADUANERA_SPEC,
    },
    ChildSpec {
        name: "cartaporte31:GuiasIdentificacion",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &GUIAS_IDENTIFICACION_SPEC,
    },
    ChildSpec {
        name: "cartaporte31:CantidadTransporta",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &CANTIDAD_TRANSPORTA_SPEC,
    },
    ChildSpec {
        name: "cartaporte31:DetalleMercancia",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &DETALLE_MERCANCIA_SPEC,
    },
];

static MERCANCIA_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:Mercancia",
    namespace: NAMESPACE,
    rust_type: "Mercancia",
    documentation: "Nodo requerido para registrar detalladamente la información de los bienes y/o mercancías que se trasladan en los distintos medios de transporte.",
    attributes: &MERCANCIA_ATTRIBUTES,
    children: &MERCANCIA_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Mercancia>,
};

define_element! {
    /// Nodo `cartaporte31:Autotransporte` (Carta Porte 3.1).
    ///
    /// Nodo condicional para registrar la información que permita la identificación del autotransporte de carga, por medio del cual se trasladan los bienes y/o mercancías, que transitan a través de las carreteras del territorio nacional.
    ///
    /// Se usa dentro de: [`Mercancias`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `PermSCT` | requerido | `catCartaPorte:c_TipoPermiso` (catálogo) | Atributo requerido para registrar la clave del tipo de permiso proporcionado por la Secretaría de Infraestructura, Comunicaciones y Transportes (SICT) o la autoridad análoga, el cual debe corresponder con el tipo de autotransporte utilizado para el traslado de los bienes y/o mercancías de acuerdo al catálogo correspondiente. |
    /// | `NumPermisoSCT` | requerido | `xs:string`; longitud de 1 a 50; patrón `[^\|]{1,50}` | Atributo requerido para registrar el número del permiso otorgado por la Secretaría de Infraestructura, Comunicaciones y Transportes (SICT) o la autoridad correspondiente, al autotransporte utilizado para el traslado de los bienes y/o mercancías. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cartaporte31:IdentificacionVehicular` | requerido | [`IdentificacionVehicular`] |
    /// | `cartaporte31:Seguros` | requerido | [`Seguros`] |
    /// | `cartaporte31:Remolques` | opcional | [`Remolques`] |
    pub struct Autotransporte = "cartaporte31:Autotransporte";
    order = [
        "cartaporte31:IdentificacionVehicular",
        "cartaporte31:Seguros",
        "cartaporte31:Remolques",
    ];
    spec = AUTOTRANSPORTE_SPEC, attributes = &AUTOTRANSPORTE_ATTRIBUTES, children = &AUTOTRANSPORTE_CHILDREN;
}

impl Autotransporte {
    /// Nodo hijo `cartaporte31:IdentificacionVehicular` (requerido), si existe.
    ///
    /// Nodo requerido para registrar los datos de identificación del autotransporte en el que se trasladan los bienes y/o mercancías.
    pub fn identificacion_vehicular(&self) -> Option<&IdentificacionVehicular> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cartaporte31:IdentificacionVehicular`, creándolo si no existe.
    pub fn identificacion_vehicular_mut(&mut self) -> &mut IdentificacionVehicular {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cartaporte31:IdentificacionVehicular`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para registrar los datos de identificación del autotransporte en el que se trasladan los bienes y/o mercancías.
    pub fn add_identificacion_vehicular(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut IdentificacionVehicular {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `cartaporte31:Seguros` (requerido), si existe.
    ///
    /// Nodo requerido para registrar los datos de las pólizas de seguro que cubren los riesgos en el traslado de los bienes y/o mercancías.
    pub fn seguros(&self) -> Option<&Seguros> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cartaporte31:Seguros`, creándolo si no existe.
    pub fn seguros_mut(&mut self) -> &mut Seguros {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cartaporte31:Seguros`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para registrar los datos de las pólizas de seguro que cubren los riesgos en el traslado de los bienes y/o mercancías.
    pub fn add_seguros(&mut self, attributes: impl IntoAttributes) -> &mut Seguros {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `cartaporte31:Remolques` (opcional), si existe.
    ///
    /// Nodo condicional para registrar los datos del(los) remolque(s) o semirremolque(s) que se adaptan al autotransporte para realizar el traslado de los bienes y/o mercancías.
    pub fn remolques(&self) -> Option<&Remolques> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cartaporte31:Remolques`, creándolo si no existe.
    pub fn remolques_mut(&mut self) -> &mut Remolques {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cartaporte31:Remolques`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para registrar los datos del(los) remolque(s) o semirremolque(s) que se adaptan al autotransporte para realizar el traslado de los bienes y/o mercancías.
    pub fn add_remolques(&mut self, attributes: impl IntoAttributes) -> &mut Remolques {
        ElementChildren::single_child_with(self, attributes)
    }
}

static AUTOTRANSPORTE_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "PermSCT",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_TipoPermiso"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la clave del tipo de permiso proporcionado por la Secretaría de Infraestructura, Comunicaciones y Transportes (SICT) o la autoridad análoga, el cual debe corresponder con el tipo de autotransporte utilizado para el traslado de los bienes y/o mercancías de acuerdo al catálogo correspondiente.",
    },
    AttributeSpec {
        name: "NumPermisoSCT",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,50}"],
            min_length: Some(1),
            max_length: Some(50),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el número del permiso otorgado por la Secretaría de Infraestructura, Comunicaciones y Transportes (SICT) o la autoridad correspondiente, al autotransporte utilizado para el traslado de los bienes y/o mercancías.",
    },
];

static AUTOTRANSPORTE_CHILDREN: [ChildSpec; 3] = [
    ChildSpec {
        name: "cartaporte31:IdentificacionVehicular",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &IDENTIFICACION_VEHICULAR_SPEC,
    },
    ChildSpec {
        name: "cartaporte31:Seguros",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &SEGUROS_SPEC,
    },
    ChildSpec {
        name: "cartaporte31:Remolques",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &REMOLQUES_SPEC,
    },
];

static AUTOTRANSPORTE_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:Autotransporte",
    namespace: NAMESPACE,
    rust_type: "Autotransporte",
    documentation: "Nodo condicional para registrar la información que permita la identificación del autotransporte de carga, por medio del cual se trasladan los bienes y/o mercancías, que transitan a través de las carreteras del territorio nacional.",
    attributes: &AUTOTRANSPORTE_ATTRIBUTES,
    children: &AUTOTRANSPORTE_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Autotransporte>,
};

define_element! {
    /// Nodo `cartaporte31:TransporteMaritimo` (Carta Porte 3.1).
    ///
    /// Nodo condicional para registrar la información que permita la identificación de la embarcación a través de la cual se trasladan los bienes y/o mercancías por vía marítima.
    ///
    /// Se usa dentro de: [`Mercancias`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `PermSCT` | opcional | `catCartaPorte:c_TipoPermiso` (catálogo) | Atributo opcional para registrar la clave del permiso proporcionado por la Secretaría de Infraestructura, Comunicaciones y Transportes (SICT), la cual debe corresponder con la embarcación que se está utilizando para el traslado de los bienes y/o mercancías, de acuerdo al catálogo correspondiente. |
    /// | `NumPermisoSCT` | opcional | `xs:string`; longitud de 1 a 30; patrón `[^\|]{1,30}` | Atributo opcional para registrar el número del permiso otorgado por la Secretaría de Infraestructura, Comunicaciones y Transportes (SICT), a la embarcación utilizada para el traslado de los bienes y/o mercancías. |
    /// | `NombreAseg` | opcional | `xs:string`; longitud de 3 a 50; patrón `[^\|]{3,50}` | Atributo opcional para registrar el nombre de la aseguradora que cubre la protección e indemnización por responsabilidad civil de la embarcación en el traslado de los bienes y/o mercancías. |
    /// | `NumPolizaSeguro` | opcional | `xs:string`; longitud de 3 a 30; patrón `[^\|]{3,30}` | Atributo opcional para registrar el número de póliza asignada por la aseguradora que cubre la protección e indemnización por responsabilidad civil de la embarcación en el traslado de los bienes y/o mercancías. |
    /// | `TipoEmbarcacion` | requerido | `catCartaPorte:c_ConfigMaritima` (catálogo) | Atributo requerido para registrar la clave de identificación del tipo de embarcación que es utilizado para trasladar los bienes y/o mercancías. |
    /// | `Matricula` | requerido | `xs:string`; longitud de 7 a 30; patrón `[^\|]{7,30}` | Atributo requerido para registrar el número de la matrícula o registro de la embarcación que es utilizada para transportar los bienes y/o mercancías. |
    /// | `NumeroOMI` | requerido | `xs:string`; patrón `IMO[0-9]{7}` | Atributo requerido para registrar el número de identificación asignado por la Organización Marítima Internacional, a la embarcación encargada de transportar los bienes y/o mercancías. |
    /// | `AnioEmbarcacion` | opcional | `xs:int`; patrón `(19[0-9]{2}\|20[0-9]{2})` | Atributo opcional para registrar el año de la embarcación en la que se transportan los bienes y/o mercancías. |
    /// | `NombreEmbarc` | opcional | `xs:string`; longitud de 1 a 50; patrón `[^\|]{1,50}` | Atributo opcional para registrar el nombre de la embarcación en la que se realiza el traslado de los bienes y/o mercancías. |
    /// | `NacionalidadEmbarc` | requerido | `catCFDI:c_Pais` (catálogo) | Atributo requerido para registrar la clave del país correspondiente a la nacionalidad de la embarcación que transporta los bienes y/o mercancías. |
    /// | `UnidadesDeArqBruto` | requerido | `xs:decimal`; hasta 3 decimales; mínimo `0.001` | Atributo requerido para registrar el valor de las unidades de arqueo bruto conforme a las medidas internacionales definidas por el ITC para cada tipo de buque o embarcación en la que se transportan los bienes y/o mercancías. |
    /// | `TipoCarga` | requerido | `catCartaPorte:c_ClaveTipoCarga` (catálogo) | Atributo requerido para especificar el tipo de carga en el cual se clasifican los bienes y/o mercancías que se transportan en la embarcación. |
    /// | `Eslora` | opcional | `xs:decimal`; hasta 2 decimales; mínimo `0.01` | Atributo opcional para registrar la longitud de eslora, definida en pies, con la que cuenta la embarcación o el buque en el que se transportan los bienes y/o mercancías. |
    /// | `Manga` | opcional | `xs:decimal`; hasta 2 decimales; mínimo `0.01` | Atributo opcional para registrar la longitud de manga, definida en pies, con la que cuenta la embarcación o el buque en el que se transportan los bienes y/o mercancías. |
    /// | `Calado` | opcional | `xs:decimal`; hasta 2 decimales; mínimo `0.01` | Atributo opcional para registrar la longitud del calado, definida en pies, con la que cuenta la embarcación o el buque en el que se transportan los bienes y/o mercancías. |
    /// | `Puntal` | opcional | `xs:decimal`; hasta 2 decimales; mínimo `0.01` | Atributo opcional para registrar la longitud del puntal, definida en pies, con la que cuenta la embarcación o el buque en el que se transportan los bienes y/o mercancías. |
    /// | `LineaNaviera` | opcional | `xs:string`; longitud de 3 a 50; patrón `[^\|]{3,50}` | Atributo opcional para registrar el nombre de la línea naviera autorizada de gestionar el traslado de los bienes y/o mercancías por vía marítima. |
    /// | `NombreAgenteNaviero` | requerido | `xs:string`; longitud de 1 a 100; patrón `[^\|]{1,100}` | Atributo requerido para registrar el nombre del agente naviero consignatario autorizado para gestionar el traslado de los bienes y/o mercancías por vía marítima. |
    /// | `NumAutorizacionNaviero` | requerido | `catCartaPorte:c_NumAutorizacionNaviero` (catálogo) | Atributo requerido para expresar el número de la autorización como agente naviero consignatario emitida por la autoridad correspondiente. |
    /// | `NumViaje` | opcional | `xs:string`; longitud de 1 a 30; patrón `[^\|]{1,30}` | Atributo opcional para registrar el número del viaje con el que se identifica el traslado de los bienes y/o mercancías en el buque o la embarcación. |
    /// | `NumConocEmbarc` | opcional | `xs:string`; longitud de 1 a 30; patrón `[^\|]{1,30}` | Atributo opcional para registrar el número de conocimiento de embarque con el que se identifica el traslado de los bienes y/o mercancías. |
    /// | `PermisoTempNavegacion` | opcional | `xs:string`; longitud de 1 a 19; patrón `[^\|]{1,19}` | Atributo condicional para registrar el permiso temporal de navegación de la embarcación o buque que transporta los bienes y/o mercancías. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cartaporte31:Contenedor` | 0 o más | [`ContenedorMaritimo`] |
    pub struct TransporteMaritimo = "cartaporte31:TransporteMaritimo";
    order = [
        "cartaporte31:Contenedor",
    ];
    spec = TRANSPORTE_MARITIMO_SPEC, attributes = &TRANSPORTE_MARITIMO_ATTRIBUTES, children = &TRANSPORTE_MARITIMO_CHILDREN;
}

impl TransporteMaritimo {
    /// Agrega un nuevo nodo hijo `cartaporte31:Contenedor` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para registrar los datos del contenedor en el que se transportan los bienes y/o mercancías.
    pub fn add_contenedor(&mut self, attributes: impl IntoAttributes) -> &mut ContenedorMaritimo {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cartaporte31:Contenedor`, uno por cada conjunto de atributos.
    pub fn multi_contenedor<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_contenedor(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cartaporte31:Contenedor`.
    pub fn iter_contenedor(&self) -> impl Iterator<Item = &ContenedorMaritimo> {
        self.node().elements::<ContenedorMaritimo>()
    }
}

static TRANSPORTE_MARITIMO_ATTRIBUTES: [AttributeSpec; 22] = [
    AttributeSpec {
        name: "PermSCT",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_TipoPermiso"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar la clave del permiso proporcionado por la Secretaría de Infraestructura, Comunicaciones y Transportes (SICT), la cual debe corresponder con la embarcación que se está utilizando para el traslado de los bienes y/o mercancías, de acuerdo al catálogo correspondiente.",
    },
    AttributeSpec {
        name: "NumPermisoSCT",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,30}"],
            min_length: Some(1),
            max_length: Some(30),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar el número del permiso otorgado por la Secretaría de Infraestructura, Comunicaciones y Transportes (SICT), a la embarcación utilizada para el traslado de los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "NombreAseg",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{3,50}"],
            min_length: Some(3),
            max_length: Some(50),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar el nombre de la aseguradora que cubre la protección e indemnización por responsabilidad civil de la embarcación en el traslado de los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "NumPolizaSeguro",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{3,30}"],
            min_length: Some(3),
            max_length: Some(30),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar el número de póliza asignada por la aseguradora que cubre la protección e indemnización por responsabilidad civil de la embarcación en el traslado de los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "TipoEmbarcacion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_ConfigMaritima"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la clave de identificación del tipo de embarcación que es utilizado para trasladar los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "Matricula",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{7,30}"],
            min_length: Some(7),
            max_length: Some(30),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el número de la matrícula o registro de la embarcación que es utilizada para transportar los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "NumeroOMI",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["IMO[0-9]{7}"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el número de identificación asignado por la Organización Marítima Internacional, a la embarcación encargada de transportar los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "AnioEmbarcacion",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:int",
            patterns: &["(19[0-9]{2}|20[0-9]{2})"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar el año de la embarcación en la que se transportan los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "NombreEmbarc",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,50}"],
            min_length: Some(1),
            max_length: Some(50),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar el nombre de la embarcación en la que se realiza el traslado de los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "NacionalidadEmbarc",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Pais"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la clave del país correspondiente a la nacionalidad de la embarcación que transporta los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "UnidadesDeArqBruto",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(3),
            min_inclusive: Some("0.001"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el valor de las unidades de arqueo bruto conforme a las medidas internacionales definidas por el ITC para cada tipo de buque o embarcación en la que se transportan los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "TipoCarga",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_ClaveTipoCarga"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para especificar el tipo de carga en el cual se clasifican los bienes y/o mercancías que se transportan en la embarcación.",
    },
    AttributeSpec {
        name: "Eslora",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(2),
            min_inclusive: Some("0.01"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar la longitud de eslora, definida en pies, con la que cuenta la embarcación o el buque en el que se transportan los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "Manga",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(2),
            min_inclusive: Some("0.01"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar la longitud de manga, definida en pies, con la que cuenta la embarcación o el buque en el que se transportan los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "Calado",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(2),
            min_inclusive: Some("0.01"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar la longitud del calado, definida en pies, con la que cuenta la embarcación o el buque en el que se transportan los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "Puntal",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(2),
            min_inclusive: Some("0.01"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar la longitud del puntal, definida en pies, con la que cuenta la embarcación o el buque en el que se transportan los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "LineaNaviera",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{3,50}"],
            min_length: Some(3),
            max_length: Some(50),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar el nombre de la línea naviera autorizada de gestionar el traslado de los bienes y/o mercancías por vía marítima.",
    },
    AttributeSpec {
        name: "NombreAgenteNaviero",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,100}"],
            min_length: Some(1),
            max_length: Some(100),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el nombre del agente naviero consignatario autorizado para gestionar el traslado de los bienes y/o mercancías por vía marítima.",
    },
    AttributeSpec {
        name: "NumAutorizacionNaviero",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_NumAutorizacionNaviero"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el número de la autorización como agente naviero consignatario emitida por la autoridad correspondiente.",
    },
    AttributeSpec {
        name: "NumViaje",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,30}"],
            min_length: Some(1),
            max_length: Some(30),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar el número del viaje con el que se identifica el traslado de los bienes y/o mercancías en el buque o la embarcación.",
    },
    AttributeSpec {
        name: "NumConocEmbarc",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,30}"],
            min_length: Some(1),
            max_length: Some(30),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar el número de conocimiento de embarque con el que se identifica el traslado de los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "PermisoTempNavegacion",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,19}"],
            min_length: Some(1),
            max_length: Some(19),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar el permiso temporal de navegación de la embarcación o buque que transporta los bienes y/o mercancías.",
    },
];

static TRANSPORTE_MARITIMO_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "cartaporte31:Contenedor",
    min_occurs: 0,
    max_occurs: None,
    choice: None,
    element: &CONTENEDOR_MARITIMO_SPEC,
}];

static TRANSPORTE_MARITIMO_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:TransporteMaritimo",
    namespace: NAMESPACE,
    rust_type: "TransporteMaritimo",
    documentation: "Nodo condicional para registrar la información que permita la identificación de la embarcación a través de la cual se trasladan los bienes y/o mercancías por vía marítima.",
    attributes: &TRANSPORTE_MARITIMO_ATTRIBUTES,
    children: &TRANSPORTE_MARITIMO_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<TransporteMaritimo>,
};

define_element! {
    /// Nodo `cartaporte31:TransporteAereo` (Carta Porte 3.1).
    ///
    /// Nodo condicional para registrar la información que permita la identificación del transporte aéreo por medio del cual se trasladan los bienes y/o mercancías.
    ///
    /// Se usa dentro de: [`Mercancias`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `PermSCT` | requerido | `catCartaPorte:c_TipoPermiso` (catálogo) | Atributo requerido para registrar la clave del permiso proporcionado por la Secretaría de Infraestructura, Comunicaciones y Transportes (SICT), o la autoridad análoga, la cual debe corresponder con la aeronave que se está utilizando para realizar el traslado de los bienes y/o mercancías por vía aérea. |
    /// | `NumPermisoSCT` | requerido | `xs:string`; longitud de 1 a 50; patrón `[^\|]{1,50}` | Atributo requerido para registrar el número de permiso o valor análogo proporcionado por la Secretaría de Infraestructura, Comunicaciones y Transportes (SICT), o la autoridad análoga, según corresponda, para el transporte de bienes y/o mercancías por vía aérea. |
    /// | `MatriculaAeronave` | opcional | `xs:string`; longitud de 5 a 11; patrón `([A-Z]\|[0-9]\|-){5,11}` | Atributo opcional para registrar el número de la matrícula de la aeronave con la que se realiza el traslado de los bienes y/o mercancías en territorio nacional el cual tiene una longitud de 10 posiciones y se compone de valores alfanuméricos, más el carácter especial denominado guion medio “-“. |
    /// | `NombreAseg` | opcional | `xs:string`; longitud de 3 a 50; patrón `[^\|]{3,50}` | Atributo opcional para registrar el nombre de la aseguradora que cubre los riesgos de la aeronave con la que transportan los bienes y/o mercancías. |
    /// | `NumPolizaSeguro` | opcional | `xs:string`; longitud de 3 a 30; patrón `[^\|]{3,30}` | Atributo opcional para registrar el número de póliza asignado por la aseguradora que cubre la protección e indemnización por responsabilidad civil de la aeronave que transporta los bienes y/o mercancías. |
    /// | `NumeroGuia` | requerido | `xs:string`; longitud de 12 a 15; patrón `[^\|]{12,15}` | Atributo requerido para registrar el número de guía aérea con el que se trasladan los bienes y/o mercancías. |
    /// | `LugarContrato` | opcional | `tdCFDI:t_Descrip120` (`xs:string`); longitud de 1 a 120; patrón `[^\|]{1,120}` | Atributo opcional para registrar el lugar, entidad, región, localidad o análogo, donde se celebró el contrato para realizar el traslado de los bienes y/o mercancías. |
    /// | `CodigoTransportista` | requerido | `catCartaPorte:c_CodigoTransporteAereo` (catálogo) | Atributo requerido para registrar el valor del código que tiene asignado el transportista el cual debe contener alguna de las claves contenidas en el catálogo correspondiente. |
    /// | `RFCEmbarcador` | opcional | `tdCFDI:t_RFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z&Ñ]{3,4}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[A-Z0-9]{2}[0-9A]` | Atributo opcional para registrar el RFC del embarcador de los bienes y/o mercancías que se trasladan. |
    /// | `NumRegIdTribEmbarc` | opcional | `xs:string`; longitud de 6 a 40; patrón `[^\|]{6,40}` | Atributo condicional para incorporar el número de identificación o registro fiscal del país de residencia cuando el embarcador sea residente en el extranjero para los efectos fiscales correspondientes de los bienes y/o mercancías que se trasladan. |
    /// | `ResidenciaFiscalEmbarc` | opcional | `catCFDI:c_Pais` (catálogo) | Atributo condicional para registrar la clave del país de residencia para efectos fiscales del embarcador de los bienes y/o mercancías. |
    /// | `NombreEmbarcador` | opcional | `xs:string`; longitud de 1 a 254; patrón `[^\|]{1,254}` | Atributo opcional para registrar el nombre del embarcador de los bienes y/o mercancías que se trasladan, ya sea nacional o extranjero. |
    pub struct TransporteAereo = "cartaporte31:TransporteAereo";
    spec = TRANSPORTE_AEREO_SPEC, attributes = &TRANSPORTE_AEREO_ATTRIBUTES, children = &[];
}

static TRANSPORTE_AEREO_ATTRIBUTES: [AttributeSpec; 12] = [
    AttributeSpec {
        name: "PermSCT",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_TipoPermiso"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la clave del permiso proporcionado por la Secretaría de Infraestructura, Comunicaciones y Transportes (SICT), o la autoridad análoga, la cual debe corresponder con la aeronave que se está utilizando para realizar el traslado de los bienes y/o mercancías por vía aérea.",
    },
    AttributeSpec {
        name: "NumPermisoSCT",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,50}"],
            min_length: Some(1),
            max_length: Some(50),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el número de permiso o valor análogo proporcionado por la Secretaría de Infraestructura, Comunicaciones y Transportes (SICT), o la autoridad análoga, según corresponda, para el transporte de bienes y/o mercancías por vía aérea.",
    },
    AttributeSpec {
        name: "MatriculaAeronave",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["([A-Z]|[0-9]|-){5,11}"],
            min_length: Some(5),
            max_length: Some(11),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar el número de la matrícula de la aeronave con la que se realiza el traslado de los bienes y/o mercancías en territorio nacional el cual tiene una longitud de 10 posiciones y se compone de valores alfanuméricos, más el carácter especial denominado guion medio “-“.",
    },
    AttributeSpec {
        name: "NombreAseg",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{3,50}"],
            min_length: Some(3),
            max_length: Some(50),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar el nombre de la aseguradora que cubre los riesgos de la aeronave con la que transportan los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "NumPolizaSeguro",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{3,30}"],
            min_length: Some(3),
            max_length: Some(30),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar el número de póliza asignado por la aseguradora que cubre la protección e indemnización por responsabilidad civil de la aeronave que transporta los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "NumeroGuia",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{12,15}"],
            min_length: Some(12),
            max_length: Some(15),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el número de guía aérea con el que se trasladan los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "LugarContrato",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Descrip120"),
            base: "xs:string",
            patterns: &["[^|]{1,120}"],
            min_length: Some(1),
            max_length: Some(120),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar el lugar, entidad, región, localidad o análogo, donde se celebró el contrato para realizar el traslado de los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "CodigoTransportista",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_CodigoTransporteAereo"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el valor del código que tiene asignado el transportista el cual debe contener alguna de las claves contenidas en el catálogo correspondiente.",
    },
    AttributeSpec {
        name: "RFCEmbarcador",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_RFC"),
            base: "xs:string",
            patterns: &[
                "[A-Z&Ñ]{3,4}[0-9]{2}(0[1-9]|1[012])(0[1-9]|[12][0-9]|3[01])[A-Z0-9]{2}[0-9A]",
            ],
            min_length: Some(12),
            max_length: Some(13),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar el RFC del embarcador de los bienes y/o mercancías que se trasladan.",
    },
    AttributeSpec {
        name: "NumRegIdTribEmbarc",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{6,40}"],
            min_length: Some(6),
            max_length: Some(40),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para incorporar el número de identificación o registro fiscal del país de residencia cuando el embarcador sea residente en el extranjero para los efectos fiscales correspondientes de los bienes y/o mercancías que se trasladan.",
    },
    AttributeSpec {
        name: "ResidenciaFiscalEmbarc",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Pais"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar la clave del país de residencia para efectos fiscales del embarcador de los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "NombreEmbarcador",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,254}"],
            min_length: Some(1),
            max_length: Some(254),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar el nombre del embarcador de los bienes y/o mercancías que se trasladan, ya sea nacional o extranjero.",
    },
];

static TRANSPORTE_AEREO_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:TransporteAereo",
    namespace: NAMESPACE,
    rust_type: "TransporteAereo",
    documentation: "Nodo condicional para registrar la información que permita la identificación del transporte aéreo por medio del cual se trasladan los bienes y/o mercancías.",
    attributes: &TRANSPORTE_AEREO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<TransporteAereo>,
};

define_element! {
    /// Nodo `cartaporte31:TransporteFerroviario` (Carta Porte 3.1).
    ///
    /// Nodo condicional para registrar la información que permita la identificación del carro o contenedor en el que se trasladan los bienes y/o mercancías por vía férrea.
    ///
    /// Se usa dentro de: [`Mercancias`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TipoDeServicio` | requerido | `catCartaPorte:c_TipoDeServicio` (catálogo) | Atributo requerido para registrar la clave del tipo de servicio utilizado para el traslado de los bienes y/o mercancías por vía férrea. |
    /// | `TipoDeTrafico` | requerido | `catCartaPorte:c_TipoDeTrafico` (catálogo) | Atributo requerido para registrar la clave del tipo de tráfico (interrelación entre concesionarios) para realizar el traslado de los bienes y/o mercancías por vía férrea dentro del territorio nacional. |
    /// | `NombreAseg` | opcional | `xs:string`; longitud de 3 a 50; patrón `[^\|]{3,50}` | Atributo opcional para registrar el nombre de la aseguradora que cubre los riesgos para el traslado de los bienes y/o mercancías por vía férrea. |
    /// | `NumPolizaSeguro` | opcional | `xs:string`; longitud de 3 a 30; patrón `[^\|]{3,30}` | Atributo opcional para registrar el número de póliza asignada por la aseguradora para la protección e indemnización por responsabilidad civil en el traslado de los bienes y/o mercancías que se realiza por vía férrea. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cartaporte31:DerechosDePaso` | 0 o más | [`DerechosDePaso`] |
    /// | `cartaporte31:Carro` | 1 o más | [`Carro`] |
    pub struct TransporteFerroviario = "cartaporte31:TransporteFerroviario";
    order = [
        "cartaporte31:DerechosDePaso",
        "cartaporte31:Carro",
    ];
    spec = TRANSPORTE_FERROVIARIO_SPEC, attributes = &TRANSPORTE_FERROVIARIO_ATTRIBUTES, children = &TRANSPORTE_FERROVIARIO_CHILDREN;
}

impl TransporteFerroviario {
    /// Agrega un nuevo nodo hijo `cartaporte31:DerechosDePaso` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para registrar los tipos de derechos de paso cubiertos por el transportista en las vías férreas de las cuales no es concesionario o asignatario, así como la distancia establecida en kilómetros.
    pub fn add_derechos_de_paso(&mut self, attributes: impl IntoAttributes) -> &mut DerechosDePaso {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cartaporte31:DerechosDePaso`, uno por cada conjunto de atributos.
    pub fn multi_derechos_de_paso<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_derechos_de_paso(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cartaporte31:DerechosDePaso`.
    pub fn iter_derechos_de_paso(&self) -> impl Iterator<Item = &DerechosDePaso> {
        self.node().elements::<DerechosDePaso>()
    }

    /// Agrega un nuevo nodo hijo `cartaporte31:Carro` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para registrar la información que permite identificar el (los) carro(s) en el (los) que se trasladan los bienes y/o mercancías por vía férrea.
    pub fn add_carro(&mut self, attributes: impl IntoAttributes) -> &mut Carro {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cartaporte31:Carro`, uno por cada conjunto de atributos.
    pub fn multi_carro<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_carro(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cartaporte31:Carro`.
    pub fn iter_carro(&self) -> impl Iterator<Item = &Carro> {
        self.node().elements::<Carro>()
    }
}

static TRANSPORTE_FERROVIARIO_ATTRIBUTES: [AttributeSpec; 4] = [
    AttributeSpec {
        name: "TipoDeServicio",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_TipoDeServicio"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la clave del tipo de servicio utilizado para el traslado de los bienes y/o mercancías por vía férrea.",
    },
    AttributeSpec {
        name: "TipoDeTrafico",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_TipoDeTrafico"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la clave del tipo de tráfico (interrelación entre concesionarios) para realizar el traslado de los bienes y/o mercancías por vía férrea dentro del territorio nacional.",
    },
    AttributeSpec {
        name: "NombreAseg",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{3,50}"],
            min_length: Some(3),
            max_length: Some(50),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar el nombre de la aseguradora que cubre los riesgos para el traslado de los bienes y/o mercancías por vía férrea.",
    },
    AttributeSpec {
        name: "NumPolizaSeguro",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{3,30}"],
            min_length: Some(3),
            max_length: Some(30),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar el número de póliza asignada por la aseguradora para la protección e indemnización por responsabilidad civil en el traslado de los bienes y/o mercancías que se realiza por vía férrea.",
    },
];

static TRANSPORTE_FERROVIARIO_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "cartaporte31:DerechosDePaso",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &DERECHOS_DE_PASO_SPEC,
    },
    ChildSpec {
        name: "cartaporte31:Carro",
        min_occurs: 1,
        max_occurs: None,
        choice: None,
        element: &CARRO_SPEC,
    },
];

static TRANSPORTE_FERROVIARIO_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:TransporteFerroviario",
    namespace: NAMESPACE,
    rust_type: "TransporteFerroviario",
    documentation: "Nodo condicional para registrar la información que permita la identificación del carro o contenedor en el que se trasladan los bienes y/o mercancías por vía férrea.",
    attributes: &TRANSPORTE_FERROVIARIO_ATTRIBUTES,
    children: &TRANSPORTE_FERROVIARIO_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<TransporteFerroviario>,
};

define_element! {
    /// Nodo `cartaporte31:TiposFigura` (Carta Porte 3.1).
    ///
    /// Nodo condicional para indicar los datos del(los) tipo(s) de figura(s) que participan en el traslado de los bienes y/o mercancías en los distintos medios de transporte.
    ///
    /// Se usa dentro de: [`FiguraTransporte`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TipoFigura` | requerido | `catCartaPorte:c_FiguraTransporte` (catálogo) | Atributo requerido para registrar la clave de la figura de transporte que interviene en el traslado de los bienes y/o mercancías. |
    /// | `RFCFigura` | opcional | `tdCFDI:t_RFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z&Ñ]{3,4}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[A-Z0-9]{2}[0-9A]` | Atributo condicional para registrar el RFC de la figura de transporte que interviene en el traslado de los bienes y/o mercancías. |
    /// | `NumLicencia` | opcional | `xs:string`; longitud de 6 a 16; patrón `[^\|]{6,16}` | Atributo condicional para expresar el número de la licencia o el permiso otorgado al operador del autotransporte de carga en el que realiza el traslado de los bienes y/o mercancías. |
    /// | `NombreFigura` | requerido | `xs:string`; longitud de 1 a 254; patrón `[^\|]{1,254}` | Atributo requerido para registrar el nombre de la figura de transporte que interviene en el traslado de los bienes y/o mercancías. |
    /// | `NumRegIdTribFigura` | opcional | `xs:string`; longitud de 6 a 40; patrón `[^\|]{6,40}` | Atributo condicional para registrar el número de identificación o registro fiscal del país de residencia de la figura de transporte que interviene en el traslado de los bienes y/o mercancías, cuando se trate de residentes en el extranjero para los efectos fiscales correspondientes. |
    /// | `ResidenciaFiscalFigura` | opcional | `catCFDI:c_Pais` (catálogo) | Atributo condicional para registrar la clave del país de residencia de la figura de transporte que interviene en el traslado de los bienes y/o mercancías para los efectos fiscales correspondientes. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cartaporte31:PartesTransporte` | 0 o más | [`PartesTransporte`] |
    /// | `cartaporte31:Domicilio` | opcional | [`Domicilio`] |
    pub struct TiposFigura = "cartaporte31:TiposFigura";
    order = [
        "cartaporte31:PartesTransporte",
        "cartaporte31:Domicilio",
    ];
    spec = TIPOS_FIGURA_SPEC, attributes = &TIPOS_FIGURA_ATTRIBUTES, children = &TIPOS_FIGURA_CHILDREN;
}

impl TiposFigura {
    /// Agrega un nuevo nodo hijo `cartaporte31:PartesTransporte` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para indicar los datos de las partes del transporte de las cuales el emisor del comprobante es distinto al dueño de las mismas, por ejemplo: vehículos, máquinas, contenedores, plataformas, entre otros, etc; mismos que son utilizados para el traslado de los bienes y/o mercancías.
    pub fn add_partes_transporte(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut PartesTransporte {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cartaporte31:PartesTransporte`, uno por cada conjunto de atributos.
    pub fn multi_partes_transporte<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_partes_transporte(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cartaporte31:PartesTransporte`.
    pub fn iter_partes_transporte(&self) -> impl Iterator<Item = &PartesTransporte> {
        self.node().elements::<PartesTransporte>()
    }

    /// Nodo hijo `cartaporte31:Domicilio` (opcional), si existe.
    ///
    /// Nodo opcional para registrar información del domicilio del(los) tipo(s) de figura transporte que intervenga(n) en el traslado de los bienes y/o mercancías.
    pub fn domicilio(&self) -> Option<&Domicilio> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cartaporte31:Domicilio`, creándolo si no existe.
    pub fn domicilio_mut(&mut self) -> &mut Domicilio {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cartaporte31:Domicilio`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo opcional para registrar información del domicilio del(los) tipo(s) de figura transporte que intervenga(n) en el traslado de los bienes y/o mercancías.
    pub fn add_domicilio(&mut self, attributes: impl IntoAttributes) -> &mut Domicilio {
        ElementChildren::single_child_with(self, attributes)
    }
}

static TIPOS_FIGURA_ATTRIBUTES: [AttributeSpec; 6] = [
    AttributeSpec {
        name: "TipoFigura",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_FiguraTransporte"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la clave de la figura de transporte que interviene en el traslado de los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "RFCFigura",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_RFC"),
            base: "xs:string",
            patterns: &[
                "[A-Z&Ñ]{3,4}[0-9]{2}(0[1-9]|1[012])(0[1-9]|[12][0-9]|3[01])[A-Z0-9]{2}[0-9A]",
            ],
            min_length: Some(12),
            max_length: Some(13),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar el RFC de la figura de transporte que interviene en el traslado de los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "NumLicencia",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{6,16}"],
            min_length: Some(6),
            max_length: Some(16),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el número de la licencia o el permiso otorgado al operador del autotransporte de carga en el que realiza el traslado de los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "NombreFigura",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,254}"],
            min_length: Some(1),
            max_length: Some(254),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el nombre de la figura de transporte que interviene en el traslado de los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "NumRegIdTribFigura",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{6,40}"],
            min_length: Some(6),
            max_length: Some(40),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar el número de identificación o registro fiscal del país de residencia de la figura de transporte que interviene en el traslado de los bienes y/o mercancías, cuando se trate de residentes en el extranjero para los efectos fiscales correspondientes.",
    },
    AttributeSpec {
        name: "ResidenciaFiscalFigura",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Pais"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar la clave del país de residencia de la figura de transporte que interviene en el traslado de los bienes y/o mercancías para los efectos fiscales correspondientes.",
    },
];

static TIPOS_FIGURA_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "cartaporte31:PartesTransporte",
        min_occurs: 0,
        max_occurs: None,
        choice: None,
        element: &PARTES_TRANSPORTE_SPEC,
    },
    ChildSpec {
        name: "cartaporte31:Domicilio",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: None,
        element: &DOMICILIO_SPEC,
    },
];

static TIPOS_FIGURA_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:TiposFigura",
    namespace: NAMESPACE,
    rust_type: "TiposFigura",
    documentation: "Nodo condicional para indicar los datos del(los) tipo(s) de figura(s) que participan en el traslado de los bienes y/o mercancías en los distintos medios de transporte.",
    attributes: &TIPOS_FIGURA_ATTRIBUTES,
    children: &TIPOS_FIGURA_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<TiposFigura>,
};

define_element! {
    /// Nodo `cartaporte31:Domicilio` (Carta Porte 3.1).
    ///
    /// Nodo condicional para registrar información del domicilio de origen y/o destino de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.
    ///
    /// Se usa dentro de: [`Ubicacion`], [`TiposFigura`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Calle` | opcional | `tdCFDI:t_Descrip100` (`xs:string`); longitud de 1 a 100; patrón `[^\|]{1,100}` | Atributo opcional para registrar la calle en la que está ubicado el domicilio de origen y/o destino de los bienes y/o mercancías que se trasladan en los distintos medios de transporte. |
    /// | `NumeroExterior` | opcional | `tdCFDI:t_NumeroDomicilio` (`xs:string`); longitud de 1 a 55; patrón `[^\|]{1,55}` | Atributo opcional que sirve para registrar el número exterior del domicilio de origen y/o destino de los bienes y/o mercancías que se trasladan en los distintos medios del transporte. |
    /// | `NumeroInterior` | opcional | `tdCFDI:t_NumeroDomicilio` (`xs:string`); longitud de 1 a 55; patrón `[^\|]{1,55}` | Atributo opcional que sirve para registrar el número interior, en caso de existir, del domicilio de origen y/o destino de los bienes y/o mercancías que se trasladan en los distintos medios de transporte. |
    /// | `Colonia` | opcional | `tdCFDI:t_Descrip120` (`xs:string`); longitud de 1 a 120; patrón `[^\|]{1,120}` | Atributo opcional que sirve para registrar la clave de la colonia o dato análogo, del domicilio de origen y/o destino de los bienes y/o mercancías que se trasladan en los distintos medios de transporte. |
    /// | `Localidad` | opcional | `tdCFDI:t_Descrip120` (`xs:string`); longitud de 1 a 120; patrón `[^\|]{1,120}` | Atributo opcional que sirve para registrar la ciudad, población, o dato análogo del domicilio de origen y/o destino de los bienes y/o mercancías que se trasladan en los distintos medios de transporte. |
    /// | `Referencia` | opcional | `tdCFDI:t_Referencia` (`xs:string`); longitud de 1 a 250; patrón `[^\|]{1,250}` | Atributo opcional para registrar una referencia geográfica adicional que permita una fácil o precisa ubicación del domicilio de origen y/o destino de los bienes y/o mercancías que se trasladan en los distintos medios de transporte; por ejemplo, las coordenadas del GPS. |
    /// | `Municipio` | opcional | `tdCFDI:t_Descrip120` (`xs:string`); longitud de 1 a 120; patrón `[^\|]{1,120}` | Atributo opcional que sirve para registrar el municipio, delegación o alcaldía, condado o dato análogo del domicilio de origen y/o destino de los bienes y/o mercancías que se trasladan en los distintos medios de transporte. |
    /// | `Estado` | requerido | `xs:string`; longitud de 1 a 30; patrón `[^\|]{1,30}` | Atributo requerido para registrar el estado, entidad, región, comunidad, o dato análogo en donde se encuentra ubicado el domicilio del origen y/o destino de los bienes y/o mercancías que se trasladan en los distintos medios de transporte. |
    /// | `Pais` | requerido | `catCFDI:c_Pais` (catálogo) | Atributo requerido que sirve para registrar la clave del país en donde se encuentra ubicado el domicilio del origen y/o destino de los bienes y/o mercancías que se trasladan en los distintos medios de transporte, conforme con el catálogo de c\_Pais del CFDI, publicado en el portal del SAT en Internet de acuerdo a la especificación ISO 3166-1. |
    /// | `CodigoPostal` | requerido | `xs:string`; longitud de 1 a 12 | Atributo requerido para registrar el código postal en donde se encuentra el domicilio del origen y/o destino de los bienes y/o mercancías que se trasladan en los distintos medios de transporte. |
    pub struct Domicilio = "cartaporte31:Domicilio";
    spec = DOMICILIO_SPEC, attributes = &DOMICILIO_ATTRIBUTES, children = &[];
}

static DOMICILIO_ATTRIBUTES: [AttributeSpec; 10] = [
    AttributeSpec {
        name: "Calle",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Descrip100"),
            base: "xs:string",
            patterns: &["[^|]{1,100}"],
            min_length: Some(1),
            max_length: Some(100),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar la calle en la que está ubicado el domicilio de origen y/o destino de los bienes y/o mercancías que se trasladan en los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "NumeroExterior",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_NumeroDomicilio"),
            base: "xs:string",
            patterns: &["[^|]{1,55}"],
            min_length: Some(1),
            max_length: Some(55),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que sirve para registrar el número exterior del domicilio de origen y/o destino de los bienes y/o mercancías que se trasladan en los distintos medios del transporte.",
    },
    AttributeSpec {
        name: "NumeroInterior",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_NumeroDomicilio"),
            base: "xs:string",
            patterns: &["[^|]{1,55}"],
            min_length: Some(1),
            max_length: Some(55),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que sirve para registrar el número interior, en caso de existir, del domicilio de origen y/o destino de los bienes y/o mercancías que se trasladan en los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "Colonia",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Descrip120"),
            base: "xs:string",
            patterns: &["[^|]{1,120}"],
            min_length: Some(1),
            max_length: Some(120),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que sirve para registrar la clave de la colonia o dato análogo, del domicilio de origen y/o destino de los bienes y/o mercancías que se trasladan en los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "Localidad",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Descrip120"),
            base: "xs:string",
            patterns: &["[^|]{1,120}"],
            min_length: Some(1),
            max_length: Some(120),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que sirve para registrar la ciudad, población, o dato análogo del domicilio de origen y/o destino de los bienes y/o mercancías que se trasladan en los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "Referencia",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Referencia"),
            base: "xs:string",
            patterns: &["[^|]{1,250}"],
            min_length: Some(1),
            max_length: Some(250),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar una referencia geográfica adicional que permita una fácil o precisa ubicación del domicilio de origen y/o destino de los bienes y/o mercancías que se trasladan en los distintos medios de transporte; por ejemplo, las coordenadas del GPS.",
    },
    AttributeSpec {
        name: "Municipio",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Descrip120"),
            base: "xs:string",
            patterns: &["[^|]{1,120}"],
            min_length: Some(1),
            max_length: Some(120),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que sirve para registrar el municipio, delegación o alcaldía, condado o dato análogo del domicilio de origen y/o destino de los bienes y/o mercancías que se trasladan en los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "Estado",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,30}"],
            min_length: Some(1),
            max_length: Some(30),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el estado, entidad, región, comunidad, o dato análogo en donde se encuentra ubicado el domicilio del origen y/o destino de los bienes y/o mercancías que se trasladan en los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "Pais",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCFDI:c_Pais"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que sirve para registrar la clave del país en donde se encuentra ubicado el domicilio del origen y/o destino de los bienes y/o mercancías que se trasladan en los distintos medios de transporte, conforme con el catálogo de c_Pais del CFDI, publicado en el portal del SAT en Internet de acuerdo a la especificación ISO 3166-1.",
    },
    AttributeSpec {
        name: "CodigoPostal",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(12),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el código postal en donde se encuentra el domicilio del origen y/o destino de los bienes y/o mercancías que se trasladan en los distintos medios de transporte.",
    },
];

static DOMICILIO_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:Domicilio",
    namespace: NAMESPACE,
    rust_type: "Domicilio",
    documentation: "Nodo condicional para registrar información del domicilio de origen y/o destino de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.",
    attributes: &DOMICILIO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Domicilio>,
};

define_element! {
    /// Nodo `cartaporte31:DocumentacionAduanera` (Carta Porte 3.1).
    ///
    /// Nodo condicional para registrar la información del(los) documento(s) aduanero(s) que se encuentra(n) asociado(s) al traslado de los bienes y/o mercancías por los distintos medios de transporte de procedencia extranjera para acreditar la legal estancia o tenencia durante su traslado en territorio nacional.
    ///
    /// Se usa dentro de: [`Mercancia`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TipoDocumento` | requerido | `catCartaPorte:c_DocumentoAduanero` (catálogo) | Atributo requerido para expresar el tipo de documento aduanero que se encuentra asociado al traslado de los bienes y/o mercancías de procedencia extranjera durante su traslado en territorio nacional. |
    /// | `NumPedimento` | opcional | `xs:string`; longitud máxima 21; patrón `[0-9]{2}  [0-9]{2}  [0-9]{4}  [0-9]{7}` | Atributo condicional para expresar el número de pedimento de importación que se encuentra asociado con el traslado de los bienes y/o mercancías de procedencia extranjera para acreditar la legal estancia y tenencia durante su traslado en territorio nacional, el cual se expresa en el siguiente formato: últimos 2 dígitos del año de validación seguidos por dos espacios, 2 dígitos de la aduana de despacho seguidos por dos espacios, 4 dígitos del número de la patente seguidos por dos espacios, 1 dígito que corresponde al último dígito del año en curso, salvo que se trate de un pedimento consolidado iniciado en el año inmediato anterior o del pedimento original de una rectificación, seguido de 6 dígitos de la numeración progresiva por aduana. |
    /// | `IdentDocAduanero` | opcional | `xs:string`; longitud de 1 a 150; patrón `[^\|]{1,150}` | Atributo condicional para expresar el identificador o folio del documento aduanero que se encuentra asociado al traslado de los bienes y/o mercancías de procedencia extranjera para acreditar la legal estancia o tenencia durante su traslado en territorio nacional. |
    /// | `RFCImpo` | opcional | `tdCFDI:t_RFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z&Ñ]{3,4}[0-9]{2}(0[1-9]\|1[012])(0[1-9]\|[12][0-9]\|3[01])[A-Z0-9]{2}[0-9A]` | Atributo condicional para expresar el RFC del importador de los bienes y/o mercancías que fue registrado en la documentación aduanera correspondiente y este se encuentre en la lista de RFC inscritos no cancelados del SAT (l\_RFC). |
    pub struct DocumentacionAduanera = "cartaporte31:DocumentacionAduanera";
    spec = DOCUMENTACION_ADUANERA_SPEC, attributes = &DOCUMENTACION_ADUANERA_ATTRIBUTES, children = &[];
}

static DOCUMENTACION_ADUANERA_ATTRIBUTES: [AttributeSpec; 4] = [
    AttributeSpec {
        name: "TipoDocumento",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_DocumentoAduanero"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el tipo de documento aduanero que se encuentra asociado al traslado de los bienes y/o mercancías de procedencia extranjera durante su traslado en territorio nacional.",
    },
    AttributeSpec {
        name: "NumPedimento",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[0-9]{2}  [0-9]{2}  [0-9]{4}  [0-9]{7}"],
            max_length: Some(21),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el número de pedimento de importación que se encuentra asociado con el traslado de los bienes y/o mercancías de procedencia extranjera para acreditar la legal estancia y tenencia durante su traslado en territorio nacional, el cual se expresa en el siguiente formato: últimos 2 dígitos del año de validación seguidos por dos espacios, 2 dígitos de la aduana de despacho seguidos por dos espacios, 4 dígitos del número de la patente seguidos por dos espacios, 1 dígito que corresponde al último dígito del año en curso, salvo que se trate de un pedimento consolidado iniciado en el año inmediato anterior o del pedimento original de una rectificación, seguido de 6 dígitos de la numeración progresiva por aduana.",
    },
    AttributeSpec {
        name: "IdentDocAduanero",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,150}"],
            min_length: Some(1),
            max_length: Some(150),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el identificador o folio del documento aduanero que se encuentra asociado al traslado de los bienes y/o mercancías de procedencia extranjera para acreditar la legal estancia o tenencia durante su traslado en territorio nacional.",
    },
    AttributeSpec {
        name: "RFCImpo",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_RFC"),
            base: "xs:string",
            patterns: &[
                "[A-Z&Ñ]{3,4}[0-9]{2}(0[1-9]|1[012])(0[1-9]|[12][0-9]|3[01])[A-Z0-9]{2}[0-9A]",
            ],
            min_length: Some(12),
            max_length: Some(13),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para expresar el RFC del importador de los bienes y/o mercancías que fue registrado en la documentación aduanera correspondiente y este se encuentre en la lista de RFC inscritos no cancelados del SAT (l_RFC).",
    },
];

static DOCUMENTACION_ADUANERA_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:DocumentacionAduanera",
    namespace: NAMESPACE,
    rust_type: "DocumentacionAduanera",
    documentation: "Nodo condicional para registrar la información del(los) documento(s) aduanero(s) que se encuentra(n) asociado(s) al traslado de los bienes y/o mercancías por los distintos medios de transporte de procedencia extranjera para acreditar la legal estancia o tenencia durante su traslado en territorio nacional.",
    attributes: &DOCUMENTACION_ADUANERA_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DocumentacionAduanera>,
};

define_element! {
    /// Nodo `cartaporte31:GuiasIdentificacion` (Carta Porte 3.1).
    ///
    /// Nodo condicional para registrar la información del(los) número(s) de guía(s) que se encuentre(n) asociado(s) al(los) paquete(s) que se traslada(n) dentro del territorio nacional.
    ///
    /// Se usa dentro de: [`Mercancia`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `NumeroGuiaIdentificacion` | requerido | `xs:string`; patrón `[^\|]{10,30}` | Atributo requerido para expresar el número de guía de cada paquete que se encuentra asociado con el traslado de los bienes y/o mercancías en territorio nacional. |
    /// | `DescripGuiaIdentificacion` | requerido | `xs:string`; longitud de 1 a 1000; patrón `[^\|]{1,1000}` | Atributo requerido para expresar la descripción del contenido del paquete o carga registrada en la guía, o en el número de identificación, que se encuentra asociado con el traslado de los bienes y/o mercancías dentro del territorio nacional. |
    /// | `PesoGuiaIdentificacion` | requerido | `xs:decimal`; hasta 3 decimales; mínimo `0.001` | Atributo requerido para indicar en kilogramos, el peso del paquete o carga que se está trasladando en territorio nacional y que se encuentra registrado en la guía o el número de identificación correspondiente. |
    pub struct GuiasIdentificacion = "cartaporte31:GuiasIdentificacion";
    spec = GUIAS_IDENTIFICACION_SPEC, attributes = &GUIAS_IDENTIFICACION_ATTRIBUTES, children = &[];
}

static GUIAS_IDENTIFICACION_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "NumeroGuiaIdentificacion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{10,30}"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el número de guía de cada paquete que se encuentra asociado con el traslado de los bienes y/o mercancías en territorio nacional.",
    },
    AttributeSpec {
        name: "DescripGuiaIdentificacion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,1000}"],
            min_length: Some(1),
            max_length: Some(1000),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la descripción del contenido del paquete o carga registrada en la guía, o en el número de identificación, que se encuentra asociado con el traslado de los bienes y/o mercancías dentro del territorio nacional.",
    },
    AttributeSpec {
        name: "PesoGuiaIdentificacion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(3),
            min_inclusive: Some("0.001"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para indicar en kilogramos, el peso del paquete o carga que se está trasladando en territorio nacional y que se encuentra registrado en la guía o el número de identificación correspondiente.",
    },
];

static GUIAS_IDENTIFICACION_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:GuiasIdentificacion",
    namespace: NAMESPACE,
    rust_type: "GuiasIdentificacion",
    documentation: "Nodo condicional para registrar la información del(los) número(s) de guía(s) que se encuentre(n) asociado(s) al(los) paquete(s) que se traslada(n) dentro del territorio nacional.",
    attributes: &GUIAS_IDENTIFICACION_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<GuiasIdentificacion>,
};

define_element! {
    /// Nodo `cartaporte31:CantidadTransporta` (Carta Porte 3.1).
    ///
    /// Nodo opcional para registrar la cantidad de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte, que será captada o distribuida en distintos puntos, a fin de identificar el punto de origen y destino correspondiente.
    ///
    /// Se usa dentro de: [`Mercancia`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Cantidad` | requerido | `xs:decimal`; hasta 6 decimales; mínimo `0.000001` | Atributo requerido para expresar el número de bienes y/o mercancías que se trasladan en los distintos medios de transporte. |
    /// | `IDOrigen` | requerido | `xs:string`; patrón `OR[0-9]{6}` | Atributo requerido para expresar la clave del identificador del origen de los bienes y/o mercancías que se trasladan por los distintos medios de transporte, de acuerdo al valor registrado en el atributo “IDUbicacion”, del nodo “Ubicacion”. |
    /// | `IDDestino` | requerido | `xs:string`; patrón `DE[0-9]{6}` | Atributo requerido para registrar la clave del identificador del destino de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte, de acuerdo al valor registrado en el atributo “IDUbicacion”, del nodo “Ubicacion”. |
    /// | `CvesTransporte` | opcional | `catCartaPorte:c_CveTransporte` (catálogo) | Atributo condicional para indicar la clave a través de la cual se identifica el medio por el que se transportan los bienes y/o mercancías. |
    pub struct CantidadTransporta = "cartaporte31:CantidadTransporta";
    spec = CANTIDAD_TRANSPORTA_SPEC, attributes = &CANTIDAD_TRANSPORTA_ATTRIBUTES, children = &[];
}

static CANTIDAD_TRANSPORTA_ATTRIBUTES: [AttributeSpec; 4] = [
    AttributeSpec {
        name: "Cantidad",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(6),
            min_inclusive: Some("0.000001"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el número de bienes y/o mercancías que se trasladan en los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "IDOrigen",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["OR[0-9]{6}"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave del identificador del origen de los bienes y/o mercancías que se trasladan por los distintos medios de transporte, de acuerdo al valor registrado en el atributo “IDUbicacion”, del nodo “Ubicacion”.",
    },
    AttributeSpec {
        name: "IDDestino",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["DE[0-9]{6}"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la clave del identificador del destino de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte, de acuerdo al valor registrado en el atributo “IDUbicacion”, del nodo “Ubicacion”.",
    },
    AttributeSpec {
        name: "CvesTransporte",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_CveTransporte"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para indicar la clave a través de la cual se identifica el medio por el que se transportan los bienes y/o mercancías.",
    },
];

static CANTIDAD_TRANSPORTA_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:CantidadTransporta",
    namespace: NAMESPACE,
    rust_type: "CantidadTransporta",
    documentation: "Nodo opcional para registrar la cantidad de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte, que será captada o distribuida en distintos puntos, a fin de identificar el punto de origen y destino correspondiente.",
    attributes: &CANTIDAD_TRANSPORTA_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<CantidadTransporta>,
};

define_element! {
    /// Nodo `cartaporte31:DetalleMercancia` (Carta Porte 3.1).
    ///
    /// Nodo condicional para registrar especificaciones de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.
    ///
    /// Se usa dentro de: [`Mercancia`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `UnidadPesoMerc` | requerido | `catCartaPorte:c_ClaveUnidadPeso` (catálogo) | Atributo requerido para registrar la clave de la unidad de medida estandarizada del peso de los bienes y/o mercancías que se trasladan en los distintos medios de transporte. |
    /// | `PesoBruto` | requerido | `xs:decimal`; hasta 3 decimales; mínimo `0.001` | Atributo requerido para registrar el peso bruto total de los bienes y/o mercancías que se trasladan a través de los diferentes medios de transporte. |
    /// | `PesoNeto` | requerido | `xs:decimal`; hasta 3 decimales; mínimo `0.001` | Atributo requerido para registrar el peso neto total de los bienes y/o mercancías que se trasladan en los distintos medios de transporte. |
    /// | `PesoTara` | requerido | `xs:decimal`; hasta 3 decimales; mínimo `0.001` | Atributo requerido para registrar el peso bruto, menos el peso neto de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte. |
    /// | `NumPiezas` | opcional | `xs:int`; mínimo `1` | Atributo opcional para registrar el número de piezas de los bienes y/o mercancías que se trasladan en los distintos medios de transporte. |
    pub struct DetalleMercancia = "cartaporte31:DetalleMercancia";
    spec = DETALLE_MERCANCIA_SPEC, attributes = &DETALLE_MERCANCIA_ATTRIBUTES, children = &[];
}

static DETALLE_MERCANCIA_ATTRIBUTES: [AttributeSpec; 5] = [
    AttributeSpec {
        name: "UnidadPesoMerc",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_ClaveUnidadPeso"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la clave de la unidad de medida estandarizada del peso de los bienes y/o mercancías que se trasladan en los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "PesoBruto",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(3),
            min_inclusive: Some("0.001"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el peso bruto total de los bienes y/o mercancías que se trasladan a través de los diferentes medios de transporte.",
    },
    AttributeSpec {
        name: "PesoNeto",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(3),
            min_inclusive: Some("0.001"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el peso neto total de los bienes y/o mercancías que se trasladan en los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "PesoTara",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(3),
            min_inclusive: Some("0.001"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el peso bruto, menos el peso neto de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.",
    },
    AttributeSpec {
        name: "NumPiezas",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:int",
            min_inclusive: Some("1"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar el número de piezas de los bienes y/o mercancías que se trasladan en los distintos medios de transporte.",
    },
];

static DETALLE_MERCANCIA_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:DetalleMercancia",
    namespace: NAMESPACE,
    rust_type: "DetalleMercancia",
    documentation: "Nodo condicional para registrar especificaciones de los bienes y/o mercancías que se trasladan a través de los distintos medios de transporte.",
    attributes: &DETALLE_MERCANCIA_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DetalleMercancia>,
};

define_element! {
    /// Nodo `cartaporte31:IdentificacionVehicular` (Carta Porte 3.1).
    ///
    /// Nodo requerido para registrar los datos de identificación del autotransporte en el que se trasladan los bienes y/o mercancías.
    ///
    /// Se usa dentro de: [`Autotransporte`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `ConfigVehicular` | requerido | `catCartaPorte:c_ConfigAutotransporte` (catálogo) | Atributo requerido para expresar la clave de nomenclatura del autotransporte que es utilizado para transportar los bienes y/o mercancías. |
    /// | `PesoBrutoVehicular` | requerido | `xs:decimal`; hasta 2 decimales; mínimo `0.01` | Atributo requerido para indicar en toneladas el peso bruto vehicular permitido del autotransporte de acuerdo a la NOM-SCT-012-2017 que es utilizado para realizar el traslado de los bienes y/o mercancías. |
    /// | `PlacaVM` | requerido | `xs:string`; patrón `[^(?!.*\s)-]{5,7}` | Atributo requerido para registrar solo los caracteres alfanuméricos, sin guiones ni espacios de la placa vehicular del autotransporte que es utilizado para transportar los bienes y/o mercancías. |
    /// | `AnioModeloVM` | requerido | `xs:int`; patrón `(19[0-9]{2}\|20[0-9]{2})` | Atributo requerido para registrar el año del autotransporte que es utilizado para transportar los bienes y/o mercancías. |
    pub struct IdentificacionVehicular = "cartaporte31:IdentificacionVehicular";
    spec = IDENTIFICACION_VEHICULAR_SPEC, attributes = &IDENTIFICACION_VEHICULAR_ATTRIBUTES, children = &[];
}

static IDENTIFICACION_VEHICULAR_ATTRIBUTES: [AttributeSpec; 4] = [
    AttributeSpec {
        name: "ConfigVehicular",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_ConfigAutotransporte"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave de nomenclatura del autotransporte que es utilizado para transportar los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "PesoBrutoVehicular",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(2),
            min_inclusive: Some("0.01"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para indicar en toneladas el peso bruto vehicular permitido del autotransporte de acuerdo a la NOM-SCT-012-2017 que es utilizado para realizar el traslado de los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "PlacaVM",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^(?!.*\\s)-]{5,7}"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar solo los caracteres alfanuméricos, sin guiones ni espacios de la placa vehicular del autotransporte que es utilizado para transportar los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "AnioModeloVM",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:int",
            patterns: &["(19[0-9]{2}|20[0-9]{2})"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el año del autotransporte que es utilizado para transportar los bienes y/o mercancías.",
    },
];

static IDENTIFICACION_VEHICULAR_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:IdentificacionVehicular",
    namespace: NAMESPACE,
    rust_type: "IdentificacionVehicular",
    documentation: "Nodo requerido para registrar los datos de identificación del autotransporte en el que se trasladan los bienes y/o mercancías.",
    attributes: &IDENTIFICACION_VEHICULAR_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<IdentificacionVehicular>,
};

define_element! {
    /// Nodo `cartaporte31:Seguros` (Carta Porte 3.1).
    ///
    /// Nodo requerido para registrar los datos de las pólizas de seguro que cubren los riesgos en el traslado de los bienes y/o mercancías.
    ///
    /// Se usa dentro de: [`Autotransporte`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `AseguraRespCivil` | requerido | `xs:string`; longitud de 3 a 50; patrón `[^\|]{3,50}` | Atributo requerido para registrar el nombre de la aseguradora que cubre los riesgos por responsabilidad civil del autotransporte utilizado para el traslado de los bienes y/o mercancías. |
    /// | `PolizaRespCivil` | requerido | `xs:string`; longitud de 3 a 30; patrón `[^\|]{3,30}` | Atributo requerido para registrar el número de póliza asignado por la aseguradora, que cubre los riesgos por responsabilidad civil del autotransporte utilizado para el traslado de los bienes y/o mercancías. |
    /// | `AseguraMedAmbiente` | opcional | `xs:string`; longitud de 3 a 50; patrón `[^\|]{3,50}` | Atributo condicional para registrar el nombre de la aseguradora, que cubre los posibles daños al medio ambiente cuando exista al menos una mercancía tipificada como material peligroso se debe registrar la información del atributo “AseguraMedAmbiente” (aplicable para los transportistas de materiales, residuos o remanentes y desechos peligrosos. |
    /// | `PolizaMedAmbiente` | opcional | `xs:string`; longitud de 3 a 30; patrón `[^\|]{3,30}` | Atributo condicional para registrar el número de póliza asignado por la aseguradora, que cubre los posibles daños al medio ambiente cuando exista al menos una mercancía tipificada como material peligroso se debe registrar la información del atributo “AseguraMedAmbiente” (aplicable para los transportistas de materiales, residuos o remanentes y desechos peligrosos). |
    /// | `AseguraCarga` | opcional | `xs:string`; longitud de 3 a 50; patrón `[^\|]{3,50}` | Atributo opcional para registrar el nombre de la aseguradora que cubre los riesgos de la carga (bienes y/o mercancías) del autotransporte utilizado para el traslado. |
    /// | `PolizaCarga` | opcional | `xs:string`; longitud de 3 a 30; patrón `[^\|]{3,30}` | Atributo opcional para expresar el número de póliza asignado por la aseguradora que cubre los riesgos de la carga (bienes y/o mercancías) del autotransporte utilizado para el traslado. |
    /// | `PrimaSeguro` | opcional | `tdCFDI:t_Importe` (`xs:decimal`); hasta 6 decimales; mínimo `0.000000`; patrón `[0-9]{1,18}(.[0-9]{1,6})?` | Atributo opcional para registrar el valor del importe por el cargo adicional convenido entre el transportista y el cliente, el cual será igual al valor de la prima del seguro contratado, conforme a lo establecido en la cláusula novena del Acuerdo por el que se homologa la Carta de Porte regulada por la Ley de Caminos, Puentes y Autotransporte Federal, con el complemento Carta Porte que debe acompañar al Comprobante Fiscal Digital por Internet (CFDI). |
    pub struct Seguros = "cartaporte31:Seguros";
    spec = SEGUROS_SPEC, attributes = &SEGUROS_ATTRIBUTES, children = &[];
}

static SEGUROS_ATTRIBUTES: [AttributeSpec; 7] = [
    AttributeSpec {
        name: "AseguraRespCivil",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{3,50}"],
            min_length: Some(3),
            max_length: Some(50),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el nombre de la aseguradora que cubre los riesgos por responsabilidad civil del autotransporte utilizado para el traslado de los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "PolizaRespCivil",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{3,30}"],
            min_length: Some(3),
            max_length: Some(30),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el número de póliza asignado por la aseguradora, que cubre los riesgos por responsabilidad civil del autotransporte utilizado para el traslado de los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "AseguraMedAmbiente",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{3,50}"],
            min_length: Some(3),
            max_length: Some(50),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar el nombre de la aseguradora, que cubre los posibles daños al medio ambiente cuando exista al menos una mercancía tipificada como material peligroso se debe registrar la información del atributo “AseguraMedAmbiente” (aplicable para los transportistas de materiales, residuos o remanentes y desechos peligrosos.",
    },
    AttributeSpec {
        name: "PolizaMedAmbiente",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{3,30}"],
            min_length: Some(3),
            max_length: Some(30),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar el número de póliza asignado por la aseguradora, que cubre los posibles daños al medio ambiente cuando exista al menos una mercancía tipificada como material peligroso se debe registrar la información del atributo “AseguraMedAmbiente” (aplicable para los transportistas de materiales, residuos o remanentes y desechos peligrosos).",
    },
    AttributeSpec {
        name: "AseguraCarga",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{3,50}"],
            min_length: Some(3),
            max_length: Some(50),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar el nombre de la aseguradora que cubre los riesgos de la carga (bienes y/o mercancías) del autotransporte utilizado para el traslado.",
    },
    AttributeSpec {
        name: "PolizaCarga",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{3,30}"],
            min_length: Some(3),
            max_length: Some(30),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el número de póliza asignado por la aseguradora que cubre los riesgos de la carga (bienes y/o mercancías) del autotransporte utilizado para el traslado.",
    },
    AttributeSpec {
        name: "PrimaSeguro",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_Importe"),
            base: "xs:decimal",
            patterns: &["[0-9]{1,18}(.[0-9]{1,6})?"],
            fraction_digits: Some(6),
            min_inclusive: Some("0.000000"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para registrar el valor del importe por el cargo adicional convenido entre el transportista y el cliente, el cual será igual al valor de la prima del seguro contratado, conforme a lo establecido en la cláusula novena del Acuerdo por el que se homologa la Carta de Porte regulada por la Ley de Caminos, Puentes y Autotransporte Federal, con el complemento Carta Porte que debe acompañar al Comprobante Fiscal Digital por Internet (CFDI).",
    },
];

static SEGUROS_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:Seguros",
    namespace: NAMESPACE,
    rust_type: "Seguros",
    documentation: "Nodo requerido para registrar los datos de las pólizas de seguro que cubren los riesgos en el traslado de los bienes y/o mercancías.",
    attributes: &SEGUROS_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Seguros>,
};

define_element! {
    /// Nodo `cartaporte31:Remolques` (Carta Porte 3.1).
    ///
    /// Nodo condicional para registrar los datos del(los) remolque(s) o semirremolque(s) que se adaptan al autotransporte para realizar el traslado de los bienes y/o mercancías.
    ///
    /// Se usa dentro de: [`Autotransporte`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cartaporte31:Remolque` | de 1 a 2 | [`Remolque`] |
    pub struct Remolques = "cartaporte31:Remolques";
    order = [
        "cartaporte31:Remolque",
    ];
    spec = REMOLQUES_SPEC, attributes = &[], children = &REMOLQUES_CHILDREN;
}

impl Remolques {
    /// Agrega un nuevo nodo hijo `cartaporte31:Remolque` (de 1 a 2) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar la información del(los) remolque(s) o semirremolque(s) que se adapta(n) al autotransporte para realizar el traslado de los bienes y/o mercancías.
    pub fn add_remolque(&mut self, attributes: impl IntoAttributes) -> &mut Remolque {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cartaporte31:Remolque`, uno por cada conjunto de atributos.
    pub fn multi_remolque<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_remolque(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cartaporte31:Remolque`.
    pub fn iter_remolque(&self) -> impl Iterator<Item = &Remolque> {
        self.node().elements::<Remolque>()
    }
}

static REMOLQUES_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "cartaporte31:Remolque",
    min_occurs: 1,
    max_occurs: Some(2),
    choice: None,
    element: &REMOLQUE_SPEC,
}];

static REMOLQUES_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:Remolques",
    namespace: NAMESPACE,
    rust_type: "Remolques",
    documentation: "Nodo condicional para registrar los datos del(los) remolque(s) o semirremolque(s) que se adaptan al autotransporte para realizar el traslado de los bienes y/o mercancías.",
    attributes: &[],
    children: &REMOLQUES_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Remolques>,
};

define_element! {
    /// Nodo `cartaporte31:Contenedor` (Carta Porte 3.1).
    ///
    /// Nodo opcional para registrar los datos del contenedor en el que se transportan los bienes y/o mercancías.
    ///
    /// Se usa dentro de: [`TransporteMaritimo`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TipoContenedor` | requerido | `catCartaPorte:c_ContenedorMaritimo` (catálogo) | Atributo requerido para registrar la clave de identificación correspondiente con el tipo de contenedor marítimo en el que se transportan los bienes y/o mercancías. |
    /// | `MatriculaContenedor` | opcional | `xs:string`; longitud de 11 a 15; patrón `[^\|]{11,15}` | Atributo condicional para registrar la matrícula o el número de identificación del contenedor marítimo en el que se transportan los bienes y/o mercancías, el cual está integrado por el código del propietario, el número de serie y el dígito de control correspondiente. |
    /// | `NumPrecinto` | opcional | `xs:string`; longitud de 5 a 20; patrón `[^\|]{5,20}` | Atributo condicional para registrar el número del sello o precinto de los contenedores marítimos que son utilizados para trasladar los bienes y/o mercancías. |
    /// | `IdCCPRelacionado` | opcional | `xs:string`; longitud 36; patrón `[C]{3}[a-f0-9A-F]{5}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{12}` | Atributo condicional para registrar el identificador del complemento Carta Porte (IdCCP) de un CFDI previamente certificado para el traslado de bienes o mercancías mediante autotransporte, únicamente aplica para traslados mediante ferri. |
    /// | `PlacaVMCCP` | opcional | `xs:string`; patrón `[^(?!.*\s)-]{5,7}` | Atributo condicional para registrar los caracteres alfanuméricos, sin guiones ni espacios de la placa vehicular del autotransporte registrado en el CFDI con complemento Carta Porte del autotransporte, únicamente aplica para traslado mediante ferri. |
    /// | `FechaCertificacionCCP` | opcional | `tdCFDI:t_FechaH` (`xs:dateTime`); patrón `(20[1-9][0-9])-(0[1-9]\|1[0-2])-(0[1-9]\|[12][0-9]\|3[01])T(([01][0-9]\|2[0-3]):[0-5][0-9]:[0-5][0-9])` | Atributo condicional para registrar la fecha y hora de certificación del CDFI con complemento Carta Porte del autotransporte, únicamente aplica para traslado mediante ferri. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cartaporte31:RemolquesCCP` | opcional | [`RemolquesCCP`] |
    pub struct ContenedorMaritimo = "cartaporte31:Contenedor";
    order = [
        "cartaporte31:RemolquesCCP",
    ];
    spec = CONTENEDOR_MARITIMO_SPEC, attributes = &CONTENEDOR_MARITIMO_ATTRIBUTES, children = &CONTENEDOR_MARITIMO_CHILDREN;
}

impl ContenedorMaritimo {
    /// Nodo hijo `cartaporte31:RemolquesCCP` (opcional), si existe.
    ///
    /// Nodo condicional para registrar los datos del(los) remolque(s) o semirremolque(s) que se adaptan al autotransporte que realizó el traslado de los bienes y/o mercancías registrado en el CFDI con complemento Carta Porte de autotransporte, únicamente aplica para traslado mediante ferri.
    pub fn remolques_ccp(&self) -> Option<&RemolquesCCP> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `cartaporte31:RemolquesCCP`, creándolo si no existe.
    pub fn remolques_ccp_mut(&mut self) -> &mut RemolquesCCP {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `cartaporte31:RemolquesCCP`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para registrar los datos del(los) remolque(s) o semirremolque(s) que se adaptan al autotransporte que realizó el traslado de los bienes y/o mercancías registrado en el CFDI con complemento Carta Porte de autotransporte, únicamente aplica para traslado mediante ferri.
    pub fn add_remolques_ccp(&mut self, attributes: impl IntoAttributes) -> &mut RemolquesCCP {
        ElementChildren::single_child_with(self, attributes)
    }
}

static CONTENEDOR_MARITIMO_ATTRIBUTES: [AttributeSpec; 6] = [
    AttributeSpec {
        name: "TipoContenedor",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_ContenedorMaritimo"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la clave de identificación correspondiente con el tipo de contenedor marítimo en el que se transportan los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "MatriculaContenedor",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{11,15}"],
            min_length: Some(11),
            max_length: Some(15),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar la matrícula o el número de identificación del contenedor marítimo en el que se transportan los bienes y/o mercancías, el cual está integrado por el código del propietario, el número de serie y el dígito de control correspondiente.",
    },
    AttributeSpec {
        name: "NumPrecinto",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{5,20}"],
            min_length: Some(5),
            max_length: Some(20),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar el número del sello o precinto de los contenedores marítimos que son utilizados para trasladar los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "IdCCPRelacionado",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &[
                "[C]{3}[a-f0-9A-F]{5}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{4}-[a-f0-9A-F]{12}",
            ],
            length: Some(36),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar el identificador del complemento Carta Porte (IdCCP) de un CFDI previamente certificado para el traslado de bienes o mercancías mediante autotransporte, únicamente aplica para traslados mediante ferri.",
    },
    AttributeSpec {
        name: "PlacaVMCCP",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^(?!.*\\s)-]{5,7}"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar los caracteres alfanuméricos, sin guiones ni espacios de la placa vehicular del autotransporte registrado en el CFDI con complemento Carta Porte del autotransporte, únicamente aplica para traslado mediante ferri.",
    },
    AttributeSpec {
        name: "FechaCertificacionCCP",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("tdCFDI:t_FechaH"),
            base: "xs:dateTime",
            patterns: &[
                "(20[1-9][0-9])-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T(([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9])",
            ],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo condicional para registrar la fecha y hora de certificación del CDFI con complemento Carta Porte del autotransporte, únicamente aplica para traslado mediante ferri.",
    },
];

static CONTENEDOR_MARITIMO_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "cartaporte31:RemolquesCCP",
    min_occurs: 0,
    max_occurs: Some(1),
    choice: None,
    element: &REMOLQUES_CCP_SPEC,
}];

static CONTENEDOR_MARITIMO_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:Contenedor",
    namespace: NAMESPACE,
    rust_type: "ContenedorMaritimo",
    documentation: "Nodo opcional para registrar los datos del contenedor en el que se transportan los bienes y/o mercancías.",
    attributes: &CONTENEDOR_MARITIMO_ATTRIBUTES,
    children: &CONTENEDOR_MARITIMO_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ContenedorMaritimo>,
};

define_element! {
    /// Nodo `cartaporte31:DerechosDePaso` (Carta Porte 3.1).
    ///
    /// Nodo opcional para registrar los tipos de derechos de paso cubiertos por el transportista en las vías férreas de las cuales no es concesionario o asignatario, así como la distancia establecida en kilómetros.
    ///
    /// Se usa dentro de: [`TransporteFerroviario`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TipoDerechoDePaso` | requerido | `catCartaPorte:c_DerechosDePaso` (catálogo) | Atributo requerido para registrar la clave del derecho de paso pagado por el transportista en las vías férreas de las cuales no es concesionario o asignatario. |
    /// | `KilometrajePagado` | requerido | `xs:decimal`; hasta 2 decimales; mínimo `0.01` | Atributo requerido para registrar el total de kilómetros pagados por el transportista en las vías férreas de las cuales no es concesionario o asignatario con el derecho de paso. |
    pub struct DerechosDePaso = "cartaporte31:DerechosDePaso";
    spec = DERECHOS_DE_PASO_SPEC, attributes = &DERECHOS_DE_PASO_ATTRIBUTES, children = &[];
}

static DERECHOS_DE_PASO_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "TipoDerechoDePaso",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_DerechosDePaso"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la clave del derecho de paso pagado por el transportista en las vías férreas de las cuales no es concesionario o asignatario.",
    },
    AttributeSpec {
        name: "KilometrajePagado",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(2),
            min_inclusive: Some("0.01"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el total de kilómetros pagados por el transportista en las vías férreas de las cuales no es concesionario o asignatario con el derecho de paso.",
    },
];

static DERECHOS_DE_PASO_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:DerechosDePaso",
    namespace: NAMESPACE,
    rust_type: "DerechosDePaso",
    documentation: "Nodo opcional para registrar los tipos de derechos de paso cubiertos por el transportista en las vías férreas de las cuales no es concesionario o asignatario, así como la distancia establecida en kilómetros.",
    attributes: &DERECHOS_DE_PASO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DerechosDePaso>,
};

define_element! {
    /// Nodo `cartaporte31:Carro` (Carta Porte 3.1).
    ///
    /// Nodo requerido para registrar la información que permite identificar el (los) carro(s) en el (los) que se trasladan los bienes y/o mercancías por vía férrea.
    ///
    /// Se usa dentro de: [`TransporteFerroviario`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TipoCarro` | requerido | `catCartaPorte:c_TipoCarro` (catálogo) | Atributo requerido para registrar la clave del tipo de carro utilizado para el traslado de los bienes y/o mercancías por vía férrea. |
    /// | `MatriculaCarro` | requerido | `xs:string`; longitud de 6 a 15; patrón `[^\|]{6,15}` | Atributo requerido para registrar el número de contenedor, carro de ferrocarril o número económico del vehículo en el que se trasladan los bienes y/o mercancías por vía férrea. |
    /// | `GuiaCarro` | requerido | `xs:string`; longitud de 1 a 15; patrón `[^\|]{1,15}` | Atributo requerido para registrar el número de guía asignado al contenedor, carro de ferrocarril o vehículo, en el que se trasladan los bienes y/o mercancías por vía férrea. |
    /// | `ToneladasNetasCarro` | requerido | `xs:decimal`; hasta 3 decimales; mínimo `0.001` | Atributo requerido para registrar la cantidad de las toneladas netas depositadas en el contenedor, carro de ferrocarril o vehículo en el que se trasladan los bienes y/o mercancías por vía férrea. |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cartaporte31:Contenedor` | 0 o más | [`ContenedorFerroviario`] |
    pub struct Carro = "cartaporte31:Carro";
    order = [
        "cartaporte31:Contenedor",
    ];
    spec = CARRO_SPEC, attributes = &CARRO_ATTRIBUTES, children = &CARRO_CHILDREN;
}

impl Carro {
    /// Agrega un nuevo nodo hijo `cartaporte31:Contenedor` (0 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo condicional para especificar el tipo de contenedor o vagón en el que se trasladan los bienes y/o mercancías por vía férrea.
    pub fn add_contenedor(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut ContenedorFerroviario {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cartaporte31:Contenedor`, uno por cada conjunto de atributos.
    pub fn multi_contenedor<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_contenedor(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cartaporte31:Contenedor`.
    pub fn iter_contenedor(&self) -> impl Iterator<Item = &ContenedorFerroviario> {
        self.node().elements::<ContenedorFerroviario>()
    }
}

static CARRO_ATTRIBUTES: [AttributeSpec; 4] = [
    AttributeSpec {
        name: "TipoCarro",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_TipoCarro"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la clave del tipo de carro utilizado para el traslado de los bienes y/o mercancías por vía férrea.",
    },
    AttributeSpec {
        name: "MatriculaCarro",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{6,15}"],
            min_length: Some(6),
            max_length: Some(15),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el número de contenedor, carro de ferrocarril o número económico del vehículo en el que se trasladan los bienes y/o mercancías por vía férrea.",
    },
    AttributeSpec {
        name: "GuiaCarro",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^|]{1,15}"],
            min_length: Some(1),
            max_length: Some(15),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar el número de guía asignado al contenedor, carro de ferrocarril o vehículo, en el que se trasladan los bienes y/o mercancías por vía férrea.",
    },
    AttributeSpec {
        name: "ToneladasNetasCarro",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(3),
            min_inclusive: Some("0.001"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la cantidad de las toneladas netas depositadas en el contenedor, carro de ferrocarril o vehículo en el que se trasladan los bienes y/o mercancías por vía férrea.",
    },
];

static CARRO_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "cartaporte31:Contenedor",
    min_occurs: 0,
    max_occurs: None,
    choice: None,
    element: &CONTENEDOR_FERROVIARIO_SPEC,
}];

static CARRO_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:Carro",
    namespace: NAMESPACE,
    rust_type: "Carro",
    documentation: "Nodo requerido para registrar la información que permite identificar el (los) carro(s) en el (los) que se trasladan los bienes y/o mercancías por vía férrea.",
    attributes: &CARRO_ATTRIBUTES,
    children: &CARRO_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Carro>,
};

define_element! {
    /// Nodo `cartaporte31:PartesTransporte` (Carta Porte 3.1).
    ///
    /// Nodo condicional para indicar los datos de las partes del transporte de las cuales el emisor del comprobante es distinto al dueño de las mismas, por ejemplo: vehículos, máquinas, contenedores, plataformas, entre otros, etc; mismos que son utilizados para el traslado de los bienes y/o mercancías.
    ///
    /// Se usa dentro de: [`TiposFigura`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `ParteTransporte` | requerido | `catCartaPorte:c_ParteTransporte` (catálogo) | Atributo requerido para registrar información de la parte del transporte de la cual el emisor del comprobante es distinto al dueño de la misma, por ejemplo: vehículos, máquinas, contenedores, plataformas, etc; que se utilicen para el traslado de los bienes y/o mercancías. |
    pub struct PartesTransporte = "cartaporte31:PartesTransporte";
    spec = PARTES_TRANSPORTE_SPEC, attributes = &PARTES_TRANSPORTE_ATTRIBUTES, children = &[];
}

static PARTES_TRANSPORTE_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "ParteTransporte",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        type_name: Some("catCartaPorte:c_ParteTransporte"),
        base: "xs:string",
        catalog: true,
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo requerido para registrar información de la parte del transporte de la cual el emisor del comprobante es distinto al dueño de la misma, por ejemplo: vehículos, máquinas, contenedores, plataformas, etc; que se utilicen para el traslado de los bienes y/o mercancías.",
}];

static PARTES_TRANSPORTE_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:PartesTransporte",
    namespace: NAMESPACE,
    rust_type: "PartesTransporte",
    documentation: "Nodo condicional para indicar los datos de las partes del transporte de las cuales el emisor del comprobante es distinto al dueño de las mismas, por ejemplo: vehículos, máquinas, contenedores, plataformas, entre otros, etc; mismos que son utilizados para el traslado de los bienes y/o mercancías.",
    attributes: &PARTES_TRANSPORTE_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<PartesTransporte>,
};

define_element! {
    /// Nodo `cartaporte31:Remolque` (Carta Porte 3.1).
    ///
    /// Nodo requerido para expresar la información del(los) remolque(s) o semirremolque(s) que se adapta(n) al autotransporte para realizar el traslado de los bienes y/o mercancías.
    ///
    /// Se usa dentro de: [`Remolques`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `SubTipoRem` | requerido | `catCartaPorte:c_SubTipoRem` (catálogo) | Atributo requerido para expresar la clave del subtipo de remolque o semirremolques que se emplean con el autotransporte para el traslado de los bienes y/o mercancías. |
    /// | `Placa` | requerido | `xs:string`; patrón `[^(?!.*\s)-]{5,7}` | Atributo requerido para registrar los caracteres alfanuméricos, sin guiones ni espacios de la placa vehicular del remolque o semirremolque que es utilizado para transportar los bienes y/o mercancías. |
    pub struct Remolque = "cartaporte31:Remolque";
    spec = REMOLQUE_SPEC, attributes = &REMOLQUE_ATTRIBUTES, children = &[];
}

static REMOLQUE_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "SubTipoRem",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_SubTipoRem"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave del subtipo de remolque o semirremolques que se emplean con el autotransporte para el traslado de los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "Placa",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^(?!.*\\s)-]{5,7}"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar los caracteres alfanuméricos, sin guiones ni espacios de la placa vehicular del remolque o semirremolque que es utilizado para transportar los bienes y/o mercancías.",
    },
];

static REMOLQUE_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:Remolque",
    namespace: NAMESPACE,
    rust_type: "Remolque",
    documentation: "Nodo requerido para expresar la información del(los) remolque(s) o semirremolque(s) que se adapta(n) al autotransporte para realizar el traslado de los bienes y/o mercancías.",
    attributes: &REMOLQUE_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<Remolque>,
};

define_element! {
    /// Nodo `cartaporte31:RemolquesCCP` (Carta Porte 3.1).
    ///
    /// Nodo condicional para registrar los datos del(los) remolque(s) o semirremolque(s) que se adaptan al autotransporte que realizó el traslado de los bienes y/o mercancías registrado en el CFDI con complemento Carta Porte de autotransporte, únicamente aplica para traslado mediante ferri.
    ///
    /// Se usa dentro de: [`ContenedorMaritimo`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `cartaporte31:RemolqueCCP` | de 1 a 2 | [`RemolqueCCP`] |
    pub struct RemolquesCCP = "cartaporte31:RemolquesCCP";
    order = [
        "cartaporte31:RemolqueCCP",
    ];
    spec = REMOLQUES_CCP_SPEC, attributes = &[], children = &REMOLQUES_CCP_CHILDREN;
}

impl RemolquesCCP {
    /// Agrega un nuevo nodo hijo `cartaporte31:RemolqueCCP` (de 1 a 2) con los atributos indicados y lo devuelve.
    ///
    /// Nodo requerido para expresar la información del(los) remolque(s) o semirremolque(s) que se adapta(n) al autotransporte que realizó el traslado de los bienes y/o mercancías registrado en el CFDI con complemento Carta Porte, únicamente aplica para traslado mediante ferri.
    pub fn add_remolque_ccp(&mut self, attributes: impl IntoAttributes) -> &mut RemolqueCCP {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `cartaporte31:RemolqueCCP`, uno por cada conjunto de atributos.
    pub fn multi_remolque_ccp<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_remolque_ccp(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `cartaporte31:RemolqueCCP`.
    pub fn iter_remolque_ccp(&self) -> impl Iterator<Item = &RemolqueCCP> {
        self.node().elements::<RemolqueCCP>()
    }
}

static REMOLQUES_CCP_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "cartaporte31:RemolqueCCP",
    min_occurs: 1,
    max_occurs: Some(2),
    choice: None,
    element: &REMOLQUE_CCP_SPEC,
}];

static REMOLQUES_CCP_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:RemolquesCCP",
    namespace: NAMESPACE,
    rust_type: "RemolquesCCP",
    documentation: "Nodo condicional para registrar los datos del(los) remolque(s) o semirremolque(s) que se adaptan al autotransporte que realizó el traslado de los bienes y/o mercancías registrado en el CFDI con complemento Carta Porte de autotransporte, únicamente aplica para traslado mediante ferri.",
    attributes: &[],
    children: &REMOLQUES_CCP_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<RemolquesCCP>,
};

define_element! {
    /// Nodo `cartaporte31:Contenedor` (Carta Porte 3.1).
    ///
    /// Nodo condicional para especificar el tipo de contenedor o vagón en el que se trasladan los bienes y/o mercancías por vía férrea.
    ///
    /// Se usa dentro de: [`Carro`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TipoContenedor` | requerido | `catCartaPorte:c_Contenedor` (catálogo) | Atributo requerido para registrar la clave con la que se identifica al tipo de contenedor o el vagón en el que se realiza el traslado de los bienes y/o mercancías. |
    /// | `PesoContenedorVacio` | requerido | `xs:decimal`; hasta 3 decimales; mínimo `0.001` | Atributo requerido para registrar en kilogramos, el peso del contenedor vacío en el que se trasladan los bienes y/o mercancías. |
    /// | `PesoNetoMercancia` | requerido | `xs:decimal`; hasta 3 decimales; mínimo `0.001` | Atributo requerido para registrar en kilogramos el peso neto de los bienes y/o mercancías que son trasladados en el contenedor. |
    pub struct ContenedorFerroviario = "cartaporte31:Contenedor";
    spec = CONTENEDOR_FERROVIARIO_SPEC, attributes = &CONTENEDOR_FERROVIARIO_ATTRIBUTES, children = &[];
}

static CONTENEDOR_FERROVIARIO_ATTRIBUTES: [AttributeSpec; 3] = [
    AttributeSpec {
        name: "TipoContenedor",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_Contenedor"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar la clave con la que se identifica al tipo de contenedor o el vagón en el que se realiza el traslado de los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "PesoContenedorVacio",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(3),
            min_inclusive: Some("0.001"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar en kilogramos, el peso del contenedor vacío en el que se trasladan los bienes y/o mercancías.",
    },
    AttributeSpec {
        name: "PesoNetoMercancia",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(3),
            min_inclusive: Some("0.001"),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar en kilogramos el peso neto de los bienes y/o mercancías que son trasladados en el contenedor.",
    },
];

static CONTENEDOR_FERROVIARIO_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:Contenedor",
    namespace: NAMESPACE,
    rust_type: "ContenedorFerroviario",
    documentation: "Nodo condicional para especificar el tipo de contenedor o vagón en el que se trasladan los bienes y/o mercancías por vía férrea.",
    attributes: &CONTENEDOR_FERROVIARIO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<ContenedorFerroviario>,
};

define_element! {
    /// Nodo `cartaporte31:RemolqueCCP` (Carta Porte 3.1).
    ///
    /// Nodo requerido para expresar la información del(los) remolque(s) o semirremolque(s) que se adapta(n) al autotransporte que realizó el traslado de los bienes y/o mercancías registrado en el CFDI con complemento Carta Porte, únicamente aplica para traslado mediante ferri.
    ///
    /// Se usa dentro de: [`RemolquesCCP`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `SubTipoRemCCP` | requerido | `catCartaPorte:c_SubTipoRem` (catálogo) | Atributo requerido para expresar la clave del subtipo de remolque o semirremolques que se emplean con el autotransporte que realizó el traslado de los bienes y/o mercancías registrado en el CFDI con complemento Carta Porte, únicamente aplica para traslado mediante ferri. |
    /// | `PlacaCCP` | requerido | `xs:string`; patrón `[^(?!.*\s)-]{5,7}` | Atributo requerido para registrar los caracteres alfanuméricos, sin guiones ni espacios de la placa del remolque o semirremolque registrado en el CFDI con complemento Carta Porte, únicamente aplica para traslado mediante ferri. |
    pub struct RemolqueCCP = "cartaporte31:RemolqueCCP";
    spec = REMOLQUE_CCP_SPEC, attributes = &REMOLQUE_CCP_ATTRIBUTES, children = &[];
}

static REMOLQUE_CCP_ATTRIBUTES: [AttributeSpec; 2] = [
    AttributeSpec {
        name: "SubTipoRemCCP",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("catCartaPorte:c_SubTipoRem"),
            base: "xs:string",
            catalog: true,
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la clave del subtipo de remolque o semirremolques que se emplean con el autotransporte que realizó el traslado de los bienes y/o mercancías registrado en el CFDI con complemento Carta Porte, únicamente aplica para traslado mediante ferri.",
    },
    AttributeSpec {
        name: "PlacaCCP",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[^(?!.*\\s)-]{5,7}"],
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para registrar los caracteres alfanuméricos, sin guiones ni espacios de la placa del remolque o semirremolque registrado en el CFDI con complemento Carta Porte, únicamente aplica para traslado mediante ferri.",
    },
];

static REMOLQUE_CCP_SPEC: ElementSpec = ElementSpec {
    name: "cartaporte31:RemolqueCCP",
    namespace: NAMESPACE,
    rust_type: "RemolqueCCP",
    documentation: "Nodo requerido para expresar la información del(los) remolque(s) o semirremolque(s) que se adapta(n) al autotransporte que realizó el traslado de los bienes y/o mercancías registrado en el CFDI con complemento Carta Porte, únicamente aplica para traslado mediante ferri.",
    attributes: &REMOLQUE_CCP_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<RemolqueCCP>,
};
