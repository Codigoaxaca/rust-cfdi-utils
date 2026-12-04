//! Tabla de módulos a generar.
//!
//! Cada entrada describe un XSD del SAT y cómo se nombra el módulo de Rust que lo representa.
//! El prefijo canónico se obtiene de las declaraciones `xmlns:` de los XSLT oficiales y el
//! espacio de nombres del atributo `targetNamespace` del propio XSD.

/// Tipo de esquema: define dónde se usa el elemento raíz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Comprobante fiscal (CFDI).
    Comprobante,
    /// Timbre fiscal digital.
    Timbre,
    /// Complemento del comprobante (`cfdi:Complemento`).
    Complemento,
    /// Complemento de concepto (`cfdi:ComplementoConcepto`).
    ComplementoConcepto,
    /// Comprobante de retenciones e información de pagos.
    Retenciones,
    /// Complemento de retenciones (`retenciones:Complemento`).
    ComplementoRetenciones,
}

impl Kind {
    /// Nombre de la variante en `SchemaKind` (código generado).
    pub fn variant(self) -> &'static str {
        match self {
            Kind::Comprobante => "Comprobante",
            Kind::Timbre => "Timbre",
            Kind::Complemento => "Complemento",
            Kind::ComplementoConcepto => "ComplementoConcepto",
            Kind::Retenciones => "Retenciones",
            Kind::ComplementoRetenciones => "ComplementoRetenciones",
        }
    }
}

/// Configuración de un módulo generado.
pub struct ModuleConfig {
    /// Nombre del módulo de Rust (prefijo del SAT en minúsculas + versión).
    pub module: &'static str,
    /// Nombre descriptivo (en español).
    pub title: &'static str,
    /// Ruta del XSD dentro del espejo de recursos (equivale a la URL sin `http://`).
    pub xsd: &'static str,
    /// Elementos raíz (vacío: todos los elementos globales del XSD).
    pub roots: &'static [&'static str],
    /// Tipo de esquema.
    pub kind: Kind,
    /// Nombres de tipos de Rust forzados: (sufijo de ruta de nombres locales, nombre de tipo).
    pub names: &'static [(&'static str, &'static str)],
}

macro_rules! modules {
    ($( $module:literal, $title:literal, $xsd:expr, $kind:ident $(, roots = [$($root:literal),*])? $(, names = [$(($path:literal, $name:literal)),* $(,)?])? ;)*) => {
        pub fn modules() -> Vec<ModuleConfig> {
            vec![$(ModuleConfig {
                module: $module,
                title: $title,
                xsd: $xsd,
                roots: &[$($($root),*)?],
                kind: Kind::$kind,
                names: &[$($(($path, $name)),*)?],
            }),*]
        }
    };
}

