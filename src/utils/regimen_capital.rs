//! Eliminación del régimen de capital del nombre de una persona moral.
//!
//! A partir de CFDI 4.0 el nombre del emisor y del receptor debe registrarse
//! **sin** el régimen de capital (por ejemplo sin "SA DE CV"), pero el certificado
//! del SAT lo incluye en el nombre.

/// Sufijos de régimen de capital reconocidos (tomados de eclipxe13/CfdiUtils).
pub const REGIMEN_CAPITAL_SUFFIXES: &[&str] = &[
    "A EN P",
    "AA",
    "ABP",
    "AC",
    "AF",
    "AFORE",
    "AG",
    "ALPR",
    "APL",
    "APN",
    "AR DE IC DE CV DE RL",
    "AR DE IC DE CV",
    "AR DE IC DE RI",
    "AR DE IC DE RL DE CV",
    "AR DE IC DE RL",
    "AR DE IC",
    "AR",
    "ART",
    "C POR A",
    "CEL",
    "EPE",
    "EPS",
    "FA",
    "FC DE RL",
    "I A S",
    "IAP",
    "IBP",
    "INSTITUCION DE ASISTENCIA SOCIAL PRIVADA",
    "INSTITUCION DE BANCA MULTIPLE",
    "INSTITUTO DE ASISTENCIA SOCIAL",
    "L",
    "MI",
    "ORGANIZACIONES AUXILIARES DE CREDITO",
    "P EN C",
    "RI",
    "RL Y CV",
    "S C DE P S DE R L DE C V",
    "S C P R DE R L",
    "S DE CV",
    "S DE I DE OL",
    "S DE P DE RL",
    "S DE PR DE RI",
    "S DE PR DE RS",
    "S DE RL ART",
    "S DE RL DE CV MI",
    "S DE RL DE CV",
    "S DE RL DE IP DE CV",
    "S DE RL DE IP",
    "S DE RL MI ART",
    "S DE RL MI DE CV",
    "S DE RL MI",
    "S DE RL",
    "S DE SS DE R L",
    "S DE SS DE RI",
    "S DE SS",
    "S EN C DE CV",
    "S EN C DE RI DE CV",
    "S EN C DE RI",
    "S EN C DE RL DE CV",
    "S EN C DE RL",
    "S EN C POR A DE CV",
    "S EN C POR A DE RI DE CV",
    "S EN C POR A DE RI",
    "S EN C POR A DE RL DE CV",
    "S EN C POR A DE RL",
    "S EN C POR A",
    "S EN C",
    "S EN CS DE CV",
    "S EN NC DE CV",
    "S EN NC DE RI DE CV",
    "S EN NC DE RI",
    "S EN NC DE RL DE CV",
    "S EN NC DE RL",
    "SA DE CV DE RL",
    "SA DE CV S DE I DE C",
    "SA DE CV SFOL",
    "SA DE CV SFP",
    "SA DE CV SIID PM",
    "SA DE CV SIID",
    "SA DE CV SIRV",
    "SA DE CV SOFOM ENR",
    "SA DE CV SOFOM ER",
    "SA DE CV",
    "SA DE RI DE CV",
    "SA DE RI",
    "SA DE RL DE CV",
    "SA DE RL",
    "SA SOFOM EN R",
    "SA SOFOM ER",
    "SA",
    "SAB DE CV",
    "SAB",
    "SAPI DE CV",
    "S A P I DE CV",
    "SAPI DE CV,SOFOM,ENR",
    "SAPI",
    "SAS DE CV",
    "SAS",
    "SC DE C DE B Y S DE RL DE CV",
    "SC DE C DE RL DE CV",
    "SC DE C DE RL",
    "SC DE C DE RS DE CV",
    "SC DE C DE RS",
    "SC DE CV DE RL",
    "SC DE CV",
    "SC DE P DE RL DE CV",
    "SC DE P DE RL",
    "SC DE P DE RS DE CV",
    "SC DE P DE RS",
    "SC DE RI",
    "SC DE RL DE CV",
    "SC DE RL DE IP Y CV",
    "SC DE RL MI",
    "SC DE RL",
    "SC DE RS DE CV",
    "SC DE RS",
    "SC DE S DE RL DE CV",
    "SC PBS RL",
    "SC",
    "SCAPRL de CV",
    "SCL (LIMITADA)",
    "SCL DE CV",
    "SCP",
    "SCPC DE RL DE CV",
    "SCPR DE RL DE C V",
    "SCS (SUPLEMENTADA)",
    "SCU",
    "SGC",
    "SIEFORE",
    "SIID",
    "SIN TIPO DE SOCIEDAD",
    "SL",
    "SNC",
    "SOCIEDAD CIVIL UNIVERSAL",
    "SOCIEDAD COOPERATIVA DE RESPONSABILIDAD LIMITADA",
    "SOCIEDAD COOPERATIVA",
    "SOCIEDAD EN NOMBRE COLECTIVO",
    "SOCIEDAD MUTUALISTA DE SEGUROS DE VIDA O DE DAÑOS",
    "SOCIEDADES DE INVERSION COMUNES",
    "SOCIEDADES DE INVERSION DE CAPITALES",
    "SOCIEDADES DE INVERSIÓN",
    "SOFOL",
    "SP DE RL DE CV",
    "SPA DE RL DE CV",
    "SPR DE CV",
    "SPR DE RI DE CV",
    "SPR DE RI",
    "SPR DE RL DE CV",
    "SPR DE RL",
    "SPR DE RS DE CV",
    "SPR",
    "U DE C",
    "U DE E DE R L",
    "U DE E",
    "UE",
    "USPR DE RI",
    "USPR DE RL",
];

/// Elimina el régimen de capital al final del nombre, si existe.
///
/// Se compara sin distinguir mayúsculas y minúsculas, y el sufijo debe estar
/// separado del nombre por al menos un espacio.
///
/// ```
/// use cfdiutils::utils::remove_regimen_capital;
///
/// assert_eq!(remove_regimen_capital("ESCUELA KEMPER URGATE SA DE CV"), "ESCUELA KEMPER URGATE");
/// assert_eq!(remove_regimen_capital("ACME SAPI de CV"), "ACME");
/// assert_eq!(remove_regimen_capital("JUAN PEREZ"), "JUAN PEREZ");
/// ```
pub fn remove_regimen_capital(name: &str) -> &str {
    for (index, ch) in name.char_indices() {
        if ch != ' ' || name[..index].ends_with(' ') {
            continue;
        }
        let rest = name[index..].trim_start_matches(' ');
        if REGIMEN_CAPITAL_SUFFIXES
            .iter()
            .any(|suffix| suffix.to_uppercase() == rest.to_uppercase())
        {
            return &name[..index];
        }
    }
    name
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_longest_leftmost_suffix() {
        assert_eq!(remove_regimen_capital("FOO SA DE CV"), "FOO");
        assert_eq!(remove_regimen_capital("FOO  SA"), "FOO");
        assert_eq!(remove_regimen_capital("FOO SA DE CV SOFOM ENR"), "FOO");
        assert_eq!(remove_regimen_capital("FOO S DE RL DE CV"), "FOO");
        assert_eq!(remove_regimen_capital("SA DE CV"), "SA DE CV");
        assert_eq!(remove_regimen_capital("FOOSA"), "FOOSA");
    }
}
