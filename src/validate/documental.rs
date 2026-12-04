use base64::prelude::{BASE64_STANDARD, Engine};

use super::{
    Asserts, Status, ValidationContext, Validator, complements, fecha_timestamp, parse_fecha,
};
use crate::CfdiVersion;
use crate::certificado::{Certificado, SatCertificateNumber, SignatureAlgorithm};
use crate::nodes::Node;
use crate::resolver::ResolverError;
use crate::utils::remove_regimen_capital;

const TFD_NAMESPACE: &str = "http://www.sat.gob.mx/TimbreFiscalDigital";
const REGISTRO_FISCAL_NAMESPACE: &str = "http://www.sat.gob.mx/registrofiscal";
const XSD_TITLE: &str = "El contenido XML sigue los esquemas XSD";

/// Comprueba el nombre, prefijo, namespace y versión de la raíz CFDI 4.0.
pub struct XmlDefinition;

impl Validator for XmlDefinition {
    fn validate(&self, node: &Node, asserts: &mut Asserts, _: &ValidationContext<'_>) {
        let version = CfdiVersion::V40;
        let namespace = node.attr("xmlns:cfdi");
        let name = node.name();
        let declared_version = node.attr("Version");
        let checks = [
            (
                "XML01",
                "El prefijo cfdi declara el namespace de CFDI 4.0",
                namespace == version.namespace(),
                namespace,
            ),
            (
                "XML02",
                "El nodo principal se llama cfdi:Comprobante",
                name == "cfdi:Comprobante",
                name,
            ),
            (
                "XML03",
                "La versión es 4.0",
                declared_version == version.as_str(),
                declared_version,
            ),
        ];
        for (code, title, valid, detail) in checks {
            asserts.put(
                code,
                Some(title),
                Some(Status::when(valid)),
                Some(&format!("Valor encontrado: {detail:?}")),
            );
        }
        if checks.iter().any(|&(_, _, valid, _)| !valid) {
            asserts.set_must_stop(true);
        }
    }
}

/// Comprueba los esquemas XSD y detiene la secuencia si detecta un incumplimiento.
pub struct XmlFollowSchema;

#[cfg(feature = "xsd")]
impl Validator for XmlFollowSchema {
    fn validate(&self, _: &Node, asserts: &mut Asserts, context: &ValidationContext<'_>) {
        use crate::xsd::{SchemaValidator, XsdError};
        use std::sync::{Arc, PoisonError};

        let (status, explanation) = if !context.options.check_schema {
            (
                Status::None,
                "La comprobación XSD se desactivó en las opciones".to_owned(),
            )
        } else if let Some(resolver) = &context.resolver {
            let result = if let Some(schema) = context.schema {
                schema
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .validate(context.xml)
            } else {
                SchemaValidator::with_shared_resolver(Arc::clone(resolver)).validate(context.xml)
            };
            match result {
                Ok(diagnostics) if diagnostics.is_empty() => (Status::Ok, String::new()),
                Ok(diagnostics) => (
                    Status::Error,
                    diagnostics
                        .iter()
                        .map(|diagnostic| {
                            format!("Línea {}: {}", diagnostic.line, diagnostic.message)
                        })
                        .collect::<Vec<_>>()
                        .join("\n"),
                ),
                Err(XsdError::Resolver(error)) => resolver_failure(error),
                Err(error) => (Status::Error, error.to_string()),
            }
        } else {
            (
                Status::None,
                "No se configuró un resolvedor de esquemas".to_owned(),
            )
        };
        asserts.put("XSD01", Some(XSD_TITLE), Some(status), Some(&explanation));
        if status == Status::Error {
            asserts.set_must_stop(true);
        }
    }

    fn supports_version(&self, _: CfdiVersion) -> bool {
        true
    }
}

#[cfg(not(feature = "xsd"))]
impl Validator for XmlFollowSchema {
    fn validate(&self, _: &Node, asserts: &mut Asserts, _: &ValidationContext<'_>) {
        asserts.put(
            "XSD01",
            Some(XSD_TITLE),
            Some(Status::None),
            Some("La feature xsd está desactivada"),
        );
    }

    fn supports_version(&self, _: CfdiVersion) -> bool {
        true
    }
}

fn resolver_failure(error: ResolverError) -> (Status, String) {
    let status = match error {
        ResolverError::Offline(_) => Status::None,
        ResolverError::Download { .. } => Status::Warning,
        _ => Status::Error,
    };
    (status, error.to_string())
}

/// Comprueba los datos del certificado del emisor y verifica el sello SHA-256.
pub struct SelloDigitalCertificado;

