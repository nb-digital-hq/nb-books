//! Comandos IPC del dominio `biblioteca`.

use serde::Serialize;
use tauri::State;
use ts_rs::TS;

use super::{acotar, destino_admisible, MAXIMO_FILAS};
use crate::error::{NbError, NbResult};
use crate::events::DomainEvent;
use crate::home;
use crate::library;
use crate::AppState;

/// Mira si algo cambió en las carpetas referenciadas y lo refleja.
///
/// Lo pide la interfaz al volver a la ventana y al entrar en la biblioteca o en
/// Inicio, que son los momentos en que alguien que acaba de copiar un libro con
/// el explorador de archivos espera verlo. Devuelve enseguida: el repaso corre en
/// su hilo, y lo que encuentre llega por el bus como cualquier otra importación.
/// Si hay una importación en marcha, otro repaso o uno de hace un momento, no hace
/// nada. Ver `repaso.rs`.
///
/// # Errors
///
/// Ninguno: se declara por el contrato del puente.
#[tauri::command(async)]
pub fn rescan_roots(state: State<'_, AppState>) -> NbResult<()> {
    let repaso = std::sync::Arc::clone(&state.repaso);
    let db = state.db.clone();
    let bus = state.bus.clone();
    let biblioteca = state.paths.library();
    let importacion = std::sync::Arc::clone(&state.import);
    std::thread::spawn(move || {
        if let Err(error) = repaso.si_toca(&db, &bus, &biblioteca, &importacion) {
            tracing::warn!(code = error.code(), "el repaso de las carpetas falló");
        }
    });
    Ok(())
}

/// Exporta la biblioteca entera donde el usuario haya dicho.
///
/// Es la garantía de posesión puesta detrás de un botón. `portability.rs` existe
/// y se probó con ciento cincuenta mil documentos, y **no
/// tenía comando**: "el usuario es dueño de sus datos" solo se cumplía dentro de
/// las pruebas. Es lo que se diseñó.
///
/// Lee dentro de [`crate::db::read_snapshot`], porque la indexación puede estar
/// escribiendo a la vez y una exportación que no casa consigo misma no se puede
/// restaurar. Devuelve cuántos documentos salieron, para que la interfaz lo diga.
///
/// # Errors
///
/// - [`NbError::PathNotAllowed`] si el destino no vale.
/// - [`NbError::StorageFailure`] si la lectura o la escritura fallan.
#[tauri::command(async)]
pub fn save_library_export(state: State<'_, AppState>, path: String) -> NbResult<u32> {
    let destino = destino_admisible(&state, &path)?;

    let mut conn = state.db.connection()?;
    let lectura = crate::db::read_snapshot(&mut conn)?;
    let exportacion = crate::portability::export(&lectura)?;
    drop(lectura);
    drop(conn);

    crate::portability::write_json(&exportacion, &destino)?;
    tracing::info!(documentos = exportacion.files.len(), "biblioteca exportada");
    Ok(u32::try_from(exportacion.files.len()).unwrap_or(u32::MAX))
}

/// Borra el historial de lectura y por dónde iba cada documento.
///
/// Descarta antes lo que `ProgressTracker` tuviera pendiente en memoria para que
/// un vaciado posterior no vuelva a escribir el progreso recién borrado, y avisa
/// por el bus de eventos para que Inicio y Biblioteca se refresquen al instante.
/// Nunca toca los archivos del usuario en el disco.
///
/// # Errors
///
/// - [`NbError::StorageFailure`] si la transacción falla.
#[tauri::command(async)]
pub fn clear_reading_history(state: State<'_, AppState>) -> NbResult<()> {
    state.sessions.tracker().clear()?;
    let mut conn = state.db.connection()?;
    crate::portability::clear_reading_history(&mut conn)?;
    drop(conn);
    state
        .bus
        .emit(crate::events::DomainEvent::CoversRecovered { count: 0 });
    Ok(())
}

/// Borra todas las anotaciones, las notas, sus enlaces y los tableros.
///
/// Conserva el catálogo, el historial de lectura, el vocabulario, las preferencias
/// y los archivos del usuario en el disco.
///
/// # Errors
///
/// - [`NbError::StorageFailure`] si la transacción falla.
#[tauri::command(async)]
pub fn clear_annotations_and_notes(state: State<'_, AppState>) -> NbResult<()> {
    let mut conn = state.db.connection()?;
    crate::portability::clear_annotations_and_notes(&mut conn)?;
    drop(conn);
    state
        .bus
        .emit(crate::events::DomainEvent::CoversRecovered { count: 0 });
    Ok(())
}

