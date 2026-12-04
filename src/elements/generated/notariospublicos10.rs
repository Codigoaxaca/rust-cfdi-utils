// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Notarios Públicos 1.0.
//!
//! Elementos generados a partir del esquema XSD del SAT <http://www.sat.gob.mx/sitio_internet/cfd/notariospublicos/notariospublicos.xsd>.
//!
//! | Dato | Valor |
//! |---|---|
//! | Espacio de nombres | `http://www.sat.gob.mx/notariospublicos` |
//! | Prefijo | `notariospublicos` |
//! | Esquema XSD | <http://www.sat.gob.mx/sitio_internet/cfd/notariospublicos/notariospublicos.xsd> |
//! | Uso | Complemento del comprobante (`cfdi:Complemento`) |
//! | Elemento raíz | [`NotariosPublicos`] |

#![allow(clippy::doc_lazy_continuation)]

use crate::elements::spec::{
    AttributeSpec, ChildSpec, ChoiceSpec, ElementSpec, SchemaKind, SchemaSpec, ValueSpec,
};
use crate::elements::{ElementChildren, NodeWrapper, define_element};
use crate::nodes::IntoAttributes;

/// Espacio de nombres XML de Notarios Públicos 1.0.
pub const NAMESPACE: &str = "http://www.sat.gob.mx/notariospublicos";
/// Prefijo canónico del SAT para Notarios Públicos 1.0.
pub const PREFIX: &str = "notariospublicos";
/// Ubicación pública del esquema XSD.
pub const XSD_LOCATION: &str =
    "http://www.sat.gob.mx/sitio_internet/cfd/notariospublicos/notariospublicos.xsd";

/// Metadatos del esquema de Notarios Públicos 1.0.
pub static SCHEMA: SchemaSpec = SchemaSpec {
    module: "notariospublicos10",
    title: "Notarios Públicos 1.0",
    kind: SchemaKind::Complemento,
    prefix: PREFIX,
    namespace: NAMESPACE,
    xsd_location: XSD_LOCATION,
    roots: &[&NOTARIOS_PUBLICOS_SPEC],
};

define_element! {
    /// Nodo `notariospublicos:NotariosPublicos` (Notarios Públicos 1.0).
    ///
    /// Complemento al Comprobante Fiscal Digital a través de Internet (CFDI) para el manejo de la enajenación de bienes inmuebles o servidumbres de paso con indemnización o contraprestación en una sola exhibición.
    ///
    /// Es el elemento raíz del esquema: al crearlo ya incluye la declaración del espacio de nombres, la ubicación del esquema y la versión:
    ///
    /// - `xmlns:notariospublicos="http://www.sat.gob.mx/notariospublicos"`
    /// - `xsi:schemaLocation="http://www.sat.gob.mx/notariospublicos http://www.sat.gob.mx/sitio_internet/cfd/notariospublicos/notariospublicos.xsd"`
    /// - `Version="1.0"`
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Version` | requerido, fijo `1.0` | `xs:string` | Atributo requerido para la expresión de la versión del complemento |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `notariospublicos:DescInmuebles` | requerido | [`DescInmuebles`] |
    /// | `notariospublicos:DatosOperacion` | requerido | [`DatosOperacion`] |
    /// | `notariospublicos:DatosNotario` | requerido | [`DatosNotario`] |
    /// | `notariospublicos:DatosEnajenante` | requerido | [`DatosEnajenante`] |
    /// | `notariospublicos:DatosAdquiriente` | requerido | [`DatosAdquiriente`] |
    pub struct NotariosPublicos = "notariospublicos:NotariosPublicos";
    order = [
        "notariospublicos:DescInmuebles",
        "notariospublicos:DatosOperacion",
        "notariospublicos:DatosNotario",
        "notariospublicos:DatosEnajenante",
        "notariospublicos:DatosAdquiriente",
    ];
    fixed = [
        ("xmlns:notariospublicos", "http://www.sat.gob.mx/notariospublicos"),
        ("xsi:schemaLocation", "http://www.sat.gob.mx/notariospublicos http://www.sat.gob.mx/sitio_internet/cfd/notariospublicos/notariospublicos.xsd"),
        ("Version", "1.0"),
    ];
    spec = NOTARIOS_PUBLICOS_SPEC, attributes = &NOTARIOS_PUBLICOS_ATTRIBUTES, children = &NOTARIOS_PUBLICOS_CHILDREN;
}

impl NotariosPublicos {
    /// Nodo hijo `notariospublicos:DescInmuebles` (requerido), si existe.
    ///
    /// Nodo que contiene las descripciones del inmueble o inmuebles objeto del acto otorgado.
    pub fn desc_inmuebles(&self) -> Option<&DescInmuebles> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `notariospublicos:DescInmuebles`, creándolo si no existe.
    pub fn desc_inmuebles_mut(&mut self) -> &mut DescInmuebles {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `notariospublicos:DescInmuebles`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo que contiene las descripciones del inmueble o inmuebles objeto del acto otorgado.
    pub fn add_desc_inmuebles(&mut self, attributes: impl IntoAttributes) -> &mut DescInmuebles {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `notariospublicos:DatosOperacion` (requerido), si existe.
    ///
    /// Nodo para definir los detalles de la operación.
    pub fn datos_operacion(&self) -> Option<&DatosOperacion> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `notariospublicos:DatosOperacion`, creándolo si no existe.
    pub fn datos_operacion_mut(&mut self) -> &mut DatosOperacion {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `notariospublicos:DatosOperacion`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo para definir los detalles de la operación.
    pub fn add_datos_operacion(&mut self, attributes: impl IntoAttributes) -> &mut DatosOperacion {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `notariospublicos:DatosNotario` (requerido), si existe.
    pub fn datos_notario(&self) -> Option<&DatosNotario> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `notariospublicos:DatosNotario`, creándolo si no existe.
    pub fn datos_notario_mut(&mut self) -> &mut DatosNotario {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `notariospublicos:DatosNotario`, le agrega los atributos indicados y lo devuelve.
    pub fn add_datos_notario(&mut self, attributes: impl IntoAttributes) -> &mut DatosNotario {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `notariospublicos:DatosEnajenante` (requerido), si existe.
    ///
    /// Nodo para capturar los datos del enajenante o enajenantes, o en el caso de servidumbres de paso del propietario o poseedores o propietarios o poseedores del predio sirviente.
    pub fn datos_enajenante(&self) -> Option<&DatosEnajenante> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `notariospublicos:DatosEnajenante`, creándolo si no existe.
    pub fn datos_enajenante_mut(&mut self) -> &mut DatosEnajenante {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `notariospublicos:DatosEnajenante`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo para capturar los datos del enajenante o enajenantes, o en el caso de servidumbres de paso del propietario o poseedores o propietarios o poseedores del predio sirviente.
    pub fn add_datos_enajenante(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut DatosEnajenante {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `notariospublicos:DatosAdquiriente` (requerido), si existe.
    ///
    /// Nodo para capturar los datos del adquiriente, adquirientes o propietario, o propietarios o poseedores, en caso de servidumbres de paso.
    pub fn datos_adquiriente(&self) -> Option<&DatosAdquiriente> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `notariospublicos:DatosAdquiriente`, creándolo si no existe.
    pub fn datos_adquiriente_mut(&mut self) -> &mut DatosAdquiriente {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `notariospublicos:DatosAdquiriente`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo para capturar los datos del adquiriente, adquirientes o propietario, o propietarios o poseedores, en caso de servidumbres de paso.
    pub fn add_datos_adquiriente(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut DatosAdquiriente {
        ElementChildren::single_child_with(self, attributes)
    }
}

static NOTARIOS_PUBLICOS_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "Version",
    required: true,
    fixed: Some("1.0"),
    default: None,
    value: ValueSpec {
        base: "xs:string",
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo requerido para la expresión de la versión del complemento",
}];

static NOTARIOS_PUBLICOS_CHILDREN: [ChildSpec; 5] = [
    ChildSpec {
        name: "notariospublicos:DescInmuebles",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &DESC_INMUEBLES_SPEC,
    },
    ChildSpec {
        name: "notariospublicos:DatosOperacion",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &DATOS_OPERACION_SPEC,
    },
    ChildSpec {
        name: "notariospublicos:DatosNotario",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &DATOS_NOTARIO_SPEC,
    },
    ChildSpec {
        name: "notariospublicos:DatosEnajenante",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &DATOS_ENAJENANTE_SPEC,
    },
    ChildSpec {
        name: "notariospublicos:DatosAdquiriente",
        min_occurs: 1,
        max_occurs: Some(1),
        choice: None,
        element: &DATOS_ADQUIRIENTE_SPEC,
    },
];

static NOTARIOS_PUBLICOS_SPEC: ElementSpec = ElementSpec {
    name: "notariospublicos:NotariosPublicos",
    namespace: NAMESPACE,
    rust_type: "NotariosPublicos",
    documentation: "Complemento al Comprobante Fiscal Digital a través de Internet (CFDI) para el manejo de la enajenación de bienes inmuebles o servidumbres de paso con indemnización o contraprestación en una sola exhibición.",
    attributes: &NOTARIOS_PUBLICOS_ATTRIBUTES,
    children: &NOTARIOS_PUBLICOS_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<NotariosPublicos>,
};

define_element! {
    /// Nodo `notariospublicos:DescInmuebles` (Notarios Públicos 1.0).
    ///
    /// Nodo que contiene las descripciones del inmueble o inmuebles objeto del acto otorgado.
    ///
    /// Se usa dentro de: [`NotariosPublicos`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `notariospublicos:DescInmueble` | 1 o más | [`DescInmueble`] |
    pub struct DescInmuebles = "notariospublicos:DescInmuebles";
    order = [
        "notariospublicos:DescInmueble",
    ];
    spec = DESC_INMUEBLES_SPEC, attributes = &[], children = &DESC_INMUEBLES_CHILDREN;
}

impl DescInmuebles {
    /// Agrega un nuevo nodo hijo `notariospublicos:DescInmueble` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo para describir el inmueble o inmuebles objeto del acto otorgado.
    pub fn add_desc_inmueble(&mut self, attributes: impl IntoAttributes) -> &mut DescInmueble {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `notariospublicos:DescInmueble`, uno por cada conjunto de atributos.
    pub fn multi_desc_inmueble<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_desc_inmueble(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `notariospublicos:DescInmueble`.
    pub fn iter_desc_inmueble(&self) -> impl Iterator<Item = &DescInmueble> {
        self.node().elements::<DescInmueble>()
    }
}

static DESC_INMUEBLES_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "notariospublicos:DescInmueble",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &DESC_INMUEBLE_SPEC,
}];

static DESC_INMUEBLES_SPEC: ElementSpec = ElementSpec {
    name: "notariospublicos:DescInmuebles",
    namespace: NAMESPACE,
    rust_type: "DescInmuebles",
    documentation: "Nodo que contiene las descripciones del inmueble o inmuebles objeto del acto otorgado.",
    attributes: &[],
    children: &DESC_INMUEBLES_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DescInmuebles>,
};

define_element! {
    /// Nodo `notariospublicos:DatosOperacion` (Notarios Públicos 1.0).
    ///
    /// Nodo para definir los detalles de la operación.
    ///
    /// Se usa dentro de: [`NotariosPublicos`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `NumInstrumentoNotarial` | requerido | `xs:int`; mínimo `1`; máximo `999999` | Atributo requerido que indica el número del instrumento Notarial donde consta la operación |
    /// | `FechaInstNotarial` | requerido | `xs:date` | Atributo requerido que indica la fecha de firma del instrumento Notarial |
    /// | `MontoOperacion` | requerido | `notariospublicos:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el monto de la contraprestación, indemnización o valor de la operación. |
    /// | `Subtotal` | requerido | `notariospublicos:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el subtotal de la contraprestación, indemnización o su valor en la operación |
    /// | `IVA` | requerido | `notariospublicos:t_Importe` (`xs:decimal`); hasta 6 decimales | Atributo requerido para expresar el IVA de la contraprestación, indemnización o su valor en la operación |
    pub struct DatosOperacion = "notariospublicos:DatosOperacion";
    spec = DATOS_OPERACION_SPEC, attributes = &DATOS_OPERACION_ATTRIBUTES, children = &[];
}

