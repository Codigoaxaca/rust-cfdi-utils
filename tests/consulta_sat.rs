//! Pruebas de integración del módulo `consulta_sat`.

use std::time::Duration;

use cfdiutils::consulta_sat::{
    CodigoEstatus, Config, ConsultaSatError, DEFAULT_SERVICE_URL, EsCancelable, EstadoCfdi,
    EstatusCancelacion, RequestParameters, SOAP_ACTION, StatusResponse, ValidacionEfos,
    VersionCfdi, build_soap_request, build_soap_request_from_expression, parse_soap_response,
};
use rust_decimal_macros::dec;

const UUID: &str = "CEE4BE01-ADFA-4DEB-8421-ADD60F0BEDAC";
const URL: &str = "https://verificacfdi.facturaelectronica.sat.gob.mx/default.aspx";

fn asset(nombre: &str) -> String {
    let ruta = format!("{}/tests/assets/{nombre}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&ruta).unwrap_or_else(|e| panic!("no se pudo leer {ruta}: {e}"))
}

fn respuesta(nombre: &str) -> StatusResponse {
    parse_soap_response(&asset(&format!("consulta_sat/{nombre}"))).unwrap()
}

fn parametros(version: VersionCfdi, rfc: [&str; 2], total: &str) -> RequestParameters {
    RequestParameters::new(version, rfc[0], rfc[1], total, UUID, "0123456789").unwrap()
}

fn ejemplo(version: VersionCfdi) -> RequestParameters {
    parametros(version, ["EKU9003173C9", "COSC8001137NA"], "1,234.5678")
}

mod expresiones {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn constructor_y_accesores() {
        let p = ejemplo(VersionCfdi::V33);
        assert_eq!(p.version(), VersionCfdi::V33);
        assert_eq!(p.rfc_emisor(), "EKU9003173C9");
        assert_eq!(p.rfc_receptor(), "COSC8001137NA");
        assert_eq!(p.total(), "1,234.5678");
        assert_eq!(p.total_decimal(), dec!(1234.5678));
        assert_eq!(p.uuid(), UUID);
        assert_eq!(p.sello(), "0123456789");
    }

    #[test]
    fn versiones_33_y_40() {
        let esperado =
            format!("{URL}?id={UUID}&re=EKU9003173C9&rr=COSC8001137NA&tt=1234.5678&fe=23456789");
        assert_eq!(ejemplo(VersionCfdi::V33).expression(), esperado);
        assert_eq!(ejemplo(VersionCfdi::V40).expression(), esperado);
    }

    #[test]
    fn version_32() {
        assert_eq!(
            ejemplo(VersionCfdi::V33)
                .with_version(VersionCfdi::V32)
                .expression(),
            format!("?re=EKU9003173C9&rr=COSC8001137NA&tt=0000001234.567800&id={UUID}")
        );
    }

    #[test]
    fn formatos_del_total() {
        // (total, CFDI 3.3 / 4.0, CFDI 3.2)
        let casos = [
            ("9.123456", "9.123456", "0000000009.123456"),
            ("0.123456", "0.123456", "0000000000.123456"),
            ("1", "1.0", "0000000001.000000"),
            ("0.1", "0.1", "0000000000.100000"),
            ("1.1", "1.1", "0000000001.100000"),
            ("0", "0.0", "0000000000.000000"),
            ("0.99", "0.99", "0000000000.990000"),
            ("100", "100.0", "0000000100.000000"),
            ("1000.00", "1000.0", "0000001000.000000"),
            ("0.1234567", "0.123457", "0000000000.123457"),
            ("1.0000005", "1.000001", "0000000001.000001"),
            ("0.9999999", "1.0", "0000000001.000000"),
            ("2,010.010000", "2010.01", "0000002010.010000"),
            (".5", "0.5", "0000000000.500000"),
            ("0001.50", "1.5", "0000000001.500000"),
            (
                "9999999999.999999",
                "9999999999.999999",
                "9999999999.999999",
            ),
            // Más de 10 enteros no cabe en el ancho de CFDI 3.2: no se recorta.
            ("12345678901.5", "12345678901.5", "12345678901.500000"),
            (
                "123456789012345678.123456",
                "123456789012345678.123456",
                "123456789012345678.123456",
            ),
        ];
        for (total, moderno, antiguo) in casos {
            let p = parametros(VersionCfdi::V40, ["A", "B"], total);
            assert!(
                p.expression().contains(&format!("&tt={moderno}&")),
                "total {total:?}: {}",
                p.expression()
            );
            let p = p.with_version(VersionCfdi::V32);
            assert!(
                p.expression().contains(&format!("&tt={antiguo}&")),
                "total {total:?}: {}",
                p.expression()
            );
        }
    }

    #[test]
    fn total_no_valido() {
        for total in ["", "abc", "-1.00", "12.34.56"] {
            let error = RequestParameters::new(VersionCfdi::V40, "A", "B", total, UUID, "")
                .expect_err(total);
            assert!(matches!(error, ConsultaSatError::TotalInvalido(_)));
        }
    }

    #[test]
    fn version_desde_texto() {
        for texto in ["3.2", "3.3", "4.0"] {
            assert_eq!(texto.parse::<VersionCfdi>().unwrap().to_string(), texto);
        }
        let error = "1.1".parse::<VersionCfdi>().unwrap_err();
        assert!(matches!(error, ConsultaSatError::VersionNoSoportada(v) if v == "1.1"));
    }

    #[test]
    fn rfc_con_ampersand_usa_escape_xml() {
        // El SAT usa escapes de XML y no de URL: `&` es `&amp;` y la `Ñ` no cambia.
        let p = parametros(
            VersionCfdi::V33,
            ["Ñ&A010101AAA", "Ñ&A991231AA0"],
            "1,234.5678",
        );
        assert_eq!(p.rfc_emisor(), "Ñ&A010101AAA");
        let moderno = format!(
            "{URL}?id={UUID}&re=Ñ&amp;A010101AAA&rr=Ñ&amp;A991231AA0&tt=1234.5678&fe=23456789"
        );
        assert_eq!(p.expression(), moderno);
        assert_eq!(
            p.clone().with_version(VersionCfdi::V40).expression(),
            moderno
        );
        assert_eq!(
            p.with_version(VersionCfdi::V32).expression(),
            format!("?re=Ñ&amp;A010101AAA&rr=Ñ&amp;A991231AA0&tt=0000001234.567800&id={UUID}")
        );
    }

    #[test]
    fn interpretar_expresion_33_y_32() {
        for version in [VersionCfdi::V40, VersionCfdi::V32] {
            let original = parametros(version, ["Ñ&A010101AAA", "A&B991231AA0"], "1234.5678");
            let leido = RequestParameters::from_expression(&original.expression()).unwrap();
            assert_eq!(leido.version(), version);
            assert_eq!(leido.rfc_emisor(), "Ñ&A010101AAA");
            assert_eq!(leido.rfc_receptor(), "A&B991231AA0");
            assert_eq!(leido.total_decimal(), dec!(1234.5678));
            assert_eq!(leido.uuid(), UUID);
            assert_eq!(leido.expression(), original.expression());
        }
    }

    #[test]
    fn interpretar_expresion_con_ampersand_sin_escapar() {
        let leido = RequestParameters::from_expression(&format!(
            "  {URL}?id={UUID}&re=A&B010101AAA&rr=COSC8001137NA&tt=1.0&fe=/OAgdg==\n"
        ))
        .unwrap();
        assert_eq!(leido.rfc_emisor(), "A&B010101AAA");
        assert_eq!(leido.sello(), "/OAgdg==");
    }

    #[test]
    fn expresiones_no_validas() {
        let casos = [
            "".to_owned(),
            "https://example.com/?id=1".to_owned(),
            URL.to_owned(),
            format!("{URL}?id={UUID}&re=A&rr=B&tt=1.0"),
            format!("{URL}?id={UUID}&re=A&rr=B&tt=1.0&fe=x&fe=y"),
            format!("?re=A&rr=B&tt=1.0&id={UUID}&re=C"),
            "?foo=1".to_owned(),
            "?sinvalor".to_owned(),
        ];
        for caso in casos {
            let error = RequestParameters::from_expression(&caso).expect_err(&caso);
            assert!(
                matches!(error, ConsultaSatError::ExpresionInvalida(_)),
                "{caso}: {error}"
            );
        }
        let error =
            RequestParameters::from_expression(&format!("?re=A&rr=B&tt=x&id={UUID}")).unwrap_err();
        assert!(matches!(error, ConsultaSatError::TotalInvalido(_)));
    }
}

mod desde_xml {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn cfdi_32() {
        let p = RequestParameters::from_xml(&asset("cfdi32-real.xml")).unwrap();
        assert_eq!(p.version(), VersionCfdi::V32);
        assert_eq!(p.rfc_emisor(), "CTO021007DZ8");
        assert_eq!(p.rfc_receptor(), "XAXX010101000");
        assert_eq!(p.uuid(), "80824F3B-323E-407B-8F8E-40D83FE2E69F");
        assert!(p.sello().ends_with("YRbgmmVYiA=="));
        assert_eq!(p.total_decimal(), dec!(4685));
        assert_eq!(
            p.expression(),
            "?re=CTO021007DZ8&rr=XAXX010101000&tt=0000004685.000000\
             &id=80824F3B-323E-407B-8F8E-40D83FE2E69F"
        );
    }

    #[test]
    fn cfdi_33() {
        let p = RequestParameters::from_xml(&asset("cfdi33-real.xml")).unwrap();
        assert_eq!(p.version(), VersionCfdi::V33);
        assert_eq!(p.rfc_emisor(), "POT9207213D6");
        assert_eq!(p.rfc_receptor(), "DIM8701081LA");
        assert_eq!(p.uuid(), UUID);
        assert!(p.sello().ends_with("XmE4/OAgdg=="));
        assert_eq!(
            p.expression(),
            format!("{URL}?id={UUID}&re=POT9207213D6&rr=DIM8701081LA&tt=2010.01&fe=/OAgdg==")
        );
    }

    #[test]
    fn cfdi_40() {
        let p = RequestParameters::from_xml(&asset("cfdi40-real.xml")).unwrap();
        assert_eq!(p.version(), VersionCfdi::V40);
        assert_eq!(p.rfc_emisor(), "ISD950921HE5");
        assert_eq!(p.rfc_receptor(), "COSC8001137NA");
        assert_eq!(p.uuid(), "C2832671-DA6D-11EF-A83D-00155D012007");
        assert!(p.sello().ends_with("FoYRhNjeNw=="));
        assert_eq!(
            p.expression(),
            format!(
                "{URL}?id=C2832671-DA6D-11EF-A83D-00155D012007\
                 &re=ISD950921HE5&rr=COSC8001137NA&tt=1000.0&fe=hNjeNw=="
            )
        );
    }

    fn cfdi_minimo(raiz: &str, hijos: &str) -> String {
        format!(
            r#"<c:Comprobante xmlns:c="http://www.sat.gob.mx/cfd/4"
                 xmlns:t="http://www.sat.gob.mx/TimbreFiscalDigital" {raiz}>{hijos}</c:Comprobante>"#
        )
    }

    const RAIZ: &str = r#"Version="4.0" Total="10" Sello="abcdefghij""#;
    const HIJOS: &str = r#"<c:Emisor Rfc="A&amp;B010101AAA"/><c:Receptor Rfc="XAXX010101000"/>
        <c:Complemento/><c:Complemento><t:TimbreFiscalDigital UUID="X"/></c:Complemento>"#;

    #[test]
    fn con_bom_entidades_y_varios_complementos() {
        let xml = format!("\u{feff}{}", cfdi_minimo(RAIZ, HIJOS));
        let p = RequestParameters::from_xml(&xml).unwrap();
        assert_eq!(p.rfc_emisor(), "A&B010101AAA");
        assert_eq!(
            p.expression(),
            format!("{URL}?id=X&re=A&amp;B010101AAA&rr=XAXX010101000&tt=10.0&fe=cdefghij")
        );
    }

    #[test]
    fn datos_faltantes() {
        let casos = [
            cfdi_minimo(RAIZ, ""),
            cfdi_minimo(r#"Version="4.0" Sello="x""#, HIJOS),
            cfdi_minimo(r#"Version="4.0" Total="1""#, HIJOS),
            cfdi_minimo(RAIZ, r#"<c:Emisor Rfc="A"/><c:Receptor Rfc="B"/>"#),
        ];
        for xml in casos {
            let error = RequestParameters::from_xml(&xml).unwrap_err();
            assert!(
                matches!(error, ConsultaSatError::DatoFaltante(_)),
                "{error}"
            );
        }
    }

    #[test]
    fn documentos_no_soportados() {
        let error = RequestParameters::from_xml("<a/>").unwrap_err();
        assert!(matches!(error, ConsultaSatError::NoEsCfdi { .. }));

        let error = RequestParameters::from_xml("<Comprobante version=\"2.2\"/>").unwrap_err();
        assert!(matches!(error, ConsultaSatError::NoEsCfdi { .. }));

        let xml = cfdi_minimo(r#"Version="3.3" Total="1" Sello="x""#, HIJOS);
        let error = RequestParameters::from_xml(&xml).unwrap_err();
        assert!(matches!(error, ConsultaSatError::VersionNoSoportada(v) if v == "3.3"));

        let error = RequestParameters::from_xml("no es xml").unwrap_err();
        assert!(matches!(error, ConsultaSatError::XmlInvalido(_)));
    }
}

mod soap {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn configuracion_predeterminada() {
        let config = Config::default();
        assert_eq!(config.service_url, DEFAULT_SERVICE_URL);
        assert_eq!(config.timeout, Duration::from_secs(10));
    }

    #[test]
    fn peticion() {
        let config = Config {
            service_url: "http://localhost/servicio".to_owned(),
            ..Config::default()
        };
        let p = parametros(VersionCfdi::V40, ["Ñ&A010101AAA", "B"], "1");
        let peticion = build_soap_request(&p, &config);
        assert_eq!(peticion.url, "http://localhost/servicio");
        assert_eq!(peticion.soap_action, SOAP_ACTION);
        assert_eq!(peticion.content_type, "text/xml; charset=utf-8");
        assert_eq!(
            peticion.headers(),
            [
                ("Content-Type", "text/xml; charset=utf-8".to_owned()),
                (
                    "SOAPAction",
                    "\"http://tempuri.org/IConsultaCFDIService/Consulta\"".to_owned()
                ),
            ]
        );

        // La expresión llega íntegra al servidor después de interpretar el XML.
        let document = roxmltree::Document::parse(&peticion.body).unwrap();
        let nodo = document
            .descendants()
            .find(|n| n.has_tag_name(("http://tempuri.org/", "expresionImpresa")))
            .unwrap();
        assert_eq!(nodo.text().unwrap(), p.expression());
        assert!(
            nodo.parent()
                .unwrap()
                .has_tag_name(("http://tempuri.org/", "Consulta"))
        );
    }

    #[test]
    fn peticion_desde_expresion_arbitraria() {
        let peticion = build_soap_request_from_expression("<a>&b ]]> \"c\"", &Config::default());
        let document = roxmltree::Document::parse(&peticion.body).unwrap();
        let texto = document.descendants().find_map(|n| n.text()).unwrap();
        assert_eq!(texto, "<a>&b ]]> \"c\"");
    }

    #[test]
    fn vigente() {
        let r = respuesta("vigente-cancelable-con-aceptacion.xml");
        assert_eq!(
            r.codigo_estatus_raw(),
            "S - Comprobante obtenido satisfactoriamente."
        );
        assert_eq!(r.codigo_estatus(), CodigoEstatus::Satisfactorio);
        assert_eq!(r.estado(), EstadoCfdi::Vigente);
        assert_eq!(r.es_cancelable_raw(), "Cancelable con aceptación");
        assert_eq!(r.es_cancelable(), EsCancelable::CancelableConAceptacion);
        assert_eq!(r.estatus_cancelacion_raw(), "");
        assert_eq!(r.estatus_cancelacion(), EstatusCancelacion::Ninguno);
        assert_eq!(r.validacion_efos(), ValidacionEfos::NoListado);
        assert!(r.is_satisfactorio() && r.is_vigente());
        assert!(!r.is_cancelado() && !r.is_no_encontrado() && !r.is_efos_listado());
    }

    #[test]
    fn en_proceso() {
        let r = respuesta("vigente-en-proceso.xml");
        assert_eq!(r.estatus_cancelacion(), EstatusCancelacion::EnProceso);
        assert!(r.is_vigente());
    }

    #[test]
    fn cancelado() {
        let r = respuesta("cancelado.xml");
        assert!(r.is_satisfactorio() && r.is_cancelado());
        assert_eq!(r.es_cancelable(), EsCancelable::SinInformacion);
        assert_eq!(r.estatus_cancelacion(), EstatusCancelacion::Ninguno);
    }

    #[test]
    fn cancelado_con_aceptacion_y_efos() {
        let r = respuesta("cancelado-con-aceptacion-efos.xml");
        assert_eq!(
            r.estatus_cancelacion(),
            EstatusCancelacion::CanceladoConAceptacion
        );
        assert!(r.estatus_cancelacion().is_cancelado());
        assert!(r.is_efos_listado());
    }

    #[test]
    fn elementos_nil() {
        let r = respuesta("vigente-estatus-nil.xml");
        assert_eq!(r.es_cancelable(), EsCancelable::NoCancelable);
        assert_eq!(r.estatus_cancelacion(), EstatusCancelacion::Ninguno);
        assert_eq!(r.validacion_efos(), ValidacionEfos::SinInformacion);
    }

    #[test]
    fn no_encontrado() {
        let r = respuesta("no-encontrado-601.xml");
        assert_eq!(r.codigo_estatus(), CodigoEstatus::ExpresionNoValida);
        assert_eq!(r.estado(), EstadoCfdi::NoEncontrado);
        assert!(!r.is_satisfactorio() && r.is_no_encontrado());
        assert!(!r.is_vigente() && !r.is_cancelado());

        let r = respuesta("no-encontrado-601-sin-efos.xml");
        assert_eq!(r.validacion_efos(), ValidacionEfos::SinInformacion);
        assert!(!r.validacion_efos().is_no_listado());

        let r = respuesta("no-encontrado-602.xml");
        assert_eq!(r.codigo_estatus(), CodigoEstatus::ComprobanteNoEncontrado);
        assert_eq!(r.es_cancelable(), EsCancelable::SinInformacion);
    }

    #[test]
    fn fault() {
        let error =
            parse_soap_response(&asset("consulta_sat/fault-accion-no-soportada.xml")).unwrap_err();
        match error {
            ConsultaSatError::SoapFault { codigo, mensaje } => {
                assert_eq!(codigo, "a:ActionNotSupported");
                assert!(mensaje.contains("ContractFilter mismatch"));
            }
            otro => panic!("error inesperado: {otro}"),
        }
    }

    #[test]
    fn respuestas_no_validas() {
        let envolver = |contenido: &str| {
            format!(
                r#"<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/"><s:Body>
                <ConsultaResponse xmlns="http://tempuri.org/">{contenido}</ConsultaResponse>
                </s:Body></s:Envelope>"#
            )
        };
        let casos = [
            (String::new(), "vacía"),
            ("<html><p>error</html>".to_owned(), "XML"),
            (envolver(""), "ConsultaResult"),
            (envolver("<ConsultaResult/>"), "CodigoEstatus"),
            (
                envolver("<ConsultaResult><CodigoEstatus/></ConsultaResult>"),
                "Estado",
            ),
        ];
        for (xml, esperado) in casos {
            let error = parse_soap_response(&xml).unwrap_err();
            assert!(
                matches!(&error, ConsultaSatError::RespuestaInvalida(m) if m.contains(esperado)),
                "{xml}: {error}"
            );
        }
        // Presentes pero vacíos es una respuesta válida.
        let r = parse_soap_response(&envolver(
            "<ConsultaResult><CodigoEstatus/><Estado/></ConsultaResult>",
        ))
        .unwrap();
        assert_eq!(r, StatusResponse::default());
    }
}

mod estados {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn valores_oficiales_ida_y_vuelta() {
        macro_rules! verificar {
            ($tipo:ident: $($variante:ident),+) => {
                $(assert_eq!($tipo::from($tipo::$variante.as_str()), $tipo::$variante);)+
            };
        }
        verificar!(CodigoEstatus: Satisfactorio, ExpresionNoValida, ComprobanteNoEncontrado);
        verificar!(EstadoCfdi: Vigente, Cancelado, NoEncontrado);
        verificar!(EsCancelable: SinInformacion, NoCancelable, CancelableSinAceptacion,
            CancelableConAceptacion);
        verificar!(EstatusCancelacion: Ninguno, CanceladoSinAceptacion, EnProceso,
            PlazoVencido, CanceladoConAceptacion, SolicitudRechazada);
        verificar!(ValidacionEfos: SinInformacion, Listado, NoListado);
    }

    #[test]
    fn tolera_acentos_mayusculas_y_espacios() {
        assert_eq!(
            EsCancelable::from("CANCELABLE SIN ACEPTACION"),
            EsCancelable::CancelableSinAceptacion
        );
        assert_eq!(
            EstatusCancelacion::from(" cancelado  con Aceptación. "),
            EstatusCancelacion::CanceladoConAceptacion
        );
        assert_eq!(EstadoCfdi::from("no encontrado"), EstadoCfdi::NoEncontrado);
        assert_eq!(
            CodigoEstatus::from("N-601: La expresion..."),
            CodigoEstatus::ExpresionNoValida
        );
        assert_eq!(ValidacionEfos::from("201"), ValidacionEfos::NoListado);
    }

    #[test]
    fn valores_no_previstos_se_conservan() {
        let r = StatusResponse::new(
            "N - 999: Otro",
            "En revisión",
            "Cancelable con autorización",
            "Algo nuevo",
            "104",
        );
        assert_eq!(
            r.codigo_estatus(),
            CodigoEstatus::Desconocido("N - 999: Otro".to_owned())
        );
        assert_eq!(r.estado().to_string(), "En revisión");
        assert_eq!(
            r.es_cancelable(),
            EsCancelable::Desconocido("Cancelable con autorización".to_owned())
        );
        assert!(!r.es_cancelable().is_cancelable());
        assert_eq!(r.estatus_cancelacion().to_string(), "Algo nuevo");
        assert_eq!(
            r.validacion_efos(),
            ValidacionEfos::Desconocido("104".to_owned())
        );
        assert!(!r.is_satisfactorio());
        assert!(matches!(
            CodigoEstatus::from("Sin respuesta"),
            CodigoEstatus::Desconocido(_)
        ));
    }
}

/// Servidor HTTP mínimo que atiende una sola petición.
#[cfg(any(feature = "http", feature = "async"))]
mod servidor {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::thread::JoinHandle;
    use std::time::Duration;

    use cfdiutils::consulta_sat::Config;

    pub fn responder(
        estado: &'static str,
        cuerpo: String,
        demora: Duration,
    ) -> (Config, JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let config = Config {
            service_url: format!("http://{}/servicio", listener.local_addr().unwrap()),
            timeout: Duration::from_secs(5),
        };
        let hilo = std::thread::spawn(move || {
            let (mut conexion, _) = listener.accept().unwrap();
            let mut lector = BufReader::new(conexion.try_clone().unwrap());
            let mut peticion = String::new();
            let mut longitud = 0;
            loop {
                let mut linea = String::new();
                lector.read_line(&mut linea).unwrap();
                if let Some(valor) = linea.to_ascii_lowercase().strip_prefix("content-length:") {
                    longitud = valor.trim().parse().unwrap();
                }
                peticion.push_str(&linea);
                if linea == "\r\n" {
                    break;
                }
            }
            let mut contenido = vec![0; longitud];
            lector.read_exact(&mut contenido).unwrap();
            peticion.push_str(&String::from_utf8(contenido).unwrap());

            std::thread::sleep(demora);
            // El cliente puede haber cerrado la conexión (prueba de tiempo de espera).
            let _ = write!(
                conexion,
                "HTTP/1.1 {estado}\r\nContent-Type: text/xml; charset=utf-8\r\n\
                 Content-Length: {}\r\nConnection: close\r\n\r\n{cuerpo}",
                cuerpo.len()
            );
            peticion
        });
        (config, hilo)
    }

    pub fn verificar_peticion(peticion: &str) {
        let minusculas = peticion.to_ascii_lowercase();
        assert!(peticion.starts_with("POST /servicio HTTP/1.1\r\n"));
        assert!(minusculas.contains("content-type: text/xml; charset=utf-8\r\n"));
        assert!(
            minusculas
                .contains("soapaction: \"http://tempuri.org/iconsultacfdiservice/consulta\"\r\n")
        );
        assert!(minusculas.contains("user-agent: cfdiutils/"));
        assert!(peticion.contains("<c:expresionImpresa>"));
    }
}

#[cfg(feature = "http")]
mod bloqueante {
    use super::servidor::{responder, verificar_peticion};
    use super::*;
    use cfdiutils::consulta_sat::WebService;
    use pretty_assertions::assert_eq;

    #[test]
    fn consulta() {
        let cuerpo = asset("consulta_sat/vigente-cancelable-con-aceptacion.xml");
        let (config, hilo) = responder("200 OK", cuerpo, Duration::ZERO);
        let r = WebService::new(config)
            .consultar(&ejemplo(VersionCfdi::V40))
            .unwrap();
        assert!(r.is_vigente());
        verificar_peticion(&hilo.join().unwrap());
    }

    #[test]
    fn fault_con_estado_500() {
        let cuerpo = asset("consulta_sat/fault-accion-no-soportada.xml");
        let (config, hilo) = responder("500 Internal Server Error", cuerpo, Duration::ZERO);
        let error = WebService::new(config)
            .consultar_expresion("foo")
            .unwrap_err();
        assert!(
            matches!(error, ConsultaSatError::SoapFault { .. }),
            "{error}"
        );
        hilo.join().unwrap();
    }

    #[test]
    fn estado_http_no_exitoso() {
        let (config, hilo) = responder(
            "503 Service Unavailable",
            "<html>fuera de servicio</html>".to_owned(),
            Duration::ZERO,
        );
        let error = WebService::new(config)
            .consultar_expresion("foo")
            .unwrap_err();
        assert!(
            matches!(error, ConsultaSatError::EstadoHttp(503)),
            "{error}"
        );
        hilo.join().unwrap();
    }

    #[test]
    fn tiempo_de_espera_tambien_con_agente_propio() {
        let (mut config, hilo) = responder("200 OK", String::new(), Duration::from_millis(600));
        config.timeout = Duration::from_millis(100);
        let agente = ureq::Agent::new_with_defaults();
        let error = WebService::with_agent(config, agente)
            .consultar_expresion("foo")
            .unwrap_err();
        assert!(matches!(error, ConsultaSatError::Transporte(_)), "{error}");
        hilo.join().unwrap();
    }

    fn consultar_en_vivo(nombre: &str) {
        let p = RequestParameters::from_xml(&asset(nombre)).unwrap();
        let r = WebService::default().consultar(&p).unwrap();
        println!("{nombre}: {r:#?}");
        assert!(r.is_satisfactorio());
        assert!(r.is_vigente() || r.is_cancelado());
    }

    #[test]
    #[ignore = "requiere red: consulta el web service del SAT"]
    fn sat_en_vivo_cfdi40() {
        consultar_en_vivo("cfdi40-real.xml");
    }

    #[test]
    #[ignore = "requiere red: consulta el web service del SAT"]
    fn sat_en_vivo_cfdi33() {
        consultar_en_vivo("cfdi33-real.xml");
    }

    #[test]
    #[ignore = "requiere red: consulta el web service del SAT"]
    fn sat_en_vivo_cfdi32() {
        consultar_en_vivo("cfdi32-real.xml");
    }

    #[test]
    #[ignore = "requiere red: consulta el web service del SAT"]
    fn sat_en_vivo_total_alterado() {
        let p = RequestParameters::new(
            VersionCfdi::V33,
            "POT9207213D6",
            "DIM8701081LA",
            "1010.01",
            UUID,
            "/OAgdg==",
        )
        .unwrap();
        let r = WebService::default().consultar(&p).unwrap();
        println!("{r:#?}");
        assert_eq!(r.codigo_estatus(), CodigoEstatus::ExpresionNoValida);
        assert!(r.is_no_encontrado());
    }
}

#[cfg(feature = "async")]
mod asincrono {
    use super::servidor::{responder, verificar_peticion};
    use super::*;
    use cfdiutils::consulta_sat::AsyncWebService;

    fn ejecutar<F: Future>(futuro: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(futuro)
    }

    #[test]
    fn consulta() {
        let cuerpo = asset("consulta_sat/cancelado.xml");
        let (config, hilo) = responder("200 OK", cuerpo, Duration::ZERO);
        let servicio = AsyncWebService::new(config).unwrap();
        let r = ejecutar(servicio.consultar(&ejemplo(VersionCfdi::V40))).unwrap();
        assert!(r.is_cancelado());
        verificar_peticion(&hilo.join().unwrap());
    }

    #[test]
    fn fault_con_estado_500() {
        let cuerpo = asset("consulta_sat/fault-accion-no-soportada.xml");
        let (config, hilo) = responder("500 Internal Server Error", cuerpo, Duration::ZERO);
        let servicio = AsyncWebService::new(config).unwrap();
        let error = ejecutar(servicio.consultar_expresion("foo")).unwrap_err();
        assert!(
            matches!(error, ConsultaSatError::SoapFault { .. }),
            "{error}"
        );
        hilo.join().unwrap();
    }

    #[test]
    fn tiempo_de_espera() {
        let (mut config, hilo) = responder("200 OK", String::new(), Duration::from_millis(600));
        config.timeout = Duration::from_millis(100);
        let servicio = AsyncWebService::new(config).unwrap();
        let error = ejecutar(servicio.consultar_expresion("foo")).unwrap_err();
        assert!(matches!(error, ConsultaSatError::Transporte(_)), "{error}");
        hilo.join().unwrap();
    }

    #[test]
    fn futuro_enviable_entre_hilos() {
        fn es_send<T: Send>(_: &T) {}
        let servicio = AsyncWebService::new(Config::default()).unwrap();
        let p = ejemplo(VersionCfdi::V40);
        es_send(&servicio.consultar(&p));
    }

    #[test]
    #[ignore = "requiere red: consulta el web service del SAT"]
    fn sat_en_vivo_cfdi40() {
        let p = RequestParameters::from_xml(&asset("cfdi40-real.xml")).unwrap();
        let servicio = AsyncWebService::new(Config::default()).unwrap();
        let r = ejecutar(servicio.consultar(&p)).unwrap();
        println!("{r:#?}");
        assert!(r.is_satisfactorio());
    }
}