/// Vacía la biblioteca entera en la base de datos.
///
/// Cierra antes las sesiones en memoria sin volcar su progreso, ejecuta el borrado
/// en una sola transacción inmediata y avisa por el bus para que las vistas de
/// obras y colecciones se vacíen. Nunca borra los archivos del usuario en el disco.
///
/// # Errors
///
/// - [`NbError::StorageFailure`] si la transacción falla.
#[tauri::command(async)]
pub fn clear_library(state: State<'_, AppState>) -> NbResult<()> {
    state.sessions.clear()?;
    let mut conn = state.db.connection()?;
    crate::portability::clear_library(&mut conn)?;
    drop(conn);
    crate::portadas::limpiar_cache_memoria();
    state
        .bus
        .emit(crate::events::DomainEvent::CoversRecovered { count: 0 });
    state
        .bus
        .emit(crate::events::DomainEvent::CollectionsChanged {
            collection_id: None,
        });
    Ok(())
}

/// Informe de una importación.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct ImportReport {
    pub processed: u32,
    pub imported: u32,
    /// Ya estaban. En una reanudación son la mayoría, y no son un problema: son
    /// la prueba de que reanudar no duplica.
    pub already_in_library: u32,
    /// Copias exactas, en otra ruta, de algo que ya estaba. No entran, y
    /// se dicen aparte de lo que ya estaba.
    pub duplicates: u32,
    /// Cuántos se rechazaron, y por qué. La ruta que viaja es **relativa**.
    pub rejected: Vec<library::Rejected>,
    pub cancelled: bool,
    /// La importación sigue en marcha y el avance llega por eventos.
    ///
    /// Cierto para una carpeta, falso para un archivo suelto. Sin esta marca, la
    /// interfaz no sabría si el informe que tiene delante es el final o el
    /// principio.
    pub running: bool,
}

/// Libera la reserva de importación al salir del ámbito, salga como salga.
///
/// Un `Drop` y no una llamada al final: la función tiene varios caminos de
/// salida, y olvidarse en uno solo dejaría la aplicación sin poder volver a
/// importar hasta reiniciarla.
struct SueltaAlSalir<'a>(&'a library::CancelToken);

impl Drop for SueltaAlSalir<'_> {
    fn drop(&mut self) {
        self.0.finish();
    }
}

/// Reanuda la indexación al terminar la importación, salga como salga.
struct ReanudaAlSalir<'a>(&'a crate::search::Indexer);

impl Drop for ReanudaAlSalir<'_> {
    fn drop(&mut self) {
        self.0.resume_after_import();
    }
}

