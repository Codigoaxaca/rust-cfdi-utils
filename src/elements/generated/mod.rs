// Código generado por `cargo run -p xtask -- elements`. No editar.
//! Módulos generados a partir de los XSD del SAT.

use crate::elements::spec::SchemaSpec;

pub mod aerolineas10;
pub mod aieps10;
pub mod arrendamientoenfideicomiso10;
pub mod cartaporte30;
pub mod cartaporte31;
pub mod cce20;
pub mod cfdi40;
pub mod consumodecombustibles11;
pub mod decreto10;
pub mod destruccion10;
pub mod detallista10;
pub mod dividendos10;
pub mod divisas10;
pub mod donat11;
pub mod ecc12;
pub mod enajenaciondeacciones10;
pub mod fideicomisonoempresarial10;
pub mod gceh10;
pub mod hidrocarburospetroliferos10;
pub mod iedu10;
pub mod ieeh10;
pub mod implocal10;
pub mod ine11;
pub mod intereses10;
pub mod intereseshipotecarios10;
pub mod leyendasfisc10;
pub mod nomina12;
pub mod notariospublicos10;
pub mod obrasarte10;
pub mod operacionesconderivados10;
pub mod pagoenespecie10;
pub mod pagos20;
pub mod pagosaextranjeros10;
pub mod pfic10;
pub mod planesderetiro11;
pub mod plataformastecnologicas10;
pub mod premios10;
pub mod registrofiscal10;
pub mod retenciones20;
pub mod sectorfinanciero10;
pub mod servicioparcial10;
pub mod spei10;
pub mod tfd11;
pub mod tpe10;
pub mod valesdedespensa10;
pub mod vehiculousado10;
pub mod ventavehiculos11;

/// Metadatos de todos los esquemas generados (CFDI, complementos y retenciones).
pub static SCHEMAS: &[&SchemaSpec] = &[
    &cfdi40::SCHEMA,
    &tfd11::SCHEMA,
    &pagos20::SCHEMA,
    &nomina12::SCHEMA,
    &cartaporte31::SCHEMA,
    &cartaporte30::SCHEMA,
    &cce20::SCHEMA,
    &implocal10::SCHEMA,
    &leyendasfisc10::SCHEMA,
    &ine11::SCHEMA,
    &iedu10::SCHEMA,
    &donat11::SCHEMA,
    &notariospublicos10::SCHEMA,
    &servicioparcial10::SCHEMA,
    &consumodecombustibles11::SCHEMA,
    &ecc12::SCHEMA,
    &divisas10::SCHEMA,
    &aerolineas10::SCHEMA,
    &vehiculousado10::SCHEMA,
    &ventavehiculos11::SCHEMA,
    &decreto10::SCHEMA,
    &destruccion10::SCHEMA,
    &obrasarte10::SCHEMA,
    &pagoenespecie10::SCHEMA,
    &valesdedespensa10::SCHEMA,
    &tpe10::SCHEMA,
    &gceh10::SCHEMA,
    &ieeh10::SCHEMA,
    &hidrocarburospetroliferos10::SCHEMA,
    &registrofiscal10::SCHEMA,
    &detallista10::SCHEMA,
    &pfic10::SCHEMA,
    &aieps10::SCHEMA,
    &spei10::SCHEMA,
    &retenciones20::SCHEMA,
    &dividendos10::SCHEMA,
    &pagosaextranjeros10::SCHEMA,
    &plataformastecnologicas10::SCHEMA,
    &intereses10::SCHEMA,
    &arrendamientoenfideicomiso10::SCHEMA,
    &enajenaciondeacciones10::SCHEMA,
    &fideicomisonoempresarial10::SCHEMA,
    &intereseshipotecarios10::SCHEMA,
    &operacionesconderivados10::SCHEMA,
    &planesderetiro11::SCHEMA,
    &premios10::SCHEMA,
    &sectorfinanciero10::SCHEMA,
];
