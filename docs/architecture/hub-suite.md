# Integración con el ecosistema NB Hub

> **Estado:** Implementado. Contrato de NB Hub `integracion-suite.md` versión `1.1`. Módulo: `src-tauri/src/suite/`.
> Interfaz: Ajustes → NB Hub (`src/lib/ui/hub/SuiteHub.svelte`).

NB Books se engancha a los módulos compartidos de NB Hub a través de la fachada `nb-suite`, compilada desde el
árbol hermano de NB Hub. Cada módulo se puede quitar en compilación y NB Books sigue funcionando igual sin NB Hub
instalado: todo lo de esta página es local y nada sale del equipo.

## Módulos y features

| Feature de NB Books | Módulo de NB Hub | Qué hace | De fábrica |
|---|---|---|---|
| (siempre) | buzón del tablero, Spotlight NB y Agenda | Instantánea `nb.books.json`, órdenes, búsqueda de la suite y repasos en la agenda | Sí |
| `suite-copias` | `nb-backup` | Copias automáticas cifradas `.nbbackup` con la Llave Soberana | Sí |
| `suite-hub` | `nb_suite::acceso` | Acceso al host de NB Hub: `reading.sync` por NB Mesh y clave de copias por app | Sí |
| `suite-modelos` | `nb-models` | Ruta única de modelos de la suite y recomendador por hardware | Sí |

`cargo build --no-default-features` quita copias y modelos. Lo que pide un módulo ausente responde
`COMPONENT_UNAVAILABLE` y la interfaz lo dice en vez de fallar. NB Books no aloja un nodo de NB Mesh: el vínculo
de dispositivos es de NB Hub (un único QR para toda la suite).

Las bibliotecas compartidas (`nb-protocol`, `nb-capability`, `nb-suite` y sus dependencias `nb-backup`,
`nb-models`, `nb-mesh`, `nb-continuity`, `nb-distribution`) están vendorizadas en `vendor/nb-shared` con el perfil
`completo` de `scripts/shared-export.mjs` de NB Hub (1.1.0): el repositorio compila aislado, sin rutas a NB Hub.
Se regeneran con `node <NB_Hub>/scripts/shared-export.mjs --output vendor/nb-shared` y se comprueban con
`--check`.

## Tablero

Cada dos segundos se calcula la instantánea y se publica solo si cambió (como máximo una vez por segundo, escritura
atómica). Se apaga en Ajustes → NB Hub (`suite_board`, encendido de fábrica); apagado, se retiran los archivos.

| Campo de `datos` | Origen |
|---|---|
| `libro`, `autor`, `progreso` | El progreso guardado más reciente (`progress`) |
| `paginasHoy` | Diferencia de `locations.position` de las sesiones cerradas hoy |
| `minutosHoy`, `rachaDias`, `enCurso` | `home::lectura` |
| `repasosPendientes` | Tarjetas de estudio vencidas |
| `copia` | `{ultima, frecuencia}` de las copias automáticas |
| `agenda` | Un evento de día completo por día con repasos en los próximos siete días |

Acciones anunciadas: `abrir` (argumento opcional `{ruta}`) y `buscar` (`{texto}`). Las órdenes se toman cada 500 ms;
cualquier otra se descarta. Spotlight se atiende en el mismo sondeo (250 ms): títulos y autores primero (0,9 y 0,7)
y luego pasajes del índice de texto completo (0,5). Las rutas internas (el `accion` de Spotlight, con el prefijo obligatorio `nb-books://` de `spotlight::prefijo_accion`) son `nb-books://libro/<id>` (se sigue aceptando `nb-books://archivo/<id>`) y
`nb-books://pasaje/<id>/<locator en hexadecimal>`; la interfaz las valida antes de abrir.

## Copias cifradas

Con la Llave Soberana cargada, la copia automática se escribe primero en la caché propia como exportación portable,
se cifra con `nb_backup::automatico::ejecutar` (`nb.books-AAAAMMDDTHHMMSSZ.nbbackup`, se conservan 3) y se borra
el temporal. Sin llave sigue el formato `.nbbooks`. La frase se escribe una vez en Ajustes; puede guardarse en el
llavero del sistema bajo una cuenta propia de NB Books (nunca en la base ni en registros).

Vía preferida sin frase: la clave derivada por app que NB Hub entrega con `backup_app_key {app: "nb.books"}` por el
canal local de apps (permiso `BackupAppKey {app}`; `suite/copias.rs`, `pedir_a_hub`). Se custodia con
`ClaveApp::guardar` (servicio `NB Backup App v1`, cuenta `nb.books`) y se carga sola al arrancar aunque NB Hub no
esté. `backup_key_unavailable` deja todo igual y se reintenta. Cifrar usa la clave de app si existe y si no la
frase; descifrar prueba las dos. Olvidar retira ambas custodias. Restaurar descifra,
comprueba que la copia es de `nb.books` y la importa sobre una biblioteca vacía.

## Modelos compartidos

Los modelos viven en `<ruta compartida>/nb.books`. Los instalados en la carpeta anterior se mueven una vez sin
sobrescribir; si no se puede, se sigue usando la anterior. Ajustes muestra la ruta, el hardware y el veredicto del
recomendador para los perfiles que usa NB Books.

## Funciones con otras apps

Todas apagadas de fábrica; solo se activan si la otra app está presente: su archivo de presencia
`nb-digital/apps/<app>.json` (esquema 1, ADR-017 de NB Capital) con un `ejecutable` que existe, o su instantánea
en el tablero.