/// Importa un archivo o una carpeta entera. **No espera a terminar.**
///
/// # Por qué no espera
///
/// La biblioteca de referencia tiene 152.080 obras y recorrerla son horas. Un
/// comando que espere deja la interfaz sin responder todo ese tiempo, y el
/// usuario sin forma de cancelar salvo cerrando la aplicación, que es justo lo
/// que el runtime ya evita: cancelable entre archivo y archivo. Lo que
/// devuelve es cuántos archivos hay por delante; el avance llega por
/// `BulkImportProgress` y el final, por `BulkImportFinished`.
///
/// Un **archivo suelto** sí se importa en el acto: uno solo no tarda, y esperar
/// un evento para saber que entró sería ceremonia.
///
/// # De dónde puede venir esta ruta
///
/// **Solo de un gesto del usuario**: soltar sobre la ventana, o escribirla él.
/// El webview es zona no confiable y esta es la única frontera del puente que
/// recibe una ruta, así que se canonicaliza antes de tocar nada.
///
/// Mientras el diálogo nativo no exista, la elección sigue siendo del usuario
/// porque la ruta la escribe o la suelta él; cuando exista, se sustituye la vía
/// y esta comprobación se queda igual.
///
/// # Errors
///
/// - [`NbError::FileNotFound`] si la ruta no existe o no se deja canonicalizar.
/// - [`NbError::PathNotAllowed`] si un archivo suelto no tiene carpeta padre.
/// - [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn import_path(state: State<'_, AppState>, path: String, copy: bool) -> NbResult<ImportReport> {
    let canonica = std::path::PathBuf::from(&path)
        .canonicalize()
        .map_err(|_| {
            // No se registra la ruta: es dato del usuario.
            tracing::info!("se intentó importar una ruta que no se deja canonicalizar");
            NbError::FileNotFound
        })?;

    let storage_mode = if copy {
        crate::db::catalog::StorageMode::Managed
    } else {
        crate::db::catalog::StorageMode::Referenced
    };
    let library = state.paths.library();

    if canonica.is_dir() {
        let es_calibre = crate::calibre::is_calibre_library(&canonica);
        if es_calibre {
            // Validación previa: si metadata.db no se puede leer, falla de inmediato
            // para que la interfaz lo diga y no importe nada a medias.
            crate::calibre::validar_biblioteca(&canonica)?;
        }

        /*
         * Una sola importación a la vez. Sin esto, pulsar el botón dos veces
         * arrancaba dos hilos recorriendo la misma carpeta contra la misma base:
         * el doble de contención, y un avance que salta hacia atrás porque hay
         * dos contadores escribiendo en el mismo sitio.
         *
         * Se responde con `running: true` en lugar de con un error: desde fuera,
         * pedir importar cuando ya se está importando **no ha fallado**, y lo que
         * la interfaz tiene que hacer es lo mismo en los dos casos: enseñar el
         * avance de la que hay.
         */
        if !state.import.try_begin() {
            tracing::info!("se pidió importar con una importación ya en marcha");
            return Ok(ImportReport {
                processed: 0,
                imported: 0,
                already_in_library: 0,
                duplicates: 0,
                rejected: Vec::new(),
                cancelled: false,
                running: true,
            });
        }

        // Una importación nueva empieza con el testigo limpio: si no, una
        // cancelación anterior pararía esta antes de mirar el primer archivo.
        state.import.reset();

        let db = state.db.clone();
        let bus = state.bus.clone();
        let cancel = std::sync::Arc::clone(&state.import);
        let carpeta = canonica.clone();
        let covers = state.paths.cache.join("portadas");

        let indexador = std::sync::Arc::clone(&state.indexer);

        std::thread::spawn(move || {
            // La reserva se libera pase lo que pase: si se escapara por un
            // camino de error, no se podría volver a importar hasta reiniciar.
            let _reserva = SueltaAlSalir(&cancel);

            /*
             * La indexación cede el paso. Indexar un documento escribe cerca de
             * novecientas filas en el índice de texto completo; importar escribe
             * unas pocas. Con las dos a la vez, lo que el usuario está esperando
             * pasa el rato haciendo cola detrás de lo que puede esperar.
             *
             * Al terminar se reanuda y se encola lo que falte, así que no se
             * pierde nada: solo se hace después.
             */
            indexador.pause_for_import();
            let _indexacion = ReanudaAlSalir(&indexador);

            let Ok(mut conn) = db.connection() else {
                tracing::error!("la importación no pudo abrir una conexión");
                return;
            };

            if es_calibre {
                match crate::calibre::import_calibre_library(
                    &mut conn, &carpeta, &covers, &bus, &cancel,
                ) {
                    Ok(informe) => tracing::info!(
                        procesados = informe.processed,
                        importados = informe.imported,
                        rechazados = informe.rejected.len(),
                        cancelada = informe.cancelled,
                        "importación de Calibre terminada"
                    ),
                    Err(error) => {
                        tracing::error!(code = error.code(), "la importación de Calibre falló")
                    }
                }
            } else {
                let ctx = library::ImportContext {
                    scope: &carpeta,
                    library: &library,
                    bus: &bus,
                };
                match library::import_directory(&mut conn, &ctx, &carpeta, storage_mode, &cancel) {
                    Ok(informe) => tracing::info!(
                        procesados = informe.processed,
                        importados = informe.imported,
                        rechazados = informe.rejected.len(),
                        cancelada = informe.cancelled,
                        "importación terminada"
                    ),
                    Err(error) => tracing::error!(code = error.code(), "la importación falló"),
                }
            }
        });

        return Ok(ImportReport {
            processed: 0,
            imported: 0,
            already_in_library: 0,
            duplicates: 0,
            rejected: Vec::new(),
            cancelled: false,
            running: true,
        });
    }

    // Un archivo suelto: su ámbito es la carpeta que lo contiene, no el disco.
    let carpeta = canonica
        .parent()
        .ok_or(NbError::PathNotAllowed)?
        .to_path_buf();
    let mut conn = state.db.connection()?;
    let ctx = library::ImportContext {
        scope: &carpeta,
        library: &library,
        bus: &state.bus,
    };
    let resultado = library::import_document(
        &mut conn,
        &ctx,
        &library::ImportRequest {
            source: canonica,
            storage_mode,
            // Un archivo suelto no viene de una carpeta elegida.
            root: None,
        },
    );

    let (imported, already, duplicates) = match resultado {
        Ok(library::ImportOutcome::Imported(_)) => (1, 0, 0),
        Ok(library::ImportOutcome::AlreadyInLibrary(_)) => (0, 1, 0),
        Ok(library::ImportOutcome::Duplicate(_)) => (0, 0, 1),
        // Un archivo que falla se informa como rechazo y no como error del
        // comando: la interfaz muestra lo mismo que en una importación masiva.
        Err(error) => {
            return Ok(ImportReport {
                processed: 1,
                imported: 0,
                already_in_library: 0,
                duplicates: 0,
                rejected: vec![library::Rejected {
                    path: String::new(),
                    code: error.code(),
                }],
                cancelled: false,
                running: false,
            })
        }
    };

    Ok(ImportReport {
        processed: 1,
        imported,
        already_in_library: already,
        duplicates,
        rejected: Vec::new(),
        cancelled: false,
        running: false,
    })
}

/// Cancela la importación en curso.
///
/// Cancelar lo que no está corriendo no es un error: la interfaz puede pulsarlo
/// justo cuando acaba de terminar, y convertir eso en un fallo solo produciría
/// manejo de errores que no arregla nada.
///
/// **Nunca corta a mitad de un archivo**: interrumpir una copia dejaría
/// exactamente la copia parcial que el producto existe para evitar.
#[tauri::command(async)]
pub fn cancel_import(state: State<'_, AppState>) {
    state.import.cancel();
    tracing::info!("se pidió cancelar la importación");
}

