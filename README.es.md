# NB Books

<p align="center">
  <img src="docs/assets/branding/NB_Books.svg" alt="NB Books" width="112" height="112">
</p>

<p align="center">
  <strong>Lee, organiza y estudia toda tu biblioteca. En tu equipo, y en ningún otro sitio.</strong>
</p>

<p align="center">
  <a href="LICENSE"><img alt="Licencia: Apache 2.0" src="https://img.shields.io/badge/licencia-Apache%202.0-blue.svg"></a>
  <img alt="Versión 1.1" src="https://img.shields.io/badge/versi%C3%B3n-1.1-informational.svg">
  <img alt="Plataformas: Linux, Windows, macOS" src="https://img.shields.io/badge/plataformas-Linux%20%7C%20Windows%20%7C%20macOS-lightgrey.svg">
  <img alt="Rust y Tauri 2" src="https://img.shields.io/badge/Rust%20%2B%20Tauri%202-runtime-orange.svg">
  <img alt="Svelte 5" src="https://img.shields.io/badge/Svelte%205-interfaz-ff3e00.svg">
  <img alt="Sin telemetría" src="https://img.shields.io/badge/telemetr%C3%ADa-ninguna-success.svg">
</p>

<p align="center">
  <a href="README.md">English</a> · <strong>Español</strong>
</p>

---

## TL;DR

NB Books es una aplicación de escritorio libre y gratuita que reúne lo que normalmente está repartido entre un
gestor de biblioteca, un lector de EPUB, un lector de PDF, una enciclopedia, un traductor y una aplicación de notas.
Maneja bibliotecas de **cientos de miles de documentos** sin congelarse, deja cada archivo donde lo pusiste,
funciona **sin conexión**, no pide **ninguna cuenta** y no envía **nada** a ninguna parte salvo que autorices de
forma expresa un servidor concreto para un propósito concreto. Forma parte de la suite comunitaria de NB Digital,
bajo licencia Apache 2.0.

## Por qué NB Books

Leer y estudiar en digital suele obligar a alternar cinco herramientas que no se hablan entre sí, una cuenta en la
nube que retiene tus notas y un gestor que copia tus archivos a sus propias carpetas. NB Books elimina la fricción
entre esas herramientas en lugar de competir con cada una función por función:

* **Tus archivos se quedan donde están.** Las carpetas se referencian, no se copian. Nada se duplica, renombra ni
  mueve.
* **Tus notas son tuyas.** Resaltados y anotaciones se anclan al texto, sobreviven a reimportaciones y a nuevas
  ediciones, y se exportan a formatos abiertos.
* **Pensada para bibliotecas grandes.** Ordenar, filtrar y buscar ocurren en SQLite, los resultados siempre están
  acotados y lo derivado (índice, portadas) tiene un tope proporcional al tamaño de la biblioteca.

## Funcionalidades

| Área | Qué ofrece |
|---|---|
| **Lectura** | EPUB, PDF y cómics (CBZ) en un mismo lector; modos paginado y continuo; vista dividida; modo inmersivo; tipografía por libro; índice y "dónde estoy" para lectores de pantalla |
| **Biblioteca** | Carpetas referenciadas, identidad por contenido (un archivo movido o renombrado sigue siendo la misma obra), duplicados, estanterías, colecciones, series, materias y etiquetas; cada autor tiene su página con sus series, colecciones y libros; un librero con tus libros de lomo en baldas de madera |
| **Metadatos** | Metadatos internos de EPUB, importación de bibliotecas de Calibre, consulta opcional de portadas y metadatos en línea (con consentimiento) |
| **Anotaciones** | Resaltados, subrayados, trazos, marcadores y notas, anclados con localizadores independientes de la paginación; exportación de anotaciones |
| **Estudio** | Hoy, con las tarjetas que tocan y un repaso que se lleva con el teclado; retos hechos con lo que has marcado, sin IA; tarjetas propias, notas enlazadas con retroenlaces, tableros de notas, vocabulario de lo que consultas y repaso espaciado |
| **Quién es quién** | Los nombres que se repiten en un libro, dónde sale cada uno y con quién comparte pasajes, solo hasta donde has leído y sin IA |
| **Tu lectura** | Tu historial del mes, a qué horas lees, los libros y autores con más tiempo y tu año en libros, que puedes guardar como imagen |
| **Búsqueda** | Texto completo en toda la biblioteca y dentro de un documento; búsqueda semántica opcional con un modelo local |
| **Consulta** | Enciclopedia y traducción en línea cuando lo autorizas |
| **Lectura en voz alta** | Diecisiete locutores naturales en español, inglés y portugués que funcionan en tu equipo, las voces del sistema, Kokoro o tu propio servicio; la frase que suena se ilumina; cada voz se puede oír antes de descargarla |
| **Narrador en pantalla** | Un personaje en pixel art que te lee, al lado del libro, a pantalla completa o en una esquina con el texto rodeándolo; ocho personajes, seis salas y cinco asientos |
| **Audiolibros** | Prepara un capítulo o un libro entero y escúchalo con el texto siguiendo a la voz, capítulos, velocidad y temporizador de sueño, mientras exploras o estudias |
| **IA local (opcional)** | Modelos de embeddings y generativos que corren en tu CPU, descargados solo si los pides; proveedores externos solo si los configuras |
| **Interfaz** | Material 3 en tres lenguajes de diseño (Tonal, Suave y Nítido) y los 100 temas de la suite, claros, oscuros y de papel; español, inglés y portugués; navegación completa por teclado |
| **Teléfono** | App acompañante opcional, NB Books Mobile: eliges qué libros y audiolibros llegan al teléfono, los lees, escuchas y anotas allí y todo se sincroniza por tu red local; el teléfono también puede ser el mando del lector |
| **Portabilidad** | Exportación e importación del estado completo de la biblioteca; copias automáticas configurables (integrables con NB Hub); paquete de diagnóstico redactado por diseño |

