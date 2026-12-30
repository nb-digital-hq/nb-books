# Arquitectura

> **Estado:** Implementado. Cada documento enlazado declara su propio estado en sus primeras líneas, según la
> [convención general](../README.md).

NB Books es una aplicación de escritorio **local-first**: un runtime en Rust sobre Tauri 2 que contiene toda la
lógica y los datos, y una interfaz SvelteKit 3 / Svelte 5 servida como sitio estático dentro de un webview
(WebKitGTK en Linux). La interfaz no tiene estado propio que importe: todo lo que el usuario posee vive en una
base SQLite local y en sus propias carpetas.

## 1. Contexto (C4, nivel 1)

```mermaid
flowchart TB
  persona(["Persona que lee y estudia"])
  app["NB Books<br/>aplicación de escritorio"]
  carpetas[("Carpetas del usuario<br/>EPUB, PDF, CBZ, Calibre")]
  llavero["Llavero del sistema<br/>Secret Service"]
  voz["Speech Dispatcher<br/>voces del sistema"]
  externos["Servicios externos opcionales<br/>metadatos, enciclopedia,<br/>traducción, proveedores de IA,<br/>descarga de modelos y voces"]
  persona -- "lee, anota, busca, estudia" --> app
  app -- "lee sin modificar" --> carpetas
  app -- "guarda secretos" --> llavero
  app -- "sintetiza" --> voz
  app -. "solo con consentimiento por anfitrión y propósito" .-> externos
```

## 2. Contenedores (C4, nivel 2)

```mermaid
flowchart LR
  subgraph Proceso["Proceso de NB Books"]
    direction LR
    ui["Interfaz<br/>SvelteKit 3 + Svelte 5<br/>Material 3 (m3-svelte)"]
    puente["Puente IPC<br/>comandos async + eventos<br/>tipos generados con ts-rs"]
    rt["Runtime Rust<br/>servicios por módulo<br/>bus de eventos"]
    ia["Inferencia local<br/>Candle: embeddings y generación<br/>Kokoro: voz neuronal"]
    ui <--> puente <--> rt
    rt --> ia
  end
  db[("SQLite en WAL<br/>nb-books.sqlite<br/>FTS5 + vectores")]
  cache[("Caché<br/>portadas, páginas PDF,<br/>audio preparado")]
  red{{"net.rs<br/>única salida de red"}}
  rt --> db
  rt --> cache
  rt --> red
```

| Contenedor | Tecnología | Responsabilidad |
|---|---|---|
| Interfaz | SvelteKit 3, Svelte 5, adaptador estático, `m3-svelte` | Presentación, navegación por teclado, i18n. Invoca el runtime solo a través de `src/lib/core/ipc` |
| Puente IPC | Tauri 2 `invoke` y eventos | Frontera de seguridad. Todos los comandos son asíncronos, devuelven códigos de error canónicos y colecciones acotadas |
| Runtime | Rust, `rusqlite`, `ureq` (solo dentro de `net.rs`) | Biblioteca, lectura, anotaciones, búsqueda, notas, IA, voz, red y portabilidad |
| Inferencia local | Candle (Rust puro), modelos del catálogo revisado | Embeddings para búsqueda semántica, generación para funciones de estudio, voz neuronal |
| Base de datos | SQLite en modo WAL, transacciones `BEGIN IMMEDIATE` | Catálogo, anotaciones, progreso, notas, índice de texto completo y vectores |

## 3. Esquema de datos (núcleo)

El esquema completo lo definen las migraciones embebidas en `src-tauri/migrations/` y su cara tipada es
`src-tauri/src/db/catalog.rs`. El diagrama muestra el núcleo bibliográfico y de lectura; ver
[storage](storage.md), [metadata-model](metadata-model.md) y [migrations](migrations.md).

```mermaid
erDiagram
  works ||--o{ editions : "tiene"
  editions ||--o{ files : "se materializa en"
  library_roots ||--o{ files : "ubica (ruta relativa)"
  editions ||--o{ edition_contributors : ""
  contributors ||--o{ edition_contributors : ""
  editions ||--o{ edition_subjects : ""
  subjects ||--o{ edition_subjects : ""
  editions ||--o{ edition_identifiers : ""
  editions ||--o{ annotations : "se anota"
  editions ||--o{ progress : "se lee"
  editions ||--o{ reading_sessions : ""
  collections ||--o{ collection_items : ""
  editions ||--o{ collection_items : ""
  notes ||--o{ note_links : "enlaza"
  notes ||--o{ note_annotation_links : ""
  annotations ||--o{ note_annotation_links : ""
  note_boards ||--o{ note_board_columns : ""
  note_board_columns ||--o{ note_board_cards : ""
  editions ||--o{ text_chunks : "se fragmenta"
  text_chunks ||--o| chunk_vectors : "se vectoriza"
  files {
    text id PK
    text edition_id FK
    text path "relativa a su raíz"
    text content_hash "identidad por contenido"
    text storage_mode "managed | referenced"
  }
  annotations {
    text id PK
    text edition_id FK
    text kind
    text target "Locator JSON, nunca un entero"
  }
  progress {
    text edition_id FK
    text locator "Locator JSON"
  }
```