/// La importación que quedó a medias, si la hay.
///
/// Se consulta al arrancar. Reanudar es gratis por la identidad de contenido
/// —lo ya importado se reconoce y se salta— pero solo servía si el
/// usuario **se acordaba** de volver a lanzarla sobre la misma carpeta, y nadie
/// se acuerda de una carpeta que eligió hace tres días.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn pending_import(state: State<'_, AppState>) -> NbResult<Option<crate::imports::ImportRun>> {
    let conn = state.db.connection()?;
    crate::imports::pendiente(&conn)
}

/// La última importación, terminada o no, para poder enseñar su informe.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn last_import(state: State<'_, AppState>) -> NbResult<Option<crate::imports::ImportRun>> {
    let conn = state.db.connection()?;
    crate::imports::ultima(&conn)
}

/// Lo que una importación dejó fuera, y por qué.
///
/// Puede ser menos de lo que dice el recuento de la ejecución: por encima del
/// tope se dejan de guardar filas y la cifra sigue siendo la de verdad. La
/// interfaz enseña las dos cosas, porque "mil rechazados, se listan los primeros
/// mil" es información y "mil rechazados" a secas con mil filas debajo es una
/// coincidencia que engaña.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn import_rejections(
    state: State<'_, AppState>,
    run_id: String,
    limit: u32,
    offset: u32,
) -> NbResult<Vec<crate::imports::ImportRejection>> {
    let conn = state.db.connection()?;
    crate::imports::rechazos(&conn, &run_id, acotar(limit), offset)
}

/// Las copias exactas que encontró una importación, con el título y la ruta de lo
/// que ya estaba. Como los rechazos: puede ser menos que el recuento de la
/// ejecución, que es el de verdad.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn import_duplicates(
    state: State<'_, AppState>,
    run_id: String,
    limit: u32,
    offset: u32,
) -> NbResult<Vec<crate::imports::ImportDuplicate>> {
    let conn = state.db.connection()?;
    crate::imports::copias(&conn, &run_id, acotar(limit), offset)
}

/// Da por zanjada una importación a medias sin continuarla.
///
/// Sin esto, la aplicación la ofrecería en cada arranque, que es exactamente el
/// aviso que la gente aprende a ignorar.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn discard_pending_import(state: State<'_, AppState>, run_id: String) -> NbResult<()> {
    let conn = state.db.connection()?;
    crate::imports::descartar(&conn, &run_id)
}

/// Lo que la pantalla de Inicio muestra sobre la lectura.
///
/// Sale de datos que ya existen —sesiones y progreso—, sin red y sin IA. La
/// racha se calcula y se muestra, pero no se presiona con ella: ADR-013 deja
/// fuera la culpa administrada por el software.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si alguna consulta falla.
#[tauri::command(async)]
pub fn reading_stats(state: State<'_, AppState>) -> NbResult<home::Lectura> {
    let conn = state.db.connection()?;
    home::lectura(&conn)
}

/// El historial de «Tu lectura»: la actividad del último mes, a qué horas y qué
/// días se lee, y los libros y autores con más tiempo. Sale de las sesiones y
/// del progreso que ya se guardaban, sin red y sin IA.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si alguna consulta falla.
#[tauri::command(async)]
pub fn reading_history(state: State<'_, AppState>) -> NbResult<home::HistorialDeLectura> {
    let conn = state.db.connection()?;
    home::historial(&conn)
}

/// Un año de lectura entero: el pedido, o el más reciente con lectura.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si alguna consulta falla.
///
/// Cota: 366 días, `anio::MAXIMO_DE_TERMINADOS` libros terminados y cinco puestos.
#[tauri::command(async)]
pub fn reading_year(
    state: State<'_, AppState>,
    year: Option<i32>,
    seed: u32,
) -> NbResult<crate::anio::AnioDeLectura> {
    let conn = state.db.connection()?;
    crate::anio::anio(&conn, year, seed)
}

/// Guarda la imagen de «Tu año» donde la persona haya elegido.
///
/// La compone la ventana, que es quien tiene las letras y los colores; aquí solo se
/// comprueba que es un PNG de un tamaño razonable y que el destino vale.
///
/// # Errors
///
/// - [`NbError::PathNotAllowed`] si el destino no vale.
/// - [`NbError::Internal`] si no es un PNG o pesa más de lo que puede pesar.
/// - [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn save_year_image(state: State<'_, AppState>, path: String, image: Vec<u8>) -> NbResult<()> {
    let destino = super::destino_admisible(&state, &path)?;
    crate::anio::guardar_imagen(&destino, &image)
}