## Garantías de privacidad

NB Books sigue un modelo **local-first**, y estas garantías las hacen cumplir el código y comprobaciones
automáticas, no las promesas. La declaración completa está en [PRIVACY.md](PRIVACY.md) (en inglés) y en
[docs/audit/privacy.md](docs/audit/privacy.md).

* **Cero telemetría.** Sin analítica, sin informes de fallos, sin seguimiento de uso. Los registros se quedan en tu
  disco y están redactados: nunca contienen rutas, títulos, autores ni texto de tus documentos.
* **Una sola puerta de red.** Toda conexión saliente pasa por un único módulo que comprueba el modo sin red y un
  consentimiento por servidor y propósito; sin consentimiento no sale nada. Cualquier cliente de red fuera de ese módulo hace fallar la
  verificación.
* **Sin cuenta ni muros de pago.** Todas las funciones funcionan sin iniciar sesión.
* **Tus secretos en tu llavero.** Las claves de servicios opcionales se guardan en el llavero del sistema operativo.

## Arquitectura resumida

```mermaid
flowchart LR
  UI["Interfaz<br/>SvelteKit 3 + Svelte 5<br/>Material 3"] -- "IPC tipado<br/>(tipos generados)" --> RT["Runtime<br/>Rust + Tauri 2"]
  RT --> DB[("SQLite (WAL)<br/>catálogo, anotaciones,<br/>índice de texto")]
  RT --> FS["Tus carpetas<br/>(referenciadas, solo lectura)"]
  RT --> AI["Modelos locales<br/>embeddings, generación, voz"]
  RT --> NET{{"net.rs<br/>única puerta de red"}}
  NET -. "solo con consentimiento expreso" .-> WEB(("Internet"))
```

Más detalle en [docs/architecture](docs/architecture/README.md).

## Capturas y vídeo

[![Un recorrido breve por NB Books](docs/assets/screenshots/es/demo-poster.webp)](docs/assets/video/nb-books-demo-es.mp4)

*Un recorrido breve, grabado en la propia aplicación a 60 fps ([MP4](docs/assets/video/nb-books-demo-es.mp4)).*

| Inicio | Biblioteca | Librero |
|---|---|---|
| ![Inicio: el libro en curso, tu lectura y qué seguir leyendo](docs/assets/screenshots/es/inicio.webp) | ![Biblioteca: portadas en cuadrícula, filtros y la ficha de un libro](docs/assets/screenshots/es/biblioteca.webp) | ![Librero: los libros de lomo en baldas de madera](docs/assets/screenshots/es/librero.webp) |

| Lector | Narrador en pantalla | Audiolibros |
|---|---|---|
| ![Lector: el índice y el mapa del libro junto al texto](docs/assets/screenshots/es/lector.webp) | ![Un personaje lee el libro desde una esquina, con el texto rodeándolo](docs/assets/screenshots/es/narrador.webp) | ![Un audiolibro sonando: el narrador y el texto siguiendo a la voz](docs/assets/screenshots/es/audiolibros.webp) |