Tablas de soporte: `settings`, `network_consents` y `network_log` (puerta de red),
`metadata_provenance` y `metadata_suggestions`, `import_runs`, `import_duplicates` e `import_rejections`,
`documents_fts` y `catalog_fts` (FTS5), `search_status` e `index_probes`, `vocabulary`, `study_cards`,
`concepts`, `ai_reports` y `ai_sends`, `audio_sections`, `audio_marks`, `audio_lines`,
`audio_chapters` y `audio_listening`, `ajustes_de_nombres`,
`vector_excluded_editions` y `vector_excluded_collections`, `shelf_counts` y `app_metadata`.

## 3.1 NB Hub en segundo plano

Mientras NB Books está abierta, `vigia_hub` mantiene NB Hub en marcha sin ventana, como un lanzador: si Hub está
instalado y no corre, lo arranca con `--segundo-plano`, y si se cierra a la fuerza lo vuelve a arrancar. Solo respeta
el cierre hecho desde «Salir de NB Hub» y espera mientras Hub se actualiza. Sin Hub instalado no hace nada: NB Books
funciona completa por su cuenta. El acuerdo entre ambos (carpeta compartida, cerrojo y marcas) está descrito en el
contrato de residencia de NB Hub.

## 4. Documentos

### Fundamentos

| Documento | Contenido |
|---|---|
| [Constitución](constitution.md) | Las reglas absolutas del producto |
| [Glosario](glossary.md) | Vocabulario común del dominio |
| [Modelo de documento](document-model.md) | Obra, edición, archivo y documento |
| [System overview](system-overview.md) | Runtime, interfaz y arquitectura orientada a servicios |
| [Component model](component-model.md) | Contratos, capacidades y máquina de estados de salud |
| [Event bus](event-bus.md) | Publicación y suscripción interna |
| [Data flows](data-flows.md) | Recorridos completos de los datos |

### Contratos

| Documento | Contenido |
|---|---|
| [IPC contracts](ipc-contracts.md) | Reglas del puente: asincronía, errores, colecciones acotadas |
| [Reader contracts](reader-contracts.md) | Locator y abstracción de formatos |
| [Versioning](versioning.md) | Contratos versionados y su compatibilidad |
| [Mobile contract](mobile-contract.md) | Lo que el servidor local ofrece a NB Books Mobile: emparejamiento, manifiesto, subida y Leer en el PC |
| [Ecosistema NB Hub](hub-suite.md) | Tablero, Spotlight NB, Agenda, copias `.nbbackup`, modelos compartidos y funciones con otras apps |
| [API](api/README.md) | Eventos, servicios, esquemas, formato de exportación |

### Datos

| Documento | Contenido |
|---|---|
| [Storage](storage.md) | SQLite, raíces de biblioteca, bibliotecas referenciadas y administradas, Calibre |
| [Metadata model](metadata-model.md) | Modelo bibliográfico, procedencia e interoperabilidad |
| [Migrations](migrations.md) | Evolución del esquema sin pérdida de datos |
| [Search](search.md) | Búsqueda léxica, alcances, cotas y presupuesto del índice |

### Interfaz

| Documento | Contenido |
|---|---|
| [UI components](ui-components.md) | Carcasa, vistas, modos de lectura |
| [State management](state-management.md) | Clasificación del estado y fuente de verdad |
| [Accessibility](accessibility.md) | Accesibilidad en un webview |
| [i18n](i18n.md) | Internacionalización y localización |

### Capacidades

| Documento | Contenido |
|---|---|
| [AI](ai/README.md) | Filosofía, modelos locales, embeddings, prompts, evaluación y privacidad de la IA |
| [Voice services](voice-services.md) | Voces del sistema, voz neuronal y audio preparado |
| [Security](security/README.md) | Autenticación de servicios, autorización y cifrado |

### Restricciones transversales

| Documento | Contenido |
|---|---|
| [Performance budgets](performance-budgets.md) | Límites de rendimiento y almacenamiento derivado |
| [Optimization catalog](optimization-catalog.md) | Qué está optimizado y medido |
| [Dependency policy](dependency-policy.md) | Criterios de aprobación de dependencias y licencias |

Las tablas históricas `catalogs` y `extension_withdrawals` se conservan inertes. Las migraciones publicadas
no se reescriben; ver [ADR-017](../adr/017-desktop-structural-pruning.md) y [consulta](lookup.md).