/// Las filas de Inicio para una visita.
///
/// Cada fila dice por qué aparece -es la condición de ADR-013 para que Inicio no
/// sea un escaparate-, y con la `seed` de la visita cambian las materias, los
/// autores y las obras que se enseñan. La misma semilla da la misma pantalla. Ver
/// `home::filas`.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si alguna consulta falla.
///
/// Cota: `home::OBRAS_POR_FILA` por fila, y las filas son un número fijo.
#[tauri::command(async)]
pub fn home_rows(state: State<'_, AppState>, seed: u32) -> NbResult<Vec<home::HomeRow>> {
    let conn = state.db.connection()?;
    let mut filas = home::filas(&conn, u64::from(seed))?;
    drop(conn);

    // La miniatura, por lo mismo que en `browse_library`: Inicio pinta portadas del
    // mismo tamaño que la rejilla, y todas las de la pantalla de una vez.
    let portadas = state.paths.cache.join("portadas");
    let nombres: Vec<Option<String>> = filas
        .iter()
        .flat_map(|f| f.items.iter().map(|i| i.cover_path.clone()))
        .collect();
    let mut rutas = crate::covers::para_rejilla_en_lote(&portadas, &nombres).into_iter();
    // Y lo que falte en la caché se recupera en segundo plano, como en la
    // biblioteca: Inicio es la primera pantalla, así que suele ser la primera en
    // encontrarse una caché vacía.
    let mut perdidas = Vec::new();
    for item in filas.iter_mut().flat_map(|f| f.items.iter_mut()) {
        let ruta = rutas.next().flatten();
        if ruta.is_none() && item.cover_path.is_some() {
            perdidas.push(item.edition_id.clone());
        }
        item.cover_path = ruta.map(|r| r.to_string_lossy().into_owned());
    }
    crate::metadata::recuperar_portadas_en_segundo_plano(
        state.db.clone(),
        portadas,
        state.bus.clone(),
        perdidas,
    );

    Ok(filas)
}

/// Las iniciales de la biblioteca ordenada por título o autor, con dónde empieza
/// cada una, para saltar con anclas alfabéticas.
///
/// Cota: [`crate::browse::MAXIMO_DE_ANCLAS`].
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn browse_letter_anchors(
    state: State<'_, AppState>,
    query: crate::browse::BrowseQuery,
) -> NbResult<Vec<crate::browse::LetterAnchor>> {
    let conn = state.db.connection()?;
    crate::browse::letter_anchors(&conn, &query)
}

/// Devuelve una ventana de la biblioteca, ya ordenada y filtrada.
///
/// **Ordenar y filtrar no se hacen aquí ni en la interfaz: se hacen en SQL.** La
/// biblioteca de referencia tiene 152.080 obras y el presupuesto de nodos del
/// documento es de 1.500. Traer la lista entera al webview para ordenarla allí
/// no cabe, y el límite por página está acotado por
/// [`browse::MAXIMO_POR_PAGINA`] porque lo que pide el webview es entrada no
/// confiable.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn browse_library(
    state: State<'_, AppState>,
    query: crate::browse::BrowseQuery,
) -> NbResult<crate::browse::BrowsePage> {
    let conn = state.db.connection()?;
    let mut pagina = crate::browse::browse(&conn, &query)?;

    // La portada se guarda por su **nombre** y cruza el puente como **ruta**.
    //
    // En el catálogo va el nombre porque la caché cambia de sitio entre equipos
    // y versiones del sistema: una ruta guardada sería una ruta rota. Al webview
    // tiene que llegar la ruta, porque es lo que el protocolo de assets sabe
    // servir. Quien sabe dónde está la caché de **esta** instalación es el
    // runtime, así que resuelve aquí y nadie más tiene que saberlo.
    //
    // Y lo que se sirve es la **miniatura**. Las portadas reales son de 800x1200
    // y la rejilla las pinta a 200x300: descodificar y reescalar el original
    // cincuenta veces por fotograma es lo que hacía que la biblioteca se
    // recorriera a veinticinco fotogramas por segundo en lugar de a sesenta.
    // Medido en WebKitGTK, que es el motor de verdad; ver `covers.rs`.
    let portadas = state.paths.cache.join("portadas");
    let nombres: Vec<Option<String>> = pagina.items.iter().map(|i| i.cover_path.clone()).collect();
    let rutas = crate::covers::para_rejilla_en_lote(&portadas, &nombres);

    // Lo que el catálogo apunta y la caché ya no tiene se vuelve a sacar del
    // documento, en segundo plano. La caché es caché: vaciarla no puede dejar la
    // biblioteca llena de imágenes rotas para siempre, que es lo que pasaba hasta
    // el 2026-09-18. Ver `metadata::recuperar_portadas`.
    let mut perdidas = Vec::new();
    for ((item, ruta), nombre) in pagina.items.iter_mut().zip(rutas).zip(&nombres) {
        if ruta.is_none() && nombre.is_some() {
            perdidas.push(item.edition_id.clone());
        }
        item.cover_path = ruta.map(|r| r.to_string_lossy().into_owned());
    }
    crate::metadata::recuperar_portadas_en_segundo_plano(
        state.db.clone(),
        portadas,
        state.bus.clone(),
        perdidas,
    );

    Ok(pagina)
}

