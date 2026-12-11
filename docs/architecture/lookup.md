# Consulta sobre la selección

> **Estado:** Implementado. La instalación de diccionarios locales está retirada.

El registro de `lookup/mod.rs` conserva la consulta aislada por proveedor. La enciclopedia de Wikipedia y el
traductor configurado en `lookup/online.rs` pasan por `net.rs`, con consentimiento por anfitrión y propósito
`lookup`; el modo sin red impide las peticiones. El resultado incluye procedencia y atribución. Esta versión
no incorpora un proveedor de Wiktionary.

## Diccionarios descargables

No hay un catálogo verificado de paquetes offline que cumpla simultáneamente la licencia permisiva requerida,
la procedencia autoritativa, la descarga directa y el formato que aceptaba el instalador. Por ello se retiran el
lector StarDict, su almacén, los comandos de instalación y la sección de Ajustes. No se descargan ni se
redistribuyen paquetes GPL o CC BY-SA como si fueran Apache-2.0.

La revisión de fuentes distingue la licencia del programa de la licencia de los datos:

| Fuente primaria revisada | Resultado |
|---|---|
| [FreeDict: licencias](https://freedict.org/documentation/) y [descargas](https://freedict.org/downloads/index.html) | Ofrece descargas y metadatos; cada obra tiene licencia propia y la mayoría son GPL. No se aprueba el catálogo completo |
| [WikDict: descargas](https://www.wikdict.com/page/download) | Paquetes derivados de Wiktionary bajo CC BY-SA; quedan fuera del criterio de distribución solicitado |
| [Princeton WordNet: licencia](https://wordnet.princeton.edu/license-and-commercial-use) | Datos permisivos con avisos obligatorios. Su existencia no equivale a disponer de un catálogo StarDict autoritativo verificado para esta aplicación |

No se afirma que no existan datos lexicográficos permisivos. Incorporar una fuente futura exige verificar los
archivos concretos, su formato, licencia, atribución, revisión fija y huellas antes de ofrecer su descarga.
La consulta a contenido en línea no cambia la licencia de ese contenido ni lo incorpora al instalador.

## Datos conservados

`vocabulary`, sus comandos de consulta, exportación y repaso, y los endpoints del
[Protocolo 1 móvil](mobile-contract.md) permanecen disponibles. Retirar proveedores no borra palabras,
definiciones, anotaciones, notas, sesiones ni progreso ya guardados. Las carpetas antiguas de diccionarios no se
borran del dispositivo automáticamente.

El estado que recibe el mando móvil mantiene el campo `fondoSonoro`, siempre en falso, para que los teléfonos ya
emparejados sigan leyendo el mismo formato; no existe comando para alternarlo.