static DATOS_OPERACION_ATTRIBUTES: [AttributeSpec; 5] = [
    AttributeSpec {
        name: "NumInstrumentoNotarial",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:int",
            min_inclusive: Some("1"),
            max_inclusive: Some("999999"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que indica el número del instrumento Notarial donde consta la operación",
    },
    AttributeSpec {
        name: "FechaInstNotarial",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:date",
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que indica la fecha de firma del instrumento Notarial",
    },
    AttributeSpec {
        name: "MontoOperacion",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("notariospublicos:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el monto de la contraprestación, indemnización o valor de la operación.",
    },
    AttributeSpec {
        name: "Subtotal",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("notariospublicos:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el subtotal de la contraprestación, indemnización o su valor en la operación",
    },
    AttributeSpec {
        name: "IVA",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("notariospublicos:t_Importe"),
            base: "xs:decimal",
            fraction_digits: Some(6),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el IVA de la contraprestación, indemnización o su valor en la operación",
    },
];

static DATOS_OPERACION_SPEC: ElementSpec = ElementSpec {
    name: "notariospublicos:DatosOperacion",
    namespace: NAMESPACE,
    rust_type: "DatosOperacion",
    documentation: "Nodo para definir los detalles de la operación.",
    attributes: &DATOS_OPERACION_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DatosOperacion>,
};

define_element! {
    /// Nodo `notariospublicos:DatosNotario` (Notarios Públicos 1.0).
    ///
    /// Se usa dentro de: [`NotariosPublicos`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `CURP` | requerido | `notariospublicos:t_CURP` (`xs:string`); longitud 18; patrón `[A-Z][A,E,I,O,U,X][A-Z]{2}[0-9]{2}[0-1][0-9][0-3][0-9][M,H,X][A-Z]{2}[B,C,D,F,G,H,J,K,L,M,N,Ñ,P,Q,R,S,T,V,W,X,Y,Z]{3}[0-9,A-Z][0-9]` | Atributo requerido para expresar la CURP del notario |
    /// | `NumNotaria` | requerido | `xs:int`; mínimo `1`; máximo `999` | Atributo requerido para indicar el número de la Notaria que realizar la operación. |
    /// | `EntidadFederativa` | requerido | `notariospublicos:t_EntidadFederativa` (`xs:string`); 32 valores posibles | Entidad Federativa donde se ubica la Notaria conforme al catálogo publicado en el portal del SAT en internet. |
    /// | `Adscripcion` | opcional | `xs:string`; longitud de 1 a 255 | Atributo opcional que expresa el señalamiento del notario a la plaza a la que se encuentra adscrito |
    pub struct DatosNotario = "notariospublicos:DatosNotario";
    spec = DATOS_NOTARIO_SPEC, attributes = &DATOS_NOTARIO_ATTRIBUTES, children = &[];
}

static DATOS_NOTARIO_ATTRIBUTES: [AttributeSpec; 4] = [
    AttributeSpec {
        name: "CURP",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("notariospublicos:t_CURP"),
            base: "xs:string",
            patterns: &[
                "[A-Z][A,E,I,O,U,X][A-Z]{2}[0-9]{2}[0-1][0-9][0-3][0-9][M,H,X][A-Z]{2}[B,C,D,F,G,H,J,K,L,M,N,Ñ,P,Q,R,S,T,V,W,X,Y,Z]{3}[0-9,A-Z][0-9]",
            ],
            length: Some(18),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la CURP del notario",
    },
    AttributeSpec {
        name: "NumNotaria",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:int",
            min_inclusive: Some("1"),
            max_inclusive: Some("999"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para indicar el número de la Notaria que realizar la operación.",
    },
    AttributeSpec {
        name: "EntidadFederativa",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("notariospublicos:t_EntidadFederativa"),
            base: "xs:string",
            enumeration: &[
                "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12", "13", "14",
                "15", "16", "17", "18", "19", "20", "21", "22", "23", "24", "25", "26", "27", "28",
                "29", "30", "31", "32",
            ],
            ..ValueSpec::DEFAULT
        },
        documentation: "Entidad Federativa donde se ubica la Notaria conforme al catálogo publicado en el portal del SAT en internet.",
    },
    AttributeSpec {
        name: "Adscripcion",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(255),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que expresa el señalamiento del notario a la plaza a la que se encuentra adscrito",
    },
];

static DATOS_NOTARIO_SPEC: ElementSpec = ElementSpec {
    name: "notariospublicos:DatosNotario",
    namespace: NAMESPACE,
    rust_type: "DatosNotario",
    documentation: "",
    attributes: &DATOS_NOTARIO_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DatosNotario>,
};

define_element! {
    /// Nodo `notariospublicos:DatosEnajenante` (Notarios Públicos 1.0).
    ///
    /// Nodo para capturar los datos del enajenante o enajenantes, o en el caso de servidumbres de paso del propietario o poseedores o propietarios o poseedores del predio sirviente.
    ///
    /// Se usa dentro de: [`NotariosPublicos`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `CoproSocConyugalE` | requerido | `xs:string`; valores: `Si`, `No` | Atributo requerido que expresa si es copropiedad o sociedad conyugal |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `notariospublicos:DatosUnEnajenante` | opcional, opción A | [`DatosUnEnajenante`] |
    /// | `notariospublicos:DatosEnajenantesCopSC` | opcional, opción A | [`DatosEnajenantesCopSC`] |
    ///
    /// Los nodos de la opción A son excluyentes entre sí (se usan requerido de ellos).
    pub struct DatosEnajenante = "notariospublicos:DatosEnajenante";
    order = [
        "notariospublicos:DatosUnEnajenante",
        "notariospublicos:DatosEnajenantesCopSC",
    ];
    spec = DATOS_ENAJENANTE_SPEC, attributes = &DATOS_ENAJENANTE_ATTRIBUTES, children = &DATOS_ENAJENANTE_CHILDREN;
}

impl DatosEnajenante {
    /// Nodo hijo `notariospublicos:DatosUnEnajenante` (opcional), si existe.
    ///
    /// Nodo para capturar los datos del enajenante o del propietario o poseedor del predio sirviente en caso de ser solo uno.
    pub fn datos_un_enajenante(&self) -> Option<&DatosUnEnajenante> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `notariospublicos:DatosUnEnajenante`, creándolo si no existe.
    pub fn datos_un_enajenante_mut(&mut self) -> &mut DatosUnEnajenante {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `notariospublicos:DatosUnEnajenante`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo para capturar los datos del enajenante o del propietario o poseedor del predio sirviente en caso de ser solo uno.
    pub fn add_datos_un_enajenante(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut DatosUnEnajenante {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `notariospublicos:DatosEnajenantesCopSC` (opcional), si existe.
    ///
    /// Nodo para capturar los datos de los enajenantes o de los propietarios o poseedores tratándose de servidumbres de paso, en caso de Copropiedad o Sociedad Conyugal
    pub fn datos_enajenantes_cop_sc(&self) -> Option<&DatosEnajenantesCopSC> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `notariospublicos:DatosEnajenantesCopSC`, creándolo si no existe.
    pub fn datos_enajenantes_cop_sc_mut(&mut self) -> &mut DatosEnajenantesCopSC {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `notariospublicos:DatosEnajenantesCopSC`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo para capturar los datos de los enajenantes o de los propietarios o poseedores tratándose de servidumbres de paso, en caso de Copropiedad o Sociedad Conyugal
    pub fn add_datos_enajenantes_cop_sc(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut DatosEnajenantesCopSC {
        ElementChildren::single_child_with(self, attributes)
    }
}

static DATOS_ENAJENANTE_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "CoproSocConyugalE",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:string",
        enumeration: &["Si", "No"],
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo requerido que expresa si es copropiedad o sociedad conyugal",
}];

static DATOS_ENAJENANTE_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "notariospublicos:DatosUnEnajenante",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: Some(0),
        element: &DATOS_UN_ENAJENANTE_SPEC,
    },
    ChildSpec {
        name: "notariospublicos:DatosEnajenantesCopSC",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: Some(0),
        element: &DATOS_ENAJENANTES_COP_SC_SPEC,
    },
];

static DATOS_ENAJENANTE_SPEC: ElementSpec = ElementSpec {
    name: "notariospublicos:DatosEnajenante",
    namespace: NAMESPACE,
    rust_type: "DatosEnajenante",
    documentation: "Nodo para capturar los datos del enajenante o enajenantes, o en el caso de servidumbres de paso del propietario o poseedores o propietarios o poseedores del predio sirviente.",
    attributes: &DATOS_ENAJENANTE_ATTRIBUTES,
    children: &DATOS_ENAJENANTE_CHILDREN,
    choices: &[ChoiceSpec {
        min_occurs: 1,
        max_occurs: Some(1),
    }],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DatosEnajenante>,
};

define_element! {
    /// Nodo `notariospublicos:DatosAdquiriente` (Notarios Públicos 1.0).
    ///
    /// Nodo para capturar los datos del adquiriente, adquirientes o propietario, o propietarios o poseedores, en caso de servidumbres de paso.
    ///
    /// Se usa dentro de: [`NotariosPublicos`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `CoproSocConyugalE` | requerido | `xs:string`; valores: `Si`, `No` | Atributo requerido que expresa si es copropiedad o sociedad conyugal |
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `notariospublicos:DatosUnAdquiriente` | opcional, opción A | [`DatosUnAdquiriente`] |
    /// | `notariospublicos:DatosAdquirientesCopSC` | opcional, opción A | [`DatosAdquirientesCopSC`] |
    ///
    /// Los nodos de la opción A son excluyentes entre sí (se usan requerido de ellos).
    pub struct DatosAdquiriente = "notariospublicos:DatosAdquiriente";
    order = [
        "notariospublicos:DatosUnAdquiriente",
        "notariospublicos:DatosAdquirientesCopSC",
    ];
    spec = DATOS_ADQUIRIENTE_SPEC, attributes = &DATOS_ADQUIRIENTE_ATTRIBUTES, children = &DATOS_ADQUIRIENTE_CHILDREN;
}

impl DatosAdquiriente {
    /// Nodo hijo `notariospublicos:DatosUnAdquiriente` (opcional), si existe.
    ///
    /// Nodo para capturar los datos del adquiriente o del propietario o poseedor en caso de ser solo uno.
    pub fn datos_un_adquiriente(&self) -> Option<&DatosUnAdquiriente> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `notariospublicos:DatosUnAdquiriente`, creándolo si no existe.
    pub fn datos_un_adquiriente_mut(&mut self) -> &mut DatosUnAdquiriente {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `notariospublicos:DatosUnAdquiriente`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo para capturar los datos del adquiriente o del propietario o poseedor en caso de ser solo uno.
    pub fn add_datos_un_adquiriente(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut DatosUnAdquiriente {
        ElementChildren::single_child_with(self, attributes)
    }

    /// Nodo hijo `notariospublicos:DatosAdquirientesCopSC` (opcional), si existe.
    ///
    /// Nodo para capturar los datos de los adquirientes o propietarios o poseedores del bien dominante en caso de Copropiedad o Sociedad Conyugal
    pub fn datos_adquirientes_cop_sc(&self) -> Option<&DatosAdquirientesCopSC> {
        ElementChildren::child(self)
    }

    /// Nodo hijo `notariospublicos:DatosAdquirientesCopSC`, creándolo si no existe.
    pub fn datos_adquirientes_cop_sc_mut(&mut self) -> &mut DatosAdquirientesCopSC {
        ElementChildren::child_mut(self)
    }

    /// Obtiene (o crea) el nodo hijo `notariospublicos:DatosAdquirientesCopSC`, le agrega los atributos indicados y lo devuelve.
    ///
    /// Nodo para capturar los datos de los adquirientes o propietarios o poseedores del bien dominante en caso de Copropiedad o Sociedad Conyugal
    pub fn add_datos_adquirientes_cop_sc(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut DatosAdquirientesCopSC {
        ElementChildren::single_child_with(self, attributes)
    }
}

static DATOS_ADQUIRIENTE_ATTRIBUTES: [AttributeSpec; 1] = [AttributeSpec {
    name: "CoproSocConyugalE",
    required: true,
    fixed: None,
    default: None,
    value: ValueSpec {
        base: "xs:string",
        enumeration: &["Si", "No"],
        ..ValueSpec::DEFAULT
    },
    documentation: "Atributo requerido que expresa si es copropiedad o sociedad conyugal",
}];

static DATOS_ADQUIRIENTE_CHILDREN: [ChildSpec; 2] = [
    ChildSpec {
        name: "notariospublicos:DatosUnAdquiriente",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: Some(0),
        element: &DATOS_UN_ADQUIRIENTE_SPEC,
    },
    ChildSpec {
        name: "notariospublicos:DatosAdquirientesCopSC",
        min_occurs: 0,
        max_occurs: Some(1),
        choice: Some(0),
        element: &DATOS_ADQUIRIENTES_COP_SC_SPEC,
    },
];

static DATOS_ADQUIRIENTE_SPEC: ElementSpec = ElementSpec {
    name: "notariospublicos:DatosAdquiriente",
    namespace: NAMESPACE,
    rust_type: "DatosAdquiriente",
    documentation: "Nodo para capturar los datos del adquiriente, adquirientes o propietario, o propietarios o poseedores, en caso de servidumbres de paso.",
    attributes: &DATOS_ADQUIRIENTE_ATTRIBUTES,
    children: &DATOS_ADQUIRIENTE_CHILDREN,
    choices: &[ChoiceSpec {
        min_occurs: 1,
        max_occurs: Some(1),
    }],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DatosAdquiriente>,
};

define_element! {
    /// Nodo `notariospublicos:DescInmueble` (Notarios Públicos 1.0).
    ///
    /// Nodo para describir el inmueble o inmuebles objeto del acto otorgado.
    ///
    /// Se usa dentro de: [`DescInmuebles`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `TipoInmueble` | requerido | `xs:string`; patrón `[0-9]{2}` | Atributo requerido para la expresión del tipo de inmueble enajenado o sujeto a servidumbre (sirviente) conforme al catálogo publicado en el portal del SAT en internet. |
    /// | `Calle` | requerido | `xs:string`; longitud de 1 a 150 | Este atributo requerido sirve para precisar la avenida, calle, camino o carretera donde se ubica el inmueble |
    /// | `NoExterior` | opcional | `xs:string`; longitud de 1 a 55 | Este atributo opcional sirve para expresar el número particular en donde se da la ubicación del inmueble en una calle dada. |
    /// | `NoInterior` | opcional | `xs:string`; longitud de 1 a 30 | Este atributo opcional sirve para expresar información adicional para especificar la ubicación cuando calle y número exterior (noExterior) no resulten suficientes para determinar la ubicación precisa del inmueble. |
    /// | `Colonia` | opcional | `xs:string`; longitud de 1 a 100 | Este atributo opcional sirve para precisar la colonia en donde se da la ubicación del inmueble cuando se desea ser más específico en casos de ubicaciones urbanas. |
    /// | `Localidad` | opcional | `xs:string`; longitud de 1 a 100 | Atributo opcional que sirve para precisar la ciudad o población donde se da la ubicación del inmueble |
    /// | `Referencia` | opcional | `xs:string`; longitud de 1 a 100 | Atributo opcional para expresar una referencia adicional de ubicación del inmueble. |
    /// | `Municipio` | requerido | `xs:string`; longitud de 1 a 100 | Atributo requerido que sirve para precisar el municipio o delegación (en el caso del Distrito Federal) en donde se da la ubicación del inmueble |
    /// | `Estado` | requerido | `notariospublicos:t_EntidadFederativa` (`xs:string`); 32 valores posibles | Entidad Federativa donde se ubica el inmueble conforme al catálogo publicado en el portal del SAT en internet. |
    /// | `Pais` | requerido | `xs:string`; patrón `[A-Z,Ñ]{3}` | Atributo requerido que sirve para precisar el país donde se da la ubicación, conforme al catálogo publicado en el portal del SAT en internet. En caso de servidumbres de paso, siempre será México. |
    /// | `CodigoPostal` | requerido | `xs:string`; patrón `[0-9]{5}` | Atributo requerido que sirve para asentar el código postal en donde se da la ubicación del inmueble. |
    pub struct DescInmueble = "notariospublicos:DescInmueble";
    spec = DESC_INMUEBLE_SPEC, attributes = &DESC_INMUEBLE_ATTRIBUTES, children = &[];
}

static DESC_INMUEBLE_ATTRIBUTES: [AttributeSpec; 11] = [
    AttributeSpec {
        name: "TipoInmueble",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[0-9]{2}"],
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la expresión del tipo de inmueble enajenado o sujeto a servidumbre (sirviente) conforme al catálogo publicado en el portal del SAT en internet.",
    },
    AttributeSpec {
        name: "Calle",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(150),
            ..ValueSpec::DEFAULT
        },
        documentation: "Este atributo requerido sirve para precisar la avenida, calle, camino o carretera donde se ubica el inmueble",
    },
    AttributeSpec {
        name: "NoExterior",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(55),
            ..ValueSpec::DEFAULT
        },
        documentation: "Este atributo opcional sirve para expresar el número particular en donde se da la ubicación del inmueble en una calle dada.",
    },
    AttributeSpec {
        name: "NoInterior",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(30),
            ..ValueSpec::DEFAULT
        },
        documentation: "Este atributo opcional sirve para expresar información adicional para especificar la ubicación cuando calle y número exterior (noExterior) no resulten suficientes para determinar la ubicación precisa del inmueble.",
    },
    AttributeSpec {
        name: "Colonia",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(100),
            ..ValueSpec::DEFAULT
        },
        documentation: "Este atributo opcional sirve para precisar la colonia en donde se da la ubicación del inmueble cuando se desea ser más específico en casos de ubicaciones urbanas.",
    },
    AttributeSpec {
        name: "Localidad",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(100),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional que sirve para precisar la ciudad o población donde se da la ubicación del inmueble",
    },
    AttributeSpec {
        name: "Referencia",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(100),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar una referencia adicional de ubicación del inmueble.",
    },
    AttributeSpec {
        name: "Municipio",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(100),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que sirve para precisar el municipio o delegación (en el caso del Distrito Federal) en donde se da la ubicación del inmueble",
    },
    AttributeSpec {
        name: "Estado",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("notariospublicos:t_EntidadFederativa"),
            base: "xs:string",
            enumeration: &[
                "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12", "13", "14",
                "15", "16", "17", "18", "19", "20", "21", "22", "23", "24", "25", "26", "27", "28",
                "29", "30", "31", "32",
            ],
            ..ValueSpec::DEFAULT
        },
        documentation: "Entidad Federativa donde se ubica el inmueble conforme al catálogo publicado en el portal del SAT en internet.",
    },
    AttributeSpec {
        name: "Pais",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[A-Z,Ñ]{3}"],
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que sirve para precisar el país donde se da la ubicación, conforme al catálogo publicado en el portal del SAT en internet. En caso de servidumbres de paso, siempre será México.",
    },
    AttributeSpec {
        name: "CodigoPostal",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            patterns: &["[0-9]{5}"],
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido que sirve para asentar el código postal en donde se da la ubicación del inmueble.",
    },
];

static DESC_INMUEBLE_SPEC: ElementSpec = ElementSpec {
    name: "notariospublicos:DescInmueble",
    namespace: NAMESPACE,
    rust_type: "DescInmueble",
    documentation: "Nodo para describir el inmueble o inmuebles objeto del acto otorgado.",
    attributes: &DESC_INMUEBLE_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DescInmueble>,
};

define_element! {
    /// Nodo `notariospublicos:DatosUnEnajenante` (Notarios Públicos 1.0).
    ///
    /// Nodo para capturar los datos del enajenante o del propietario o poseedor del predio sirviente en caso de ser solo uno.
    ///
    /// Se usa dentro de: [`DatosEnajenante`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Nombre` | requerido | `xs:string`; longitud de 1 a 254 | Atributo requerido para expresar el nombre del enajenante o del propietario o poseedor del predio sirviente, en caso de servidumbres de paso. |
    /// | `ApellidoPaterno` | requerido | `xs:string`; longitud de 1 a 200 | Atributo requerido para expresar el apellido paterno del enajenante o del propietario o poseedor del predio sirviente, en caso de servidumbres de paso. |
    /// | `ApellidoMaterno` | opcional | `xs:string`; longitud de 1 a 200 | Atributo opcional para expresar el apellido materno del enajenante o del propietario o poseedor del predio sirviente, en caso de servidumbres de paso. |
    /// | `RFC` | requerido | `notariospublicos:t_RFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z,Ñ,&]{3,4}[0-9]{2}[0-1][0-9][0-3][0-9][A-Z,0-9]?[A-Z,0-9]?[0-9,A-Z]?` | Atributo requerido para la Clave del Registro Federal de Contribuyentes sin guiones o espacios, del enajenante o del propietario o poseedor del predio sirviente, en caso de servidumbres de paso. |
    /// | `CURP` | requerido | `notariospublicos:t_CURP` (`xs:string`); longitud 18; patrón `[A-Z][A,E,I,O,U,X][A-Z]{2}[0-9]{2}[0-1][0-9][0-3][0-9][M,H,X][A-Z]{2}[B,C,D,F,G,H,J,K,L,M,N,Ñ,P,Q,R,S,T,V,W,X,Y,Z]{3}[0-9,A-Z][0-9]` | Atributo requerido para expresar la CURP del enajenante o del propietario o poseedor del predio sirviente, en caso de servidumbres de paso. |
    pub struct DatosUnEnajenante = "notariospublicos:DatosUnEnajenante";
    spec = DATOS_UN_ENAJENANTE_SPEC, attributes = &DATOS_UN_ENAJENANTE_ATTRIBUTES, children = &[];
}

static DATOS_UN_ENAJENANTE_ATTRIBUTES: [AttributeSpec; 5] = [
    AttributeSpec {
        name: "Nombre",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(254),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el nombre del enajenante o del propietario o poseedor del predio sirviente, en caso de servidumbres de paso.",
    },
    AttributeSpec {
        name: "ApellidoPaterno",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(200),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el apellido paterno del enajenante o del propietario o poseedor del predio sirviente, en caso de servidumbres de paso.",
    },
    AttributeSpec {
        name: "ApellidoMaterno",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(200),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el apellido materno del enajenante o del propietario o poseedor del predio sirviente, en caso de servidumbres de paso.",
    },
    AttributeSpec {
        name: "RFC",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("notariospublicos:t_RFC"),
            base: "xs:string",
            patterns: &["[A-Z,Ñ,&]{3,4}[0-9]{2}[0-1][0-9][0-3][0-9][A-Z,0-9]?[A-Z,0-9]?[0-9,A-Z]?"],
            min_length: Some(12),
            max_length: Some(13),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la Clave del Registro Federal de Contribuyentes sin guiones o espacios, del enajenante o del propietario o poseedor del predio sirviente, en caso de servidumbres de paso.",
    },
    AttributeSpec {
        name: "CURP",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("notariospublicos:t_CURP"),
            base: "xs:string",
            patterns: &[
                "[A-Z][A,E,I,O,U,X][A-Z]{2}[0-9]{2}[0-1][0-9][0-3][0-9][M,H,X][A-Z]{2}[B,C,D,F,G,H,J,K,L,M,N,Ñ,P,Q,R,S,T,V,W,X,Y,Z]{3}[0-9,A-Z][0-9]",
            ],
            length: Some(18),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar la CURP del enajenante o del propietario o poseedor del predio sirviente, en caso de servidumbres de paso.",
    },
];

static DATOS_UN_ENAJENANTE_SPEC: ElementSpec = ElementSpec {
    name: "notariospublicos:DatosUnEnajenante",
    namespace: NAMESPACE,
    rust_type: "DatosUnEnajenante",
    documentation: "Nodo para capturar los datos del enajenante o del propietario o poseedor del predio sirviente en caso de ser solo uno.",
    attributes: &DATOS_UN_ENAJENANTE_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DatosUnEnajenante>,
};

define_element! {
    /// Nodo `notariospublicos:DatosEnajenantesCopSC` (Notarios Públicos 1.0).
    ///
    /// Nodo para capturar los datos de los enajenantes o de los propietarios o poseedores tratándose de servidumbres de paso, en caso de Copropiedad o Sociedad Conyugal
    ///
    /// Se usa dentro de: [`DatosEnajenante`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `notariospublicos:DatosEnajenanteCopSC` | 1 o más | [`DatosEnajenanteCopSC`] |
    pub struct DatosEnajenantesCopSC = "notariospublicos:DatosEnajenantesCopSC";
    order = [
        "notariospublicos:DatosEnajenanteCopSC",
    ];
    spec = DATOS_ENAJENANTES_COP_SC_SPEC, attributes = &[], children = &DATOS_ENAJENANTES_COP_SC_CHILDREN;
}

impl DatosEnajenantesCopSC {
    /// Agrega un nuevo nodo hijo `notariospublicos:DatosEnajenanteCopSC` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo para capturar los datos de un enajenante o de los propietarios o poseedores tratándose de servidumbres de paso, en caso de Copropiedad o Sociedad Conyugal
    pub fn add_datos_enajenante_cop_sc(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut DatosEnajenanteCopSC {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `notariospublicos:DatosEnajenanteCopSC`, uno por cada conjunto de atributos.
    pub fn multi_datos_enajenante_cop_sc<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_datos_enajenante_cop_sc(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `notariospublicos:DatosEnajenanteCopSC`.
    pub fn iter_datos_enajenante_cop_sc(&self) -> impl Iterator<Item = &DatosEnajenanteCopSC> {
        self.node().elements::<DatosEnajenanteCopSC>()
    }
}

static DATOS_ENAJENANTES_COP_SC_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "notariospublicos:DatosEnajenanteCopSC",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &DATOS_ENAJENANTE_COP_SC_SPEC,
}];

static DATOS_ENAJENANTES_COP_SC_SPEC: ElementSpec = ElementSpec {
    name: "notariospublicos:DatosEnajenantesCopSC",
    namespace: NAMESPACE,
    rust_type: "DatosEnajenantesCopSC",
    documentation: "Nodo para capturar los datos de los enajenantes o de los propietarios o poseedores tratándose de servidumbres de paso, en caso de Copropiedad o Sociedad Conyugal",
    attributes: &[],
    children: &DATOS_ENAJENANTES_COP_SC_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DatosEnajenantesCopSC>,
};

define_element! {
    /// Nodo `notariospublicos:DatosUnAdquiriente` (Notarios Públicos 1.0).
    ///
    /// Nodo para capturar los datos del adquiriente o del propietario o poseedor en caso de ser solo uno.
    ///
    /// Se usa dentro de: [`DatosAdquiriente`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Nombre` | requerido | `xs:string`; longitud de 1 a 254 | Atributo requerido para expresar el nombre, denominación o razón social del adquiriente o del propietario o poseedor del bien dominante o del pagador de la indemnización o contraprestación en el caso de servidumbres de paso. |
    /// | `ApellidoPaterno` | opcional | `xs:string`; longitud de 1 a 200 | Atributo opcional para expresar el apellido paterno del adquiriente o del propietario o poseedor del bien dominante o del pagador de la indemnización o contraprestación en el caso de servidumbres de paso. |
    /// | `ApellidoMaterno` | opcional | `xs:string`; longitud de 1 a 200 | Atributo opcional para expresar el apellido materno del adquiriente o del propietario o poseedor del bien dominante o del pagador de la indemnización o contraprestación en el caso de servidumbres de paso. |
    /// | `RFC` | requerido | `notariospublicos:t_RFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z,Ñ,&]{3,4}[0-9]{2}[0-1][0-9][0-3][0-9][A-Z,0-9]?[A-Z,0-9]?[0-9,A-Z]?` | Atributo requerido para la Clave del Registro Federal de Contribuyentes sin guiones o espacios, del adquiriente o del propietario o poseedor del bien dominante o del pagador de la indemnización o contraprestación en el caso de servidumbres de paso. |
    /// | `CURP` | opcional | `notariospublicos:t_CURP` (`xs:string`); longitud 18; patrón `[A-Z][A,E,I,O,U,X][A-Z]{2}[0-9]{2}[0-1][0-9][0-3][0-9][M,H,X][A-Z]{2}[B,C,D,F,G,H,J,K,L,M,N,Ñ,P,Q,R,S,T,V,W,X,Y,Z]{3}[0-9,A-Z][0-9]` | Atributo opcional para expresar la CURP del adquiriente o del propietario o poseedor del bien dominante o del pagador de la indemnización o contraprestación en el caso de servidumbres de paso. |
    pub struct DatosUnAdquiriente = "notariospublicos:DatosUnAdquiriente";
    spec = DATOS_UN_ADQUIRIENTE_SPEC, attributes = &DATOS_UN_ADQUIRIENTE_ATTRIBUTES, children = &[];
}

static DATOS_UN_ADQUIRIENTE_ATTRIBUTES: [AttributeSpec; 5] = [
    AttributeSpec {
        name: "Nombre",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(254),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el nombre, denominación o razón social del adquiriente o del propietario o poseedor del bien dominante o del pagador de la indemnización o contraprestación en el caso de servidumbres de paso.",
    },
    AttributeSpec {
        name: "ApellidoPaterno",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(200),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el apellido paterno del adquiriente o del propietario o poseedor del bien dominante o del pagador de la indemnización o contraprestación en el caso de servidumbres de paso.",
    },
    AttributeSpec {
        name: "ApellidoMaterno",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(200),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el apellido materno del adquiriente o del propietario o poseedor del bien dominante o del pagador de la indemnización o contraprestación en el caso de servidumbres de paso.",
    },
    AttributeSpec {
        name: "RFC",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("notariospublicos:t_RFC"),
            base: "xs:string",
            patterns: &["[A-Z,Ñ,&]{3,4}[0-9]{2}[0-1][0-9][0-3][0-9][A-Z,0-9]?[A-Z,0-9]?[0-9,A-Z]?"],
            min_length: Some(12),
            max_length: Some(13),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la Clave del Registro Federal de Contribuyentes sin guiones o espacios, del adquiriente o del propietario o poseedor del bien dominante o del pagador de la indemnización o contraprestación en el caso de servidumbres de paso.",
    },
    AttributeSpec {
        name: "CURP",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("notariospublicos:t_CURP"),
            base: "xs:string",
            patterns: &[
                "[A-Z][A,E,I,O,U,X][A-Z]{2}[0-9]{2}[0-1][0-9][0-3][0-9][M,H,X][A-Z]{2}[B,C,D,F,G,H,J,K,L,M,N,Ñ,P,Q,R,S,T,V,W,X,Y,Z]{3}[0-9,A-Z][0-9]",
            ],
            length: Some(18),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar la CURP del adquiriente o del propietario o poseedor del bien dominante o del pagador de la indemnización o contraprestación en el caso de servidumbres de paso.",
    },
];

static DATOS_UN_ADQUIRIENTE_SPEC: ElementSpec = ElementSpec {
    name: "notariospublicos:DatosUnAdquiriente",
    namespace: NAMESPACE,
    rust_type: "DatosUnAdquiriente",
    documentation: "Nodo para capturar los datos del adquiriente o del propietario o poseedor en caso de ser solo uno.",
    attributes: &DATOS_UN_ADQUIRIENTE_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DatosUnAdquiriente>,
};

define_element! {
    /// Nodo `notariospublicos:DatosAdquirientesCopSC` (Notarios Públicos 1.0).
    ///
    /// Nodo para capturar los datos de los adquirientes o propietarios o poseedores del bien dominante en caso de Copropiedad o Sociedad Conyugal
    ///
    /// Se usa dentro de: [`DatosAdquiriente`].
    ///
    /// # Nodos hijos
    ///
    /// | Nodo | Ocurrencias | Tipo |
    /// |---|---|---|
    /// | `notariospublicos:DatosAdquirienteCopSC` | 1 o más | [`DatosAdquirienteCopSC`] |
    pub struct DatosAdquirientesCopSC = "notariospublicos:DatosAdquirientesCopSC";
    order = [
        "notariospublicos:DatosAdquirienteCopSC",
    ];
    spec = DATOS_ADQUIRIENTES_COP_SC_SPEC, attributes = &[], children = &DATOS_ADQUIRIENTES_COP_SC_CHILDREN;
}

impl DatosAdquirientesCopSC {
    /// Agrega un nuevo nodo hijo `notariospublicos:DatosAdquirienteCopSC` (1 o más) con los atributos indicados y lo devuelve.
    ///
    /// Nodo para capturar los datos de un adquiriente o de un propietario o poseedor en caso de Copropiedad o Sociedad Conyugal
    pub fn add_datos_adquiriente_cop_sc(
        &mut self,
        attributes: impl IntoAttributes,
    ) -> &mut DatosAdquirienteCopSC {
        ElementChildren::new_child_with(self, attributes)
    }

    /// Agrega varios nodos hijos `notariospublicos:DatosAdquirienteCopSC`, uno por cada conjunto de atributos.
    pub fn multi_datos_adquiriente_cop_sc<A: IntoAttributes>(
        &mut self,
        items: impl IntoIterator<Item = A>,
    ) -> &mut Self {
        for attributes in items {
            self.add_datos_adquiriente_cop_sc(attributes);
        }
        self
    }

    /// Itera sobre los nodos hijos `notariospublicos:DatosAdquirienteCopSC`.
    pub fn iter_datos_adquiriente_cop_sc(&self) -> impl Iterator<Item = &DatosAdquirienteCopSC> {
        self.node().elements::<DatosAdquirienteCopSC>()
    }
}

static DATOS_ADQUIRIENTES_COP_SC_CHILDREN: [ChildSpec; 1] = [ChildSpec {
    name: "notariospublicos:DatosAdquirienteCopSC",
    min_occurs: 1,
    max_occurs: None,
    choice: None,
    element: &DATOS_ADQUIRIENTE_COP_SC_SPEC,
}];

static DATOS_ADQUIRIENTES_COP_SC_SPEC: ElementSpec = ElementSpec {
    name: "notariospublicos:DatosAdquirientesCopSC",
    namespace: NAMESPACE,
    rust_type: "DatosAdquirientesCopSC",
    documentation: "Nodo para capturar los datos de los adquirientes o propietarios o poseedores del bien dominante en caso de Copropiedad o Sociedad Conyugal",
    attributes: &[],
    children: &DATOS_ADQUIRIENTES_COP_SC_CHILDREN,
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DatosAdquirientesCopSC>,
};

define_element! {
    /// Nodo `notariospublicos:DatosEnajenanteCopSC` (Notarios Públicos 1.0).
    ///
    /// Nodo para capturar los datos de un enajenante o de los propietarios o poseedores tratándose de servidumbres de paso, en caso de Copropiedad o Sociedad Conyugal
    ///
    /// Se usa dentro de: [`DatosEnajenantesCopSC`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Nombre` | requerido | `xs:string`; longitud de 1 a 254 | Atributo requerido para expresar el nombre (s) de cada enajenante o del propietario o poseedor del predio sirviente, en caso de servidumbres de paso. |
    /// | `ApellidoPaterno` | opcional | `xs:string`; longitud de 1 a 200 | Atributo opcional para expresar el apellido paterno de cada enajenante o del propietario o poseedor del predio sirviente, en caso de servidumbres de paso. |
    /// | `ApellidoMaterno` | opcional | `xs:string`; longitud de 1 a 200 | Atributo opcional para expresar el apellido materno de cada enajenante o del propietario o poseedor del predio sirviente, en caso de servidumbres de paso. |
    /// | `RFC` | requerido | `notariospublicos:t_RFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z,Ñ,&]{3,4}[0-9]{2}[0-1][0-9][0-3][0-9][A-Z,0-9]?[A-Z,0-9]?[0-9,A-Z]?` | Atributo requerido para la Clave del Registro Federal de Contribuyentes sin guiones o espacios, correspondiente a cada enajenante o del propietario o poseedor del predio sirviente, en caso de servidumbres de paso. |
    /// | `CURP` | opcional | `notariospublicos:t_CURP` (`xs:string`); longitud 18; patrón `[A-Z][A,E,I,O,U,X][A-Z]{2}[0-9]{2}[0-1][0-9][0-3][0-9][M,H,X][A-Z]{2}[B,C,D,F,G,H,J,K,L,M,N,Ñ,P,Q,R,S,T,V,W,X,Y,Z]{3}[0-9,A-Z][0-9]` | Atributo opcional para expresar la CURP de cada enajenante o del propietario o poseedor del predio sirviente, en caso de servidumbres de paso. |
    /// | `Porcentaje` | requerido | `xs:decimal`; hasta 2 decimales; mínimo `0.00`; máximo `100.00` | Porcentaje que le corresponde en la copropiedad a cada enajenante o del propietario o poseedor del predio sirviente, en caso de servidumbres de paso. |
    pub struct DatosEnajenanteCopSC = "notariospublicos:DatosEnajenanteCopSC";
    spec = DATOS_ENAJENANTE_COP_SC_SPEC, attributes = &DATOS_ENAJENANTE_COP_SC_ATTRIBUTES, children = &[];
}

static DATOS_ENAJENANTE_COP_SC_ATTRIBUTES: [AttributeSpec; 6] = [
    AttributeSpec {
        name: "Nombre",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(254),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el nombre (s) de cada enajenante o del propietario o poseedor del predio sirviente, en caso de servidumbres de paso.",
    },
    AttributeSpec {
        name: "ApellidoPaterno",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(200),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el apellido paterno de cada enajenante o del propietario o poseedor del predio sirviente, en caso de servidumbres de paso.",
    },
    AttributeSpec {
        name: "ApellidoMaterno",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(200),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el apellido materno de cada enajenante o del propietario o poseedor del predio sirviente, en caso de servidumbres de paso.",
    },
    AttributeSpec {
        name: "RFC",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("notariospublicos:t_RFC"),
            base: "xs:string",
            patterns: &["[A-Z,Ñ,&]{3,4}[0-9]{2}[0-1][0-9][0-3][0-9][A-Z,0-9]?[A-Z,0-9]?[0-9,A-Z]?"],
            min_length: Some(12),
            max_length: Some(13),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la Clave del Registro Federal de Contribuyentes sin guiones o espacios, correspondiente a cada enajenante o del propietario o poseedor del predio sirviente, en caso de servidumbres de paso.",
    },
    AttributeSpec {
        name: "CURP",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("notariospublicos:t_CURP"),
            base: "xs:string",
            patterns: &[
                "[A-Z][A,E,I,O,U,X][A-Z]{2}[0-9]{2}[0-1][0-9][0-3][0-9][M,H,X][A-Z]{2}[B,C,D,F,G,H,J,K,L,M,N,Ñ,P,Q,R,S,T,V,W,X,Y,Z]{3}[0-9,A-Z][0-9]",
            ],
            length: Some(18),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar la CURP de cada enajenante o del propietario o poseedor del predio sirviente, en caso de servidumbres de paso.",
    },
    AttributeSpec {
        name: "Porcentaje",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(2),
            min_inclusive: Some("0.00"),
            max_inclusive: Some("100.00"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Porcentaje que le corresponde en la copropiedad a cada enajenante o del propietario o poseedor del predio sirviente, en caso de servidumbres de paso.",
    },
];

static DATOS_ENAJENANTE_COP_SC_SPEC: ElementSpec = ElementSpec {
    name: "notariospublicos:DatosEnajenanteCopSC",
    namespace: NAMESPACE,
    rust_type: "DatosEnajenanteCopSC",
    documentation: "Nodo para capturar los datos de un enajenante o de los propietarios o poseedores tratándose de servidumbres de paso, en caso de Copropiedad o Sociedad Conyugal",
    attributes: &DATOS_ENAJENANTE_COP_SC_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DatosEnajenanteCopSC>,
};

define_element! {
    /// Nodo `notariospublicos:DatosAdquirienteCopSC` (Notarios Públicos 1.0).
    ///
    /// Nodo para capturar los datos de un adquiriente o de un propietario o poseedor en caso de Copropiedad o Sociedad Conyugal
    ///
    /// Se usa dentro de: [`DatosAdquirientesCopSC`].
    ///
    /// # Atributos
    ///
    /// | Atributo | Uso | Tipo y restricciones | Descripción |
    /// |---|---|---|---|
    /// | `Nombre` | requerido | `xs:string`; longitud de 1 a 254 | Atributo requerido para expresar el nombre, denominación o razón social de cada adquiriente o de cada propietario o poseedor en caso de servidumbres de paso. |
    /// | `ApellidoPaterno` | opcional | `xs:string`; longitud de 1 a 200 | Atributo opcional para expresar el apellido paterno de cada adquiriente o de cada propietario o poseedor en caso de servidumbres de paso. |
    /// | `ApellidoMaterno` | opcional | `xs:string`; longitud de 1 a 200 | Atributo opcional para expresar el apellido materno de cada adquirientes o de cada propietario o poseedor en caso de servidumbres de paso. |
    /// | `RFC` | requerido | `notariospublicos:t_RFC` (`xs:string`); longitud de 12 a 13; patrón `[A-Z,Ñ,&]{3,4}[0-9]{2}[0-1][0-9][0-3][0-9][A-Z,0-9]?[A-Z,0-9]?[0-9,A-Z]?` | Atributo requerido para la Clave del Registro Federal de Contribuyentes sin guiones o espacios, correspondiente a cada adquiriente o de cada propietario o poseedor en caso de servidumbres de paso. |
    /// | `CURP` | opcional | `notariospublicos:t_CURP` (`xs:string`); longitud 18; patrón `[A-Z][A,E,I,O,U,X][A-Z]{2}[0-9]{2}[0-1][0-9][0-3][0-9][M,H,X][A-Z]{2}[B,C,D,F,G,H,J,K,L,M,N,Ñ,P,Q,R,S,T,V,W,X,Y,Z]{3}[0-9,A-Z][0-9]` | Atributo opcional para expresar la CURP de cada adquiriente o de cada propietario o poseedor en caso de servidumbres de paso. |
    /// | `Porcentaje` | requerido | `xs:decimal`; hasta 2 decimales; mínimo `0.00`; máximo `100.00` | Porcentaje que le corresponde en la copropiedad a cada adquiriente o de cada propietario o poseedor en caso de servidumbres de paso. |
    pub struct DatosAdquirienteCopSC = "notariospublicos:DatosAdquirienteCopSC";
    spec = DATOS_ADQUIRIENTE_COP_SC_SPEC, attributes = &DATOS_ADQUIRIENTE_COP_SC_ATTRIBUTES, children = &[];
}

static DATOS_ADQUIRIENTE_COP_SC_ATTRIBUTES: [AttributeSpec; 6] = [
    AttributeSpec {
        name: "Nombre",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(254),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para expresar el nombre, denominación o razón social de cada adquiriente o de cada propietario o poseedor en caso de servidumbres de paso.",
    },
    AttributeSpec {
        name: "ApellidoPaterno",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(200),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el apellido paterno de cada adquiriente o de cada propietario o poseedor en caso de servidumbres de paso.",
    },
    AttributeSpec {
        name: "ApellidoMaterno",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:string",
            min_length: Some(1),
            max_length: Some(200),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar el apellido materno de cada adquirientes o de cada propietario o poseedor en caso de servidumbres de paso.",
    },
    AttributeSpec {
        name: "RFC",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("notariospublicos:t_RFC"),
            base: "xs:string",
            patterns: &["[A-Z,Ñ,&]{3,4}[0-9]{2}[0-1][0-9][0-3][0-9][A-Z,0-9]?[A-Z,0-9]?[0-9,A-Z]?"],
            min_length: Some(12),
            max_length: Some(13),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo requerido para la Clave del Registro Federal de Contribuyentes sin guiones o espacios, correspondiente a cada adquiriente o de cada propietario o poseedor en caso de servidumbres de paso.",
    },
    AttributeSpec {
        name: "CURP",
        required: false,
        fixed: None,
        default: None,
        value: ValueSpec {
            type_name: Some("notariospublicos:t_CURP"),
            base: "xs:string",
            patterns: &[
                "[A-Z][A,E,I,O,U,X][A-Z]{2}[0-9]{2}[0-1][0-9][0-3][0-9][M,H,X][A-Z]{2}[B,C,D,F,G,H,J,K,L,M,N,Ñ,P,Q,R,S,T,V,W,X,Y,Z]{3}[0-9,A-Z][0-9]",
            ],
            length: Some(18),
            white_space: Some("collapse"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Atributo opcional para expresar la CURP de cada adquiriente o de cada propietario o poseedor en caso de servidumbres de paso.",
    },
    AttributeSpec {
        name: "Porcentaje",
        required: true,
        fixed: None,
        default: None,
        value: ValueSpec {
            base: "xs:decimal",
            fraction_digits: Some(2),
            min_inclusive: Some("0.00"),
            max_inclusive: Some("100.00"),
            ..ValueSpec::DEFAULT
        },
        documentation: "Porcentaje que le corresponde en la copropiedad a cada adquiriente o de cada propietario o poseedor en caso de servidumbres de paso.",
    },
];

static DATOS_ADQUIRIENTE_COP_SC_SPEC: ElementSpec = ElementSpec {
    name: "notariospublicos:DatosAdquirienteCopSC",
    namespace: NAMESPACE,
    rust_type: "DatosAdquirienteCopSC",
    documentation: "Nodo para capturar los datos de un adquiriente o de un propietario o poseedor en caso de Copropiedad o Sociedad Conyugal",
    attributes: &DATOS_ADQUIRIENTE_COP_SC_ATTRIBUTES,
    children: &[],
    choices: &[],
    any_children: false,
    text: None,
    create: crate::elements::new_node::<DatosAdquirienteCopSC>,
};