/// Cuántas obras hay detrás de cada filtro fijo de la biblioteca.
///
/// La barra de la biblioteca solo ofrece los filtros que llevan a algo: con la
/// biblioteca sana, "Duplicados" y "No disponibles" son cero y no se pintan.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn library_facets(state: State<'_, AppState>) -> NbResult<crate::browse::LibraryFacets> {
    let conn = state.db.connection()?;
    crate::browse::facets(&conn)
}

/// La página de un autor: cuántos libros suyos hay y cuántos se han leído, y sus
/// series y colecciones por separado. Sus libros se piden con `library_browse`.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si alguna consulta falla.
#[tauri::command(async)]
pub fn library_author(
    state: State<'_, AppState>,
    name: String,
) -> NbResult<crate::browse::AuthorOverview> {
    let conn = state.db.connection()?;
    crate::browse::author_overview(&conn, &name)
}

/// Lo largos que son los libros de una página, para el grosor de sus lomos.
///
/// Cota: los libros que se piden, que son los de una página de la biblioteca.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn library_lengths(
    state: State<'_, AppState>,
    edition_ids: Vec<String>,
) -> NbResult<Vec<crate::browse::BookLength>> {
    let conn = state.db.connection()?;
    crate::browse::lengths(&conn, &edition_ids)
}

/// Estanterías de una clase: autores, series o materias, con su tamaño.
///
/// No construye nada nuevo. Agrupar por autor o por serie es lo que ya hacía
/// una colección por regla, evaluada al consultar y por eso nunca
/// obsoleta. Aquí se presenta lo que ya existía.
///
/// **Se busca, no se lista**, y el filtrado va en SQL. Con 152.080 obras hay
/// decenas de miles de autores: traerlos para elegir uno es el mismo error que
/// traer la biblioteca entera para enseñar una página.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn library_shelves(
    state: State<'_, AppState>,
    query: crate::browse::ShelfQuery,
) -> NbResult<crate::browse::ShelfPage> {
    let conn = state.db.connection()?;
    crate::browse::shelves(&conn, &query)
}

/// Una raíz de biblioteca, con lo que hay que saber para decidir sobre ella.
///
/// Lleva la cuenta de archivos porque una raíz vacía y una con veinte mil
/// documentos ausentes no piden lo mismo, y sin el número la interfaz no puede
/// decir cuál es cuál.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct LibraryRootView {
    pub id: String,
    pub name: String,
    /// `managed` o `referenced`. Solo una referenciada se reapunta.
    pub kind: String,
    /// Dónde está. Vacía en una referenciada significa **no localizada**.
    pub path: Option<String>,
    pub files: u32,
    /// Cuántos de sus archivos no están donde dice el catálogo.
    pub missing: u32,
}

/// Las raíces de la biblioteca y el estado de sus archivos.
///
/// # Por qué esto existe
///
/// Porque sin ello, mudar los libros de disco es perderlos. `LibraryRoot` y
/// `refresh_all_availability` llevaban resolviendo exactamente ese
/// caso, probados en `tests/mudanza.rs`, y **no los llamaba nadie desde la
/// interfaz**: la capacidad existía y no se podía usar. La regla es
/// "ninguna pérdida", y una biblioteca que no sabe seguir a sus archivos cuando
/// cambian de sitio es una pérdida.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si alguna consulta falla.
///
/// Cota: las raíces de biblioteca dadas de alta, que se añaden de una en una.
#[tauri::command(async)]
pub fn library_roots(state: State<'_, AppState>) -> NbResult<Vec<LibraryRootView>> {
    let conn = state.db.connection()?;
    let raices = crate::db::catalog::LibraryRoot::list(&conn)?;

    let mut salida = Vec::with_capacity(raices.len());
    for raiz in raices {
        let (files, missing) = library::cuentas_de_raiz(&conn, &raiz.id)?;
        salida.push(LibraryRootView {
            id: raiz.id,
            name: raiz.name,
            kind: raiz.kind.as_str().to_owned(),
            path: raiz.path,
            files,
            missing,
        });
    }
    Ok(salida)
}

/// Vuelve a apuntar una raíz a donde estén ahora sus archivos.
///
/// Es la mudanza entera: una llamada por raíz devuelve todos sus documentos, sin
/// reimportar y sin tocar una sola anotación. Después se revisa la
/// disponibilidad, porque reapuntar sin comprobar dejaría la biblioteca diciendo
/// que falta lo que ya está.
///
/// # Errors
///
/// - [`NbError::PathNotAllowed`] si la ruta no existe o no es una carpeta.
/// - [`NbError::StorageFailure`] si la raíz no existe, es administrada, o la
///   escritura falla.
#[tauri::command(async)]
pub fn relocate_library_root(
    state: State<'_, AppState>,
    root_id: String,
    path: String,
) -> NbResult<library::AvailabilityReport> {
    // La ruta viene del webview, que es zona no confiable. Que exista y sea una
    // carpeta se comprueba aquí: reapuntar a algo que no está dejaría la
    // biblioteca peor que antes y sin decirlo.
    //
    // Y se guarda **canonicalizada**, como la guarda la importación. Antes     // se guardaba tal como llegaba: una raíz escrita con `..`, con una barra de
    // más o a través de un enlace simbólico no casaba con las rutas canónicas de
    // sus archivos, y la biblioteca se veía como no disponible recién reapuntada.
    let destino = std::path::Path::new(&path)
        .canonicalize()
        .map_err(|_| NbError::PathNotAllowed)?;
    if !destino.is_dir() {
        tracing::info!("se rechazó reapuntar una raíz a algo que no es una carpeta");
        return Err(NbError::PathNotAllowed);
    }
    let Some(destino) = destino.to_str() else {
        tracing::info!("se rechazó reapuntar una raíz a una ruta que no es UTF-8");
        return Err(NbError::PathNotAllowed);
    };

    let mut conn = state.db.connection()?;
    crate::db::catalog::LibraryRoot::relocate(&conn, &root_id, destino)?;
    state.repaso.olvidar_foto(&root_id);
    tracing::info!("el usuario reapuntó una raíz de biblioteca");
    library::refresh_all_availability(&mut conn)
}