modules! {
    "cfdi40", "CFDI 4.0", "www.sat.gob.mx/sitio_internet/cfd/4/cfdv40.xsd", Comprobante;
    "tfd11", "Timbre Fiscal Digital 1.1", "www.sat.gob.mx/sitio_internet/cfd/TimbreFiscalDigital/TimbreFiscalDigitalv11.xsd", Timbre;
    "pagos20", "Recepción de pagos 2.0", "www.sat.gob.mx/sitio_internet/cfd/Pagos/Pagos20.xsd", Complemento;
    "nomina12", "Nómina 1.2", "www.sat.gob.mx/sitio_internet/cfd/nomina/nomina12.xsd", Complemento;
    "cartaporte31", "Carta Porte 3.1", "www.sat.gob.mx/sitio_internet/cfd/CartaPorte/CartaPorte31.xsd", Complemento,
        names = [
            ("TransporteMaritimo/Contenedor", "ContenedorMaritimo"),
            ("Carro/Contenedor", "ContenedorFerroviario"),
        ];
    "cartaporte30", "Carta Porte 3.0", "www.sat.gob.mx/sitio_internet/cfd/CartaPorte/CartaPorte30.xsd", Complemento,
        names = [
            ("TransporteMaritimo/Contenedor", "ContenedorMaritimo"),
            ("Carro/Contenedor", "ContenedorFerroviario"),
        ];
    "cce20", "Comercio Exterior 2.0", "www.sat.gob.mx/sitio_internet/cfd/ComercioExterior20/ComercioExterior20.xsd", Complemento,
        names = [("Emisor/Domicilio", "EmisorDomicilio")];
    "implocal10", "Impuestos Locales 1.0", "www.sat.gob.mx/sitio_internet/cfd/implocal/implocal.xsd", Complemento;
    "leyendasfisc10", "Leyendas Fiscales 1.0", "www.sat.gob.mx/sitio_internet/cfd/leyendasFiscales/leyendasFisc.xsd", Complemento;
    "ine11", "INE 1.1", "www.sat.gob.mx/sitio_internet/cfd/ine/ine11.xsd", Complemento,
        names = [("INE", "Ine")];
    "iedu10", "Instituciones Educativas Privadas 1.0", "www.sat.gob.mx/sitio_internet/cfd/iedu/iedu.xsd", ComplementoConcepto;
    "donat11", "Donatarias 1.1", "www.sat.gob.mx/sitio_internet/cfd/donat/donat11.xsd", Complemento;
    "notariospublicos10", "Notarios Públicos 1.0", "www.sat.gob.mx/sitio_internet/cfd/notariospublicos/notariospublicos.xsd", Complemento;
    "servicioparcial10", "Servicios Parciales de Construcción 1.0", "www.sat.gob.mx/sitio_internet/cfd/servicioparcialconstruccion/servicioparcialconstruccion.xsd", Complemento,
        names = [("parcialesconstruccion", "ParcialesConstruccion")];
    "consumodecombustibles11", "Consumo de Combustibles 1.1", "www.sat.gob.mx/sitio_internet/cfd/consumodecombustibles/consumodeCombustibles11.xsd", Complemento;
    "ecc12", "Estado de Cuenta de Combustibles 1.2", "www.sat.gob.mx/sitio_internet/cfd/EstadoDeCuentaCombustible/ecc12.xsd", Complemento;
    "divisas10", "Divisas 1.0", "www.sat.gob.mx/sitio_internet/cfd/divisas/divisas.xsd", Complemento;
    "aerolineas10", "Aerolíneas 1.0", "www.sat.gob.mx/sitio_internet/cfd/aerolineas/aerolineas.xsd", Complemento;
    "vehiculousado10", "Vehículo Usado 1.0", "www.sat.gob.mx/sitio_internet/cfd/vehiculousado/vehiculousado.xsd", Complemento;
    "ventavehiculos11", "Venta de Vehículos 1.1", "www.sat.gob.mx/sitio_internet/cfd/ventavehiculos/ventavehiculos11.xsd", ComplementoConcepto;
    "decreto10", "Renovación y Sustitución de Vehículos 1.0", "www.sat.gob.mx/sitio_internet/cfd/renovacionysustitucionvehiculos/renovacionysustitucionvehiculos.xsd", Complemento;
    "destruccion10", "Certificado de Destrucción 1.0", "www.sat.gob.mx/sitio_internet/cfd/certificadodestruccion/certificadodedestruccion.xsd", Complemento;
    "obrasarte10", "Obras de Arte Plásticas y Antigüedades 1.0", "www.sat.gob.mx/sitio_internet/cfd/arteantiguedades/obrasarteantiguedades.xsd", Complemento;
    "pagoenespecie10", "Pago en Especie 1.0", "www.sat.gob.mx/sitio_internet/cfd/pagoenespecie/pagoenespecie.xsd", Complemento;
    "valesdedespensa10", "Vales de Despensa 1.0", "www.sat.gob.mx/sitio_internet/cfd/valesdedespensa/valesdedespensa.xsd", Complemento;
    "tpe10", "Turista Pasajero Extranjero 1.0", "www.sat.gob.mx/sitio_internet/cfd/TuristaPasajeroExtranjero/TuristaPasajeroExtranjero.xsd", Complemento;
    "gceh10", "Gastos de Hidrocarburos 1.0", "www.sat.gob.mx/sitio_internet/cfd/GastosHidrocarburos10/GastosHidrocarburos10.xsd", Complemento;
    "ieeh10", "Ingresos de Hidrocarburos 1.0", "www.sat.gob.mx/sitio_internet/cfd/IngresosHidrocarburos10/IngresosHidrocarburos.xsd", Complemento;
    "hidrocarburospetroliferos10", "Hidrocarburos y Petrolíferos 1.0", "www.sat.gob.mx/sitio_internet/cfd/hidrocarburospetroliferos.xsd", Complemento;
    "registrofiscal10", "CFDI Registro Fiscal 1.0", "www.sat.gob.mx/sitio_internet/cfd/cfdiregistrofiscal/cfdiregistrofiscal.xsd", Complemento;
    "detallista10", "Detallista 1.0", "www.sat.gob.mx/sitio_internet/cfd/detallista/detallista.xsd", Complemento;
    "pfic10", "Persona Física Integrante de Coordinado 1.0", "www.sat.gob.mx/sitio_internet/cfd/pfic/pfic.xsd", Complemento;
    "aieps10", "Acreditamiento del IEPS 1.0", "www.sat.gob.mx/sitio_internet/cfd/acreditamiento/AcreditamientoIEPS10.xsd", ComplementoConcepto;
    "spei10", "Comprobante de operación SPEI de terceros 1.0", "www.sat.gob.mx/sitio_internet/cfd/spei/spei.xsd", Complemento;
    "retenciones20", "CFDI de Retenciones e Información de Pagos 2.0", "www.sat.gob.mx/esquemas/retencionpago/2/retencionpagov2.xsd", Retenciones;
    "dividendos10", "Dividendos 1.0", "www.sat.gob.mx/esquemas/retencionpago/1/dividendos/dividendos.xsd", ComplementoRetenciones;
    "pagosaextranjeros10", "Pagos a Extranjeros 1.0", "www.sat.gob.mx/esquemas/retencionpago/1/pagosaextranjeros/pagosaextranjeros.xsd", ComplementoRetenciones;
    "plataformastecnologicas10", "Servicios de Plataformas Tecnológicas 1.0", "www.sat.gob.mx/esquemas/retencionpago/1/PlataformasTecnologicas10/ServiciosPlataformasTecnologicas10.xsd", ComplementoRetenciones;
    "intereses10", "Intereses 1.0", "www.sat.gob.mx/esquemas/retencionpago/1/intereses/intereses.xsd", ComplementoRetenciones;
    "arrendamientoenfideicomiso10", "Arrendamiento en Fideicomiso 1.0", "www.sat.gob.mx/esquemas/retencionpago/1/arrendamientoenfideicomiso/arrendamientoenfideicomiso.xsd", ComplementoRetenciones;
    "enajenaciondeacciones10", "Enajenación de Acciones 1.0", "www.sat.gob.mx/esquemas/retencionpago/1/enajenaciondeacciones/enajenaciondeacciones.xsd", ComplementoRetenciones;
    "fideicomisonoempresarial10", "Fideicomiso No Empresarial 1.0", "www.sat.gob.mx/esquemas/retencionpago/1/fideicomisonoempresarial/fideicomisonoempresarial.xsd", ComplementoRetenciones;
    "intereseshipotecarios10", "Intereses Hipotecarios 1.0", "www.sat.gob.mx/esquemas/retencionpago/1/intereseshipotecarios/intereseshipotecarios.xsd", ComplementoRetenciones;
    "operacionesconderivados10", "Operaciones con Derivados 1.0", "www.sat.gob.mx/esquemas/retencionpago/1/operacionesconderivados/operacionesconderivados.xsd", ComplementoRetenciones;
    "planesderetiro11", "Planes de Retiro 1.1", "www.sat.gob.mx/esquemas/retencionpago/1/planesderetiro11/planesderetiro11.xsd", ComplementoRetenciones;
    "premios10", "Premios 1.0", "www.sat.gob.mx/esquemas/retencionpago/1/premios/premios.xsd", ComplementoRetenciones;
    "sectorfinanciero10", "Sector Financiero 1.0", "www.sat.gob.mx/esquemas/retencionpago/1/sectorfinanciero/sectorfinanciero.xsd", ComplementoRetenciones;
}

/// Archivos XSLT de los que se leen los prefijos canónicos (en orden de preferencia).
pub const XSLT_SOURCES: &[&str] = &[
    "www.sat.gob.mx/sitio_internet/cfd/4/cadenaoriginal_4_0/cadenaoriginal_4_0.xslt",
    "www.sat.gob.mx/esquemas/retencionpago/2/retenciones.xslt",
];