### Presencia de NB Books

Al arrancar, NB Books reescribe de forma atómica `nb-digital/apps/nb.books.json`:
`{esquema: 1, app: "nb.books", version, ejecutable (ruta absoluta del binario), actualizado}`. Así las demás
apps saben que está instalada aunque el tablero esté apagado.
Preferencias en `puentes-suite.json` de la carpeta de configuración. Archivos en `nb-digital/puentes/nb.books/`.

| Función | Vía | Lo que debe hacer la otra app |
|---|---|---|
| Meta de lectura en NB SelfCare | `lectura-v1.json` (`minutosHoy`, `paginasHoy`, `rachaDias`, `metaMinutos`, `cumplida`) | Leerlo y marcar el hábito «Leer» del día |
| Compras de libros en NB Capital | `compras-v1.json` (`version: 1`, `app: nb.books`, `categoria: libros`, `compras[{titulo, importe, decimales, moneda, fecha}]`; ver formato abajo) | Importarlas como gasto sin duplicar (clave: título + fecha + importe) |
| Lecturas de salud de NB SelfCare | Lee `nb-digital/puentes/nb.selfcare/lecturas-v1.json` (esquema 1, `propietario: nb.selfcare`, `temas[{clave, nombre}]`, máx. 64 KiB, 16 temas) y propone hasta 5 libros por tema buscando palabras ES/EN/PT de cada clave (`habitos`, `nutricion`, `ayuno`, `sueno`, `prevencion`, `ejercicio`) en título y materias; abrir lleva al libro (comando `suite_abrir_ruta`) | Publicar el archivo (ya lo hace con su puente `LecturasBooks`) |
| Música de lectura con NB Sound | Orden `alternar` al buzón de `nb.sound` | Anunciar `alternar` en su instantánea (ya está en el contrato) |
| Repasos en la Agenda de NB Hub | `datos.agenda` | Nada: NB Hub ya los reúne |
| Documentos a NB Vault | — | NB Vault aún no existe; la función aparece deshabilitada |

### Formato de `compras-v1.json`

```json
{ "version": 1, "app": "nb.books", "categoria": "libros",
  "compras": [{ "titulo": "…", "importe": 4500000, "decimales": 2, "moneda": "COP", "fecha": 1797900000 }] }
```

- `importe`: entero en la unidad menor; el valor real es `importe / 10^decimales` (arriba, 45 000 COP).
- `decimales`: los de ISO 4217 tabla A.1 para `moneda` (0: JPY, CLP, KRW…; 3: KWD, BHD…; 4: CLF, UYW; 2 el resto).
  `COP` va con 2 aunque en la práctica se escriba sin decimales. NB Capital debe convertir con este campo y no
  suponer céntimos.
- `moneda`: código ISO 4217 en mayúsculas; `fecha`: segundos UNIX.
- Clave para no duplicar: `titulo` + `fecha` + `importe`.

## Sincronización de lectura por NB Mesh

El formato de `nb.books/reading.sync` está fijado en `suite/lectura_sync.rs` y en NB Books Mobile
(`lib/features/suite/lectura_sync.dart`) con el mismo vector de prueba: `posicion {obra, locator, progreso,
actualizado}` y `solicitud {obras}`, máximo 48 KiB, gana la posición más reciente.

Transporte (`suite/mesh.rs`): por el canal local de apps de NB Hub con el permiso `MeshData {app: "nb.books"}`.
`enviar` usa `mesh_send {peer_id, scope: nb.books/reading.sync, body}` y traduce `mesh_sent`, `mesh_failure
{code}` (p. ej. `MESH_SCOPE_UNAVAILABLE`) y `mesh_unavailable`; `recibir` usa `mesh_receive {app: "nb.books", max:
64}` y descarta lo que no sea del ámbito exacto o no valide. Al otro lado, NB Books Mobile recibe por NB Hub Mobile
con el mismo formato. El teléfono sigue pudiendo sincronizar también por su emparejamiento propio ([contrato móvil](mobile-contract.md)).

### Uso real con NB Hub (`suite-hub`)

NB Hub deja en el llavero la concesión mínima de NB Books (servicio `NB Hub App Access v1`, cuenta `nb.books`:
`Ping`, `MeshData {nb.books}`, `BackupAppKey {nb.books}`) y la renueva mientras dure el vínculo. El hilo de
`suite/hub.rs` abre cada 30 s una sesión con `nb_suite::acceso::conectar("nb.books")` y:

1. si aún no hay clave de copias de app, la pide (`copias::pedir_a_hub`) y la custodia;
2. retira la bandeja (`mesh::recibir`): aplica las posiciones que ganan (`mesh::aplicar`, guarda la fecha remota
   para que el eco no vuelva a ganar), contesta las `solicitud` con `mesh::de_obras` y recuerda hasta 16 pares;
3. envía a esos pares las posiciones cambiadas desde la vuelta anterior (`mesh::cambiadas_desde`, máx. 64).

La obra es el SHA-256 del archivo (`files.content_hash` sin el prefijo `sha256:`). Sin vínculo
(`HUB_ACCESS_MISSING`) o con el host apagado (`HUB_ACCESS_UNAVAILABLE`) no hace nada y reintenta. La feature
`suite-hub` viene de fábrica; `--no-default-features` la quita.