/// Revisa dónde está cada archivo de la biblioteca.
///
/// Consulta metadatos del sistema de archivos, no contenido: comprobar si un
/// archivo está no puede costar lo que costaría leerlo.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si alguna consulta falla.
#[tauri::command(async)]
pub fn refresh_availability(state: State<'_, AppState>) -> NbResult<library::AvailabilityReport> {
    let mut conn = state.db.connection()?;
    library::refresh_all_availability(&mut conn)
}

/// Lo que se llevó una baja, para decirlo.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct DocumentRemoval {
    /// Se borró la copia administrada del disco.
    pub file_deleted: bool,
    /// La obra se fue con su última edición.
    pub work_removed: bool,
}

/// Quita un documento de la biblioteca, con todo lo que colgaba de él.
///
/// El archivo **referenciado no se toca nunca**: sale del catálogo, no del disco.
/// Una copia administrada solo se borra si se pide de forma explícita
/// (`delete_managed_copy`), porque es irreversible. Ver
/// `docs/architecture/storage.md`, sección 2.
///
/// # Errors
///
/// - [`NbError::DocumentNotFound`] si la edición no existe.
/// - [`NbError::StorageFailure`] si la transacción falla; entonces no se borra
///   nada.
#[tauri::command(async)]
pub fn delete_document(
    state: State<'_, AppState>,
    edition_id: String,
    delete_managed_copy: bool,
) -> NbResult<DocumentRemoval> {
    let politica = if delete_managed_copy {
        crate::library::FilePolicy::DeleteManagedCopy
    } else {
        crate::library::FilePolicy::Keep
    };
    let portadas = state.paths.cache.join("portadas");
    let mut conn = state.db.connection()?;
    let baja =
        crate::library::delete_document(&mut conn, &state.bus, &edition_id, &portadas, politica)?;
    state.audio.quitar_de(std::slice::from_ref(&edition_id));
    crate::portadas::invalidar_libro(&state.paths, &edition_id);
    Ok(DocumentRemoval {
        file_deleted: baja.file_deleted.is_some(),
        work_removed: baja.work_removed,
    })
}

/// Quita varias ediciones de la biblioteca en una sola operación desde la interfaz.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si alguna baja falla.
#[tauri::command(async)]
pub fn delete_documents(
    state: State<'_, AppState>,
    edition_ids: Vec<String>,
    delete_managed_copy: bool,
) -> NbResult<crate::library::BatchRemoval> {
    let politica = if delete_managed_copy {
        crate::library::FilePolicy::DeleteManagedCopy
    } else {
        crate::library::FilePolicy::Keep
    };
    let portadas = state.paths.cache.join("portadas");
    let mut conn = state.db.connection()?;
    let (informe, eliminadas) = crate::library::delete_documents_batch(
        &mut conn,
        &state.bus,
        &edition_ids,
        &portadas,
        politica,
    )?;
    state.audio.quitar_de(&eliminadas);
    for edition_id in eliminadas {
        crate::portadas::invalidar_libro(&state.paths, &edition_id);
    }
    Ok(informe)
}

/// Deduplica automáticamente la biblioteca conservando la mejor edición de cada grupo.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si falla la consulta o la baja.
#[tauri::command(async)]
pub fn clean_library_duplicates(
    state: State<'_, AppState>,
    delete_managed_copy: bool,
) -> NbResult<crate::library::DuplicateCleanupReport> {
    let politica = if delete_managed_copy {
        crate::library::FilePolicy::DeleteManagedCopy
    } else {
        crate::library::FilePolicy::Keep
    };
    let portadas = state.paths.cache.join("portadas");
    let mut conn = state.db.connection()?;
    let (informe, eliminadas) =
        crate::library::clean_duplicates(&mut conn, &state.bus, &portadas, politica)?;
    state.audio.quitar_de(&eliminadas);
    for edition_id in eliminadas {
        crate::portadas::invalidar_libro(&state.paths, &edition_id);
    }
    Ok(informe)
}