impl Validator for SelloDigitalCertificado {
    fn validate(&self, node: &Node, asserts: &mut Asserts, context: &ValidationContext<'_>) {
        asserts.register(&[
            ("SELLO01", "Se puede obtener el certificado del comprobante"),
            (
                "SELLO02",
                "El número del comprobante coincide con el número del certificado",
            ),
            (
                "SELLO03",
                "El RFC del emisor coincide con el RFC del certificado",
            ),
            (
                "SELLO04",
                "El nombre del emisor coincide con el nombre del certificado",
            ),
            (
                "SELLO05",
                "La fecha de emisión es igual o posterior al inicio de la vigencia del certificado",
            ),
            (
                "SELLO06",
                "La fecha de emisión es igual o anterior al fin de la vigencia del certificado",
            ),
            ("SELLO07", "El sello del comprobante está en Base64"),
            (
                "SELLO08",
                "El sello del comprobante corresponde al certificado y la cadena de origen",
            ),
        ]);
        let certificate = match Certificado::from_base64(node.attr("Certificado")) {
            Ok(certificate) => certificate,
            Err(error) => {
                asserts.put_status(
                    "SELLO01",
                    Status::Error,
                    Some(&format!("No se pudo leer el atributo Certificado: {error}")),
                );
                return;
            }
        };
        asserts.put_status("SELLO01", Status::Ok, None);

        let number = node.attr("NoCertificado");
        let expected_number = certificate.no_certificado();
        asserts.check(
            "SELLO02",
            number == expected_number,
            &format!("Certificado: {expected_number}, comprobante: {number}"),
        );

        let registro_fiscal = complements(node, "CFDIRegistroFiscal", REGISTRO_FISCAL_NAMESPACE)
            .next()
            .is_some()
            && stamps(node)
                .next()
                .is_some_and(|stamp| number == stamp.attr("NoCertificadoSAT"))
            && number == expected_number;
        if registro_fiscal {
            for code in ["SELLO03", "SELLO04"] {
                asserts.put_status(
                    code,
                    Status::None,
                    Some("En el CFDI Registro Fiscal el certificado corresponde al SAT"),
                );
            }
        } else {
            let rfc = node.search_attribute(&["cfdi:Emisor"], "Rfc");
            let name = node.search_attribute(&["cfdi:Emisor"], "Nombre");
            let expected_name = if rfc.chars().count() == 12 {
                remove_regimen_capital(certificate.nombre())
            } else {
                certificate.nombre()
            };
            asserts.check(
                "SELLO03",
                !rfc.is_empty() && rfc == certificate.rfc(),
                &format!("Certificado: {}, emisor: {rfc}", certificate.rfc()),
            );
            asserts.check(
                "SELLO04",
                !name.is_empty() && name == expected_name,
                &format!("Certificado: {expected_name}, emisor: {name}"),
            );
        }

        if let Some(fecha) =
            parse_fecha(node.attr("Fecha")).and_then(|date| fecha_timestamp(date, context))
        {
            let valid_from = certificate.valid_from();
            let valid_to = certificate.valid_to();
            let explanation = format!(
                "Vigencia: {valid_from} a {valid_to} (UTC). Fecha del comprobante: {} ({fecha} UTC)",
                node.attr("Fecha")
            );
            asserts.check("SELLO05", fecha >= valid_from, &explanation);
            asserts.check("SELLO06", fecha <= valid_to, &explanation);
        } else {
            for code in ["SELLO05", "SELLO06"] {
                asserts.put_status(
                    code,
                    Status::None,
                    Some("No se pudo interpretar la fecha del comprobante"),
                );
            }
        }

        let signature: Vec<_> = node
            .attr("Sello")
            .bytes()
            .filter(|byte| !byte.is_ascii_whitespace())
            .collect();
        let Ok(signature) = BASE64_STANDARD.decode(signature) else {
            asserts.put_status(
                "SELLO07",
                Status::Error,
                Some("El atributo Sello contiene Base64 inválido"),
            );
            return;
        };
        asserts.check(
            "SELLO07",
            !signature.is_empty(),
            if signature.is_empty() {
                "El atributo Sello está vacío"
            } else {
                ""
            },
        );
        if signature.is_empty() {
            return;
        }
        let result = context
            .cadena_origen
            .build_for_document(context.xml)
            .map_err(|error| format!("No se pudo generar la cadena de origen del CFDI: {error}"))
            .and_then(|cadena| {
                certificate
                    .verify(cadena.as_bytes(), &signature, SignatureAlgorithm::Sha256)
                    .map_err(|error| format!("No se pudo verificar el sello del CFDI: {error}"))
            });
        record_signature(
            asserts,
            "SELLO08",
            result,
            "El sello no corresponde a la cadena de origen del CFDI",
        );
    }
}