| Quién es quién | Estudio | Tu año |
|---|---|---|
| ![Quién es quién: los personajes del libro y con quién comparten pasajes](docs/assets/screenshots/es/quien-es-quien.webp) | ![Estudio: las tarjetas de hoy, los retos y tu avance](docs/assets/screenshots/es/estudio.webp) | ![Tu año en libros: cada día que leíste, en un calendario](docs/assets/screenshots/es/tu-anio.webp) |

| Vista dividida | Búsqueda en el texto | Cómics y PDF |
|---|---|---|
| ![Dos libros a la vez](docs/assets/screenshots/es/vista-dividida.webp) | ![Buscar dentro de todos los libros, sin conexión](docs/assets/screenshots/es/busqueda.webp) | ![Un cómic abierto en el lector](docs/assets/screenshots/es/comics.webp) |

| Lectura inmersiva | Temas | Voces |
|---|---|---|
| ![Solo el texto, sin la interfaz](docs/assets/screenshots/es/inmersiva.webp) | ![Apariencia: lenguajes de diseño y temas](docs/assets/screenshots/es/temas.webp) | ![Ajustes: locutores que puedes oír antes de elegirlos](docs/assets/screenshots/es/ajustes.webp) |

| Tu lectura |
|---|
| ![Tu lectura: el perfil local y la actividad lectora](docs/assets/screenshots/es/tu-lectura.webp) |

La biblioteca de estas imágenes son obras de dominio público en las ediciones de Project Gutenberg y *Starlight
Harbor*, un cómic dibujado para esta demostración. El perfil es ficticio.

## Instalación rápida

Descarga el paquete de tu distribución desde la página de publicaciones y compruébalo contra `SHA256SUMS` y su
firma Ed25519 `SHA256SUMS.sig` (ver [publicaciones](docs/developer/deployment/releases.md)).

| Distribución | Paquete |
|---|---|
| Debian, Ubuntu y derivadas | `.deb` |
| Fedora, openSUSE y derivadas | `.rpm` |
| Arch y cualquier otra distribución | `.tar.gz` (usa el WebKitGTK del sistema) |
| Portátil, sin instalación | AppImage |

Hace falta Ubuntu 22.04, Debian 12, Linux Mint 21 o una distribución igual de reciente (glibc 2.35).

Linux es la plataforma verificada. Windows (`-setup.exe` o `.msi`; `-avx2` para procesadores con AVX2, `-cuda` para
tarjetas NVIDIA) y macOS en Apple Silicon (`.dmg`; `-metal` para aceleración por GPU) se publican **sin probar en
equipo real**. No llevan firma de Apple ni de Microsoft: macOS pide autorizar la aplicación la primera vez y Windows
muestra el aviso de SmartScreen. Los informes desde esas plataformas son bienvenidos.

Para compilar desde el código fuente:

```bash
just setup      # o: pnpm install && pnpm exec playwright install chromium && pnpm pdfium
just dev        # ejecutar en modo desarrollo
just package-linux
```

Requisitos y detalles: [entorno de desarrollo](docs/developer/setup.md) y
[distribución en Linux](docs/developer/deployment/linux.md).

## Documentación

| Si quieres... | Lee |
|---|---|
| Usar la aplicación | [Guía de usuario](docs/user/README.md) |
| Evaluarla para una institución | [Institución](docs/institution/README.md) |
| Entender cómo está construida | [Arquitectura](docs/architecture/README.md) |
| Saber por qué está construida así | [ADR](docs/adr/README.md) |
| Contribuir | [CONTRIBUTING.md](CONTRIBUTING.md) y [guía de desarrollo](docs/developer/README.md) |
| Trabajar en ella con un agente de IA | [AGENTS.md](AGENTS.md) |

## Contribuir, seguridad y conducta

Las contribuciones son bienvenidas bajo el Developer Certificate of Origin (`git commit -s`); ver
[CONTRIBUTING.md](CONTRIBUTING.md). Las vulnerabilidades se reportan en privado según [SECURITY.md](SECURITY.md).
La participación se rige por el [Código de conducta](CODE_OF_CONDUCT.md).

## Licencia y marcas

Apache License 2.0; ver [LICENSE](LICENSE) y [NOTICE](NOTICE). Los nombres "NB", "NB Digital" y "NB Books" y sus
logotipos no se licencian bajo Apache 2.0; ver [TRADEMARKS.md](TRADEMARKS.md). Para citar el proyecto, usa
[CITATION.cff](CITATION.cff).