/// Resuelve las portadas representativas de las series visibles.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
///
/// Cota: las claves pedidas, como mucho 200.
#[tauri::command(async)]
pub fn library_series_covers(
    state: State<'_, AppState>,
    keys: Vec<String>,
) -> NbResult<Vec<crate::browse::SeriesCover>> {
    let conn = state.db.connection()?;
    crate::browse::series_covers(&conn, &keys)
}

/// Las colecciones, con cuántos miembros tiene cada una.
///
/// El esquema y la lógica existen; hasta aquí no había comando ni
/// botón detrás, así que agrupar libros era una capacidad que nadie podía usar.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
///
/// Cota: las colecciones, que el usuario crea de una en una.
#[tauri::command(async)]
pub fn collections_list(
    state: State<'_, AppState>,
) -> NbResult<Vec<crate::collections::CollectionSummary>> {
    let conn = state.db.connection()?;
    crate::collections::Collection::summaries(&conn)
}

/// Crea una colección manual del usuario.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si el nombre queda vacío o ya lo lleva otra
/// colección suya. La interfaz lo comprueba antes con la lista que ya tiene, así
/// que llegar aquí con uno repetido es una carrera, no el caso normal.
#[tauri::command(async)]
pub fn collections_create(
    state: State<'_, AppState>,
    name: String,
) -> NbResult<crate::collections::CollectionSummary> {
    let conn = state.db.connection()?;
    let creada = crate::collections::Collection::create_manual(
        &conn,
        name.trim(),
        crate::collections::CollectionOrigin::Personal,
    )?;
    drop(conn);
    state.bus.emit(DomainEvent::CollectionsChanged {
        collection_id: None,
    });
    Ok(crate::collections::CollectionSummary {
        id: creada.id,
        name: creada.name,
        kind: creada.kind,
        origin: creada.origin,
        members: 0,
    })
}

/// Cambia el nombre de una colección del usuario.
///
/// # Errors
///
/// - [`NbError::DocumentNotFound`] si no existe.
/// - [`NbError::StorageFailure`] si el nombre queda vacío o repetido.
#[tauri::command(async)]
pub fn collections_rename(state: State<'_, AppState>, id: String, name: String) -> NbResult<()> {
    let conn = state.db.connection()?;
    crate::collections::Collection::rename(&conn, &id, &name)?;
    drop(conn);
    state.bus.emit(DomainEvent::CollectionsChanged {
        collection_id: Some(id),
    });
    Ok(())
}

/// Borra una colección del usuario. **Los libros siguen en la biblioteca.**
///
/// # Errors
///
/// - [`NbError::StorageFailure`] si no se puede escribir.
#[tauri::command(async)]
pub fn collections_delete(state: State<'_, AppState>, id: String) -> NbResult<bool> {
    let conn = state.db.connection()?;
    let habia = crate::collections::Collection::delete(&conn, &id)?;
    drop(conn);
    if habia {
        state.bus.emit(DomainEvent::CollectionsChanged {
            collection_id: None,
        });
    }
    Ok(habia)
}

/// Añade ediciones a una colección manual, todas o ninguna, y dice cuántas
/// entraron nuevas.
///
/// # Errors
///
/// - [`NbError::Internal`] si llegan más de [`MAXIMO_FILAS`]: la lista la manda
///   el webview, que es zona no confiable, y una selección así no la produce la
///   interfaz.
/// - Los de `Collection::add_many`.
#[tauri::command(async)]
pub fn collections_add(
    state: State<'_, AppState>,
    id: String,
    edition_ids: Vec<String>,
) -> NbResult<u32> {
    if edition_ids.len() > MAXIMO_FILAS as usize {
        tracing::error!(
            cuantas = edition_ids.len(),
            "se pidió añadir demasiadas ediciones de una vez"
        );
        return Err(NbError::Internal);
    }
    let mut conn = state.db.connection()?;
    let nuevas = crate::collections::Collection::add_many(&mut conn, &id, &edition_ids)?;
    drop(conn);
    if nuevas > 0 {
        state.bus.emit(DomainEvent::CollectionsChanged {
            collection_id: Some(id),
        });
    }
    Ok(nuevas)
}

/// Quita una edición de una colección manual.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si no se puede escribir.
#[tauri::command(async)]
pub fn collections_remove(
    state: State<'_, AppState>,
    id: String,
    edition_id: String,
) -> NbResult<()> {
    let conn = state.db.connection()?;
    crate::collections::Collection::remove(&conn, &id, &edition_id)?;
    drop(conn);
    state.bus.emit(DomainEvent::CollectionsChanged {
        collection_id: Some(id),
    });
    Ok(())
}

/// Las colecciones manuales en las que está una edición, para su ficha.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
///
/// Cota: las colecciones del usuario, que las crea de una en una.
#[tauri::command(async)]
pub fn collections_containing(
    state: State<'_, AppState>,
    edition_id: String,
) -> NbResult<Vec<String>> {
    let conn = state.db.connection()?;
    crate::collections::Collection::containing(&conn, &edition_id)
}
