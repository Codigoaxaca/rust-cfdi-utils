# Respuestas SOAP del servicio de consulta de CFDI

Capturadas del servicio productivo del SAT (diciembre de 2026) con datos de CFDI de
prueba públicos:

- `vigente-cancelable-con-aceptacion.xml`
- `cancelado.xml`
- `no-encontrado-601.xml`
- `no-encontrado-601-sin-efos.xml`
- `fault-accion-no-soportada.xml` (HTTP 500, provocado con un `SOAPAction` incorrecto)

Construidas a mano con la misma estructura, para cubrir otros estados:

- `vigente-en-proceso.xml`
- `vigente-estatus-nil.xml`
- `cancelado-con-aceptacion-efos.xml`
- `no-encontrado-602.xml`
