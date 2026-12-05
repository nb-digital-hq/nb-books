# Autorización (Authorization)

> **Estado:** Implementado. Capacidades del webview en `src-tauri/capabilities/default.json`; permisos de
> salida de red en `src-tauri/src/net.rs`.

Este documento cubre **qué puede hacer** cada parte del sistema. NB Books tiene dos sujetos de autorización, y
confundirlos es una fuente clásica de vulnerabilidades:

1. El **webview** frente al núcleo Rust.
2. La **salida de red** frente al consentimiento explícito.

---

## 1. Webview frente al núcleo (Tauri Capabilities)

Tauri v2 modela esto con *capabilities*: un webview que no coincide con ninguna capability no tiene acceso alguno
a la capa IPC.

Reglas del proyecto:

* Cada ventana recibe **solo** las capabilities que necesita. Una ventana de lectura no necesita permisos de
  diálogo de archivos.
* El contenido de terceros (previsualización de EPUB) vive en ventanas o webviews con
  capability propia y mínima.
* Todo comando nuevo debe justificar en el PR por qué debe ser alcanzable desde el frontend.
* El frontend nunca es fuente de verdad sobre permisos: Rust revalida en cada comando.

### Lo que la ventana principal tiene concedido

`src-tauri/capabilities/default.json`: `core:default`, **`core:window:allow-set-fullscreen`** y
**`dialog:allow-open`**. La lectura inmersiva tiene dos niveles y el segundo es la pantalla completa **del sistema**: la concede
el sistema operativo, no la aplicación. Simularla ocultando la carcasa y llamándola pantalla completa sería
exactamente lo que ADR-012 llama disimular en lugar de declarar.

El **diálogo nativo** es la vía por la que una ruta del disco entra al proyecto **con consentimiento por
construcción**: la devuelve el sistema operativo después de que el usuario señale una carpeta en su propio
escritorio, así que no es una ruta que el webview se invente. El runtime la canonicaliza igual, porque una ruta
que llega por el puente no deja de venir del webview por haber salido antes de un diálogo. Escribir la ruta a
mano sigue existiendo, y no es un apaño: es la vía de teclado, y una acción exclusiva del ratón está prohibida.

El **protocolo de assets** está habilitado, con el alcance acotado en `tauri.conf.json`
a los directorios de caché de la aplicación. Sirve las páginas ya rendidas de PDF y de cómic, que es lo que evita
codificarlas en base64 para pasarlas por el canal JSON, prohibido por [data-flows.md](../data-flows.md).
**Ningún archivo de la biblioteca del usuario es alcanzable por esa vía**: lo que se sirve son artefactos que
produjo el runtime, no lo que el usuario importó.

### Superficie IPC

El conjunto de comandos expuesto se documenta en [api/services.md](../api/services.md). Todo comando que
reciba una ruta del sistema de archivos debe:

1. Resolverla canónicamente.
2. Verificar que está dentro de un directorio permitido (raíz de biblioteca administrada, o una ruta
   explícitamente autorizada por el usuario mediante diálogo nativo).
3. Rechazar enlaces simbólicos que escapen de ese ámbito.

---


## 2. Consentimiento de red

Cada anfitrión y propósito vigente se autoriza explícitamente en `net.rs`. El modo sin red se comprueba antes
de abrir conexiones. Las autorizaciones históricas de subsistemas retirados permanecen inertes en SQLite y no
se presentan como permisos activos. El registro conserva los intentos anteriores con una etiqueta histórica.

## 3. Datos del usuario frente a terceros

Ningún tercero, institución incluida, recibe anotaciones, notas, progreso ni la biblioteca personal: la aplicación
no tiene ningún canal que los envíe. Lo único que sale del equipo es lo que la persona autoriza por anfitrión y
propósito, descrito en [privacy.md](../../audit/privacy.md).