fn stamps(node: &Node) -> impl Iterator<Item = &Node> {
    complements(node, "TimbreFiscalDigital", TFD_NAMESPACE)
}

/// Comprueba que, si hay timbre, sea único y tenga versión 1.1.
pub struct TimbreFiscalDigitalVersion;

impl Validator for TimbreFiscalDigitalVersion {
    fn validate(&self, node: &Node, asserts: &mut Asserts, _: &ValidationContext<'_>) {
        const CODE: &str = "TFDVERSION01";
        asserts.register(&[(
            CODE,
            "Si existe el Timbre Fiscal Digital, su versión debe ser 1.1",
        )]);
        let mut stamps = stamps(node);
        match (stamps.next(), stamps.next()) {
            (Some(_), Some(_)) => {
                asserts.put_status(
                    CODE,
                    Status::Error,
                    Some("El CFDI contiene más de un Timbre Fiscal Digital"),
                );
            }
            (Some(stamp), None) => asserts.check(
                CODE,
                stamp.attr("Version") == "1.1",
                &format!("Versión del timbre: {:?}", stamp.attr("Version")),
            ),
            _ => {
                asserts.put_status(
                    CODE,
                    Status::None,
                    Some("El CFDI no contiene un Timbre Fiscal Digital"),
                );
            }
        }
    }
}

/// Comprueba la correspondencia del sello del CFDI y verifica el sello SAT del timbre.
pub struct TimbreFiscalDigitalSello;

impl Validator for TimbreFiscalDigitalSello {
    fn validate(&self, node: &Node, asserts: &mut Asserts, context: &ValidationContext<'_>) {
        const CODE: &str = "TFDSELLO01";
        asserts.register(&[(
            CODE,
            "El sello SAT del Timbre Fiscal Digital corresponde al certificado SAT",
        )]);
        let mut stamps = stamps(node);
        let Some(stamp) = stamps.next() else {
            asserts.put_status(
                CODE,
                Status::None,
                Some("El CFDI no contiene un Timbre Fiscal Digital"),
            );
            return;
        };
        if stamps.next().is_some() || stamp.attr("Version") != "1.1" {
            asserts.put_status(
                CODE,
                Status::None,
                Some("La verificación requiere un solo timbre de versión 1.1"),
            );
            return;
        }
        let sello_cfd = stamp.attr("SelloCFD");
        if sello_cfd.is_empty() || sello_cfd != node.attr("Sello") {
            asserts.put_status(
                CODE,
                Status::Error,
                Some("El SelloCFD del timbre está vacío o difiere del Sello del comprobante"),
            );
            return;
        }
        let number = stamp.attr("NoCertificadoSAT");
        if !SatCertificateNumber::is_valid(number) {
            asserts.put_status(
                CODE,
                Status::Error,
                Some(&format!("NoCertificadoSAT inválido: {number:?}")),
            );
            return;
        }
        let Some(resolver) = &context.resolver else {
            asserts.put_status(
                CODE,
                Status::None,
                Some("No se configuró un resolvedor de certificados del SAT"),
            );
            return;
        };
        let bytes = match resolver.resolve_sat_certificate(number) {
            Ok(bytes) => bytes,
            Err(error) => {
                let (status, explanation) = resolver_failure(error);
                asserts.put_status(
                    CODE,
                    status,
                    Some(&format!(
                        "No se obtuvo el certificado SAT {number}: {explanation}"
                    )),
                );
                return;
            }
        };
        let result = Certificado::from_bytes(&bytes)
            .map_err(|error| format!("No se pudo leer el certificado SAT {number}: {error}"))
            .and_then(|certificate| {
                if certificate.no_certificado() != number {
                    return Err(format!(
                        "El certificado obtenido no corresponde al número {number}"
                    ));
                }
                let cadena = context
                    .cadena_origen
                    .build_tfd(context.xml)
                    .map_err(|error| {
                        format!("No se pudo generar la cadena de origen del timbre: {error}")
                    })?;
                certificate
                    .verify_base64(
                        cadena.as_bytes(),
                        stamp.attr("SelloSAT"),
                        SignatureAlgorithm::Sha256,
                    )
                    .map_err(|error| format!("No se pudo verificar el sello SAT: {error}"))
            });
        record_signature(
            asserts,
            CODE,
            result,
            "El sello SAT no corresponde a la cadena de origen del timbre",
        );
    }
}

fn record_signature(
    asserts: &mut Asserts,
    code: &str,
    result: Result<bool, String>,
    mismatch: &str,
) {
    match result {
        Ok(valid) => asserts.check(code, valid, if valid { "" } else { mismatch }),
        Err(error) => {
            asserts.put_status(code, Status::Error, Some(&error));
        }
    }
}
