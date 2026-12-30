<!--
  @component
  La aplicación: la carcasa con sus destinos y sus vistas.

  Contrato: ADR-013 y docs/design/ui-conventions.md.

  Cuatro reglas de ADR-013 viven aquí y no en un comentario:

  * **Se arranca en Inicio**, no en Biblioteca: una cuadrícula de portadas
    responde a "qué tengo", y quien abre un lector quiere "seguir donde estaba".
  * El **Lector es contextual**: no está en la barra hasta que hay algo abierto,
    y no aparece en gris.
  * El **Lector no se cierra al navegar**: ir a Biblioteca a mitad de un capítulo
    y volver devuelve donde se dejó, porque la sesión y el destino son dos cosas
    distintas.
  * **Lo que necesita red vive donde corresponde**, marcado, no en una sección
    aparte.
-->
<script lang="ts">
  import { porcentajeLeido } from '$core/progreso';
  import { ponerMarcador } from '$lib/ui/lector/marcador';
  import { esTituloDePagina } from '$lib/ui/lector/titulosPagina';
  import type { DatosDePosicion, EtiquetasDePosicion } from '$lib/ui/lector/detalle-de-posicion';
  import {
    DESTINOS_RESTAURABLES,
    guardarEstadoVistas,
    leerEstadoVistas,
    type DestinoRestaurable
  } from '$core/estadoVistas';
  import {
    revokeNetworkConsent,
    setFullscreen,
    setSpeechCredential,
    clearSpeechCredential
  } from '$core/ipc';
  import { coalescer, espaciar } from '$core/coalescer';
  import { onMount, tick } from 'svelte';

  import type {
    StudyCounts,
    ImportDuplicate,
    ImportRejection,
    ImportRun,
    Annotation,
    AnnotationKind,
    AvailabilityReport,
    BrowseFilter,
    BrowseItem,
    BrowsePage,
    BrowseQuery,
    BrowseSort,
    DiagnosticsPackage,
    LibraryFacets,
    ImportReport,
    IndexingReport,
    Lectura,
    LibraryAnnotation,
    LibraryRootView,
    Locator,
    HomeRow,
    Note,
    OutlineEntry,
    RecoveryReport,
    Board,
    AnnotationCounts,
    BoardColumn,
    BoardLimits,
    CollectionSummary,
    SearchStatus,
    SessionInfo,
    Setting,
    Shelf
  } from '$lib/bindings';

  import {
    annotationOutline,
    browseLibrary,
    libraryFacets,
    diagnosticsPreview,
    guardarDiagnostico,
    guardarReportesDeIa,
    guardarBiblioteca,
    cancelImport,
    pendingImport,
    lastImport,
    importDuplicates,
    importRejections,
    discardPendingImport,
    deleteAnnotation,
    editAnnotation,
    libraryAnnotations,
    elegirParaImportar,
    search,
    closeDocument,
    flushProgress,
    rescanRoots,
    componentStates,
    createNote,
    deleteNote,
    healthCheck,
    importPath,
    allowSpeechHost,
    speechEndpoint,
    speechCredentialStatus,
    libraryShelves,
    libraryAuthor,
    listNotes,
    POR_PAGINA,
    noteBacklinks,
    acceptSuggestion,
    allowLookupHost,
    aiModels,
    aiProviderStatus,
    studyAvailability,
    aiReports,
    aiSends,
    allowAiProvider,
    allowModelHost,
    clearAiCredential,
    clearAiReports,
    clearAiSends,
    forgetAiReport,
    probeAiProvider,
    semanticSearch,
    setAiCredential,
    cancelAiModelInstall,
    installAiModel,
    uninstallAiModel,
    avisoDeAudioRetirado,
    annotationHistory,
    citeAnnotation,
    citedAnnotations,
    notesCiting,
    unciteAnnotation,
    elegirCarpetaDeRaiz,
    guardarAnotaciones,
    tableros as tablerosIpc,
    colecciones as coleccionesIpc,
    crearColeccion as crearColeccionIpc,
    renombrarColeccion as renombrarColeccionIpc,
    borrarColeccion as borrarColeccionIpc,
    anadirAColeccion,
    quitarDeColeccion,
    coleccionesDeLaEdicion,
    crearTablero as crearTableroIpc,
    borrarTablero as borrarTableroIpc,
    columnasDeTablero,
    limitesDeTablero,
    anadirColumna,
    renombrarColumna,
    borrarColumna,
    moverColumna,
    ponerNotaEnColumna,
    enlazarEnColumna,
    crearNotaEnColumna,
    moverTarjeta,
    quitarTarjeta,
    cuentasDeAnotaciones as cuentasDeAnotacionesIpc,
    cuentasDeEstudio,
    findNote,
    indexingProgress,
    reindex,
    searchStatus,
    setIndexingPaused,
    libraryRoots,
    refreshAvailability,
    relocateLibraryRoot,
    applyOnlineMetadata,
    clearVocabulary,
    deleteVocabulary,
    fetchOnlineCover,
    listVocabulary,
    networkReport,
    onDomainEvent,
    openDocument,
    pendingSuggestions,
    rejectSuggestion,
    searchOnlineMetadata,
    allowMetadataHost,
    whatIsSent,
    readingStats,
    recoveryReport,
    homeRows,
    updateNote,
    type ComponentStatus,
    type HealthReport,
    type MetadataCandidate,
    type MetadataSuggestion,
    type CredentialStatus,
    type AiInstallProgress,
    type AiModels,
    type NetworkReport,
    type VocabularyItem,
    esperarRuntime
  } from '$core/ipc';
  // No se llama a `updateSetting` ni a `settingsSnapshot` directamente: esta capa
  // es la que mantiene al día la caché del primer pintado, y saltársela deja el
  // tema elegido sin sobrevivir al siguiente arranque. Regla 1 de ADR-010.
  import {
    codigoDeError,
    idioma as idiomaActual,
    mensajeDeError,
    textos,
    traducirError,
    usarIdioma
  } from '$lib/i18n';
  import type { narrador as tipoNarrador } from '$lib/voz';
  import type { ReproductorDePreparado } from '$lib/voz/reproductor.svelte';
  import { guardaDeRespuesta } from '$core/carga';
  import {
    allowAuthorPhotos,
    clearAuthorPhotos,
    deleteDocuments,
    cleanLibraryDuplicates,
    librarySeriesCovers,
    authorPhotosLookup,
    escucharEvento
  } from '$core/ipc';
  import type { PeticionSuite } from '$core/ipc/hub';
  import { mobilePosition } from '$core/ipc/movil';
  import { refrescarPortada, refrescarPortadas } from '$core/portadas.svelte';
  import { type Cambios, escucharCambios, type Tema } from '$core/vivo';
  import { cargarPreferencias, guardarPreferencia as escribirPreferencia } from '$core/settings';
  import {
    AppShell,
    Button,
    Cajon,
    Spinner,
    type AccionDeIa,
    type EstadoDeIa,
    type SeccionDeAjustes,
    aplicarApariencia,
    avisos,
    cargarAjustes,
    cargarAudiolibros,
    cargarBiblioteca,
    cargarPerfil,
    cargarBuscador,
    cargarEstudio,
    cargarFicha,
    cargarLector,
    cargarMenus,
    cargarPanelesDelLector,
    cargarReproductor,
    cargarVoz,
    CLAVE_JUSTIFICADO,
    CLAVES,
    CLAVES_DEL_KIT,
    type Composicion,
    composicionDe,
    type ContextoDeNavegacion,
    type Destino,
    type EstadoDeConsulta,
    destinosDelPie,
    destinosPrincipales,
    destinoTrasCerrar,
    elSistemaPrefiereOscuro,
    EmptyState,
    HomeView,
    Icon,
    abrirEnSecundaria,
    alternarDivision,
    alternarFoco,
    anchos,
    cabeLaDivision,
    clasificarAncho,
    ANCHO_MINIMO,
    type Division,
    DIVISION_INICIAL,
    hayAlgoQueDecir,
    type KitAccesible,
    leerApariencia,
    Logo,
    NavItem,
    notificar,
    Panel,
    type PanelDelLector,
    repartir,
    TAMANO_POR_DEFECTO,
    TarjetaLateral,
    valorDe
  } from '$ui';
  import type ReaderView from '$ui/lector/ReaderView.svelte';

  /** Página vacía, para pintar antes de que responda el runtime. */
  const VACIA: BrowsePage = { total: 0, items: [] };

  let report = $state<HealthReport | null>(null);
  /** El runtime todavía se prepara: una migración larga, por ejemplo. */
  let poniendoAlDia = $state(false);
  let components = $state<ComponentStatus[]>([]);
  let error = $state<string | null>(null);
  /**
   * Las estanterías del panel: una sección por clase, con cuántas hay de cada.
   *
   * No se cargan al arrancar. Son tres consultas de agrupación sobre la
   * biblioteca entera, y hacerlas para un panel que puede no abrirse nunca es
   * pagar el arranque por adelantado. Se piden al abrir y al escribir.
   */
  /**
   * Lo que la biblioteca está enseñando.
   *
   * Vive aquí y no dentro de la vista porque hay dos sitios que lo cambian: la
   * propia barra de la biblioteca y el panel de estanterías, que es de la
   * carcasa. Con el estado dentro de la vista, elegir una estantería no habría
   * tenido forma de llegar hasta ella.
   */
  /** Lo que se dejó en la sesión anterior (`nb-books:estado-vistas`). Ver `estadoVistas.ts`. */
  const vistasGuardadas = leerEstadoVistas();

  let consultaDeBiblioteca = $state<BrowseQuery>({
    sort: vistasGuardadas.orden ?? 'addedAt',
    ascending: vistasGuardadas.ascendente ?? false,
    filter: vistasGuardadas.filtro ?? { kind: 'all' },
    offset: 0,
    limit: TAMANO_POR_DEFECTO
  });

  /** La estantería abierta: se recuerda para poder marcarla y para nombrarla. */
  let estanteriaActiva = $state<Shelf | null>(
    vistasGuardadas.estanteria ? { ...vistasGuardadas.estanteria, count: 0 } : null
  );
  let pestanaBiblioteca = $state<'libros' | 'series' | 'colecciones' | 'autores'>(
    vistasGuardadas.pestanaBiblioteca ?? 'libros'
  );
  /** La página de autor abierta en la pestaña Autores, o nula para la rejilla. */
  let autorAbierto = $state<string | null>(vistasGuardadas.autor ?? null);
  let preferencias = $state<Setting[]>([]);

  /** Valor de una preferencia de texto, o el que se pase si no está guardada. */
  function texto(clave: string, siNoEsta = ''): string {
    const valor = preferencias.find((p) => p.key === clave)?.value;
    return typeof valor === 'string' ? valor : siNoEsta;
  }

  /**
   * Qué tarjetas de la barra lateral están plegadas.
   *
   * Se guarda en preferencias: quien pliega la del índice porque ya sabe cómo va
   * no quiere volver a plegarla cada vez que abre la aplicación.
   */
  const tarjetasPlegadas = $derived(
    new Set(
      texto('sidebar_folded_cards')
        .split(',')
        .map((t) => t.trim())
        .filter(Boolean)
    )
  );

  function tarjetaPlegada(id: string): boolean {
    return tarjetasPlegadas.has(id);
  }

  function plegarTarjeta(id: string, plegada: boolean) {
    const siguiente = new Set(tarjetasPlegadas);
    if (plegada) siguiente.add(id);
    else siguiente.delete(id);
    void guardarPreferencia('sidebar_folded_cards', [...siguiente].sort().join(','));
  }

  /** Valor de una preferencia numérica. */
  function numero(clave: string, siNoEsta: number): number {
    const valor = preferencias.find((p) => p.key === clave)?.value;
    return typeof valor === 'number' ? valor : siNoEsta;
  }

  /*
   * La biblioteca guarda cómo se mira: cuántas obras por página y en qué forma.
   *
   * Van por preferencias y no por estado de la vista porque son decisiones que
   * se toman una vez: quien decide ver la biblioteca en lista con veinticinco
   * por página no quiere volver a decidirlo cada vez que abre la aplicación.
   */
  let porPaginaBiblioteca = $state(TAMANO_POR_DEFECTO);

  /**
   * Cuántas obras hay detrás de cada filtro fijo, para no ofrecer los vacíos.
   *
   * Se piden al entrar en la biblioteca y cada vez que algo la cambia, no al
   * arrancar: son cuatro recuentos, baratos desde V29, pero para una vista que
   * puede no abrirse.
   */
  let facetasDeBiblioteca = $state<LibraryFacets | null>(null);

  const refrescarFacetas = coalescer(releerFacetas, 1500);

  async function releerFacetas() {
    try {
      facetasDeBiblioteca = await libraryFacets();
    } catch {
      // Sin recuentos se ofrecen todos los filtros, que es lo de antes: no
      // saber cuántas hay no es motivo para esconder ninguno.
      facetasDeBiblioteca = null;
    }
  }

  $effect(() => {
    if (destino !== 'biblioteca') return;
    void recargaDeBiblioteca;
    void refrescarFacetas();
  });

  const CRITERIOS: readonly BrowseSort[] = [
    'addedAt',
    'title',
    'author',
    'series',
    'progress',
    'lastRead',
    'published'
  ];

  /** Lee el orden guardado, `criterio:asc` o `criterio:desc`. Lo que no se entienda no se aplica. */
  function ordenGuardado(valor: string): Pick<BrowseQuery, 'sort' | 'ascending'> | null {
    const [criterio, sentido] = valor.split(':');
    if (!CRITERIOS.includes(criterio as BrowseSort)) return null;
    if (sentido !== 'asc' && sentido !== 'desc') return null;
    return { sort: criterio as BrowseSort, ascending: sentido === 'asc' };
  }

  /**
   * En qué página de la biblioteca se estaba.
   *
   * Vive aquí y no dentro de la vista porque los destinos se montan con un
   * `{#if}`: cambiar de destino **desmonta el componente**, y con él todo su
   * estado. Estar en la página 1.500 de ciento cincuenta mil obras, ir a Estudio
   * y volver al principio no es un detalle, es perder el sitio.
   *
   * No se guarda en disco a propósito: es estado de **sesión**, como la sesión de
   * lectura. Sobrevive a moverse por la aplicación y no a cerrarla, que es lo que
   * cualquiera espera de "dónde estaba mirando".
   */
  let paginaDeBiblioteca = $state(vistasGuardadas.paginaDeBiblioteca ?? 1);

  /**
   * La importación que quedó a medias, y el informe de la última.
   *
   * Las dos se consultan al arrancar y no al abrir el panel: la aplicación tiene
   * que poder **decir** que quedó algo a medias sin que nadie vaya a buscarlo.
   * Antes no se guardaba ninguna de las dos, así que reanudar era gratis
   * solo si te acordabas, y saber qué quedó fuera exigía no haber cerrado el
   * panel. Es la pregunta J12.
   */
  let importacionPendiente = $state<ImportRun | null>(null);
  let informeDeImportacion = $state<{
    ejecucion: ImportRun;
    rechazos: ImportRejection[];
    copias: ImportDuplicate[];
  } | null>(null);
  let vistaBiblioteca = $state<'cuadricula' | 'mosaico' | 'lista' | 'librero'>('cuadricula');

  /*
   * Y el narrador recibe con qué elegir la voz: el idioma de la interfaz y la
   * que el usuario haya guardado. El idioma del documento se lo da el lector.
   */
  $effect(() => {
    /*
     * De dónde sale la voz lo decide una preferencia, y el narrador se entera
     * aquí y no por su cuenta: este archivo es quien carga las preferencias, y
     * `$lib/voz` no habla con el runtime salvo por su propio proveedor.
     */
    const config = conQueLeer();
    if (narradorInstancia) {
      narradorInstancia.preferir(config);
    } else if (destino === 'lector') {
      void cargarVoz().then(({ narrador }) => {
        narradorInstancia = narrador;
        narrador.preferir(config);
      });
    }
  });

  let destino = $state<Destino | 'buscar'>(vistasGuardadas.destino ?? 'inicio');

  let Biblioteca = $state<Awaited<ReturnType<typeof cargarBiblioteca>>['default'] | null>(null);
  let Lector = $state<Awaited<ReturnType<typeof cargarLector>>['default'] | null>(null);
  let Buscador = $state<Awaited<ReturnType<typeof cargarBuscador>>['default'] | null>(null);
  let Estudio = $state<Awaited<ReturnType<typeof cargarEstudio>>['default'] | null>(null);
  let Perfil = $state<Awaited<ReturnType<typeof cargarPerfil>>['default'] | null>(null);
  let Ajustes = $state<Awaited<ReturnType<typeof cargarAjustes>>['default'] | null>(null);
  let Audiolibros = $state.raw<Awaited<ReturnType<typeof cargarAudiolibros>> | null>(null);
  /** Dentro de Audiolibros, si se ve lo que suena o la estantería. */
  let escuchandoAudiolibro = $state(false);

  // Empezar un audiolibro calla la voz del lector, y al revés.
  function conAudiolibros(modulo: Awaited<ReturnType<typeof cargarAudiolibros>>) {
    modulo.audiolibro.alEmpezar = () => {
      reproductor?.pausar();
      narradorInstancia?.parar();
    };
    Audiolibros = modulo;
  }

  /** Pone a sonar el audiolibro de un libro y lleva a verlo. */
  async function escucharLibro(editionId: string) {
    try {
      if (!Audiolibros) conAudiolibros(await cargarAudiolibros());
      menuAbierto = null;
      destino = 'audiolibros';
      escuchandoAudiolibro = (await Audiolibros?.audiolibro.abrirEdicion(editionId)) ?? false;
    } catch (fallo) {
      avisarDeFallo(fallo);
    }
  }
  $effect(() => {
    const vivo = narradorInstancia?.estado.estado === 'hablando';
    if (vivo || reproductor?.sonando) Audiolibros?.audiolibro.pausar();
  });

  // La pantalla anterior permanece hasta que el módulo de destino puede pintarse.
  let destinoContenido = $state<Destino | 'buscar'>('inicio');
  $effect(() => {
    const pedido = destino;
    let vigente = true;
    const carga =
      pedido === 'biblioteca' && !Biblioteca
        ? cargarBiblioteca().then((m) => {
            Biblioteca = m.default;
          })
        : pedido === 'perfil' && !Perfil
          ? cargarPerfil().then((m) => {
              Perfil = m.default;
            })
          : pedido === 'lector' && !Lector
            ? cargarLector().then((m) => {
                Lector = m.default;
              })
            : pedido === 'buscar' && !Buscador
              ? cargarBuscador().then((m) => {
                  Buscador = m.default;
                })
              : pedido === 'estudio' && !Estudio
                ? cargarEstudio().then((m) => {
                    Estudio = m.default;
                  })
                : pedido === 'audiolibros' && !Audiolibros
                  ? cargarAudiolibros().then(conAudiolibros)
                  : pedido === 'ajustes' && !Ajustes
                    ? cargarAjustes().then((m) => {
                        Ajustes = m.default;
                      })
                    : null;
    if (carga) {
      void carga
        .then(() => {
          if (vigente) destinoContenido = pedido;
        })
        .catch((fallo) => {
          if (vigente) {
            destino = destinoContenido;
            avisarDeFallo(fallo);
          }
        });
    } else destinoContenido = pedido;
    return () => {
      vigente = false;
    };
  });

  let destinoAntesDeBuscar = $state<Destino>('inicio');
  let plegada = $state(vistasGuardadas.plegada ?? false);
  let plegadaEnLector = $state(true);
  $effect(() => {
    if (destino === 'lector') plegadaEnLector = true;
  });
  /** Lo que la barra está pintando; durante el cambio va detrás de `plegada`. */
  let plegadaVisible = $state(vistasGuardadas.plegada ?? false);
  let menuAbierto = $state<'importar' | 'dispositivos' | 'audiolibros' | null>(null);
  /** Lo escrito en la búsqueda de la barra superior. Sobrevive a cerrar los resultados. */
  let consultaGlobal = $state('');
  /** La sección abierta de Ajustes, para poder llevar a una desde fuera. */
  let seccionDeAjustes = $state<SeccionDeAjustes>(
    /^[a-z]{3,20}$/.test(vistasGuardadas.seccionDeAjustes ?? '')
      ? (vistasGuardadas.seccionDeAjustes as SeccionDeAjustes)
      : 'apariencia'
  );

  /*
   * Las colecciones del usuario. Se piden al arrancar con lo demás: son
   * pocas, y la ficha las necesita en cuanto se elige una obra.
   */
  let colecciones = $state<CollectionSummary[]>([]);
  /** La colección que filtra la biblioteca, para marcarla y nombrarla. */
  let coleccionActiva = $state<CollectionSummary | null>(
    vistasGuardadas.coleccion
      ? ({ ...vistasGuardadas.coleccion, members: 0 } as CollectionSummary)
      : null
  );
  /** En qué colecciones está la obra enfocada. */
  let enColecciones = $state<string[]>([]);

  /**
   * Abre o cierra un menú de la barra.
   *
   * Cerrar solo cierra **si es el que está abierto**. Pulsar Importar con
   * Colecciones abierto dispara las dos cosas en el mismo clic —Importar se abre,
   * y Colecciones se entera de que se ha pulsado fuera—, y sin esta comprobación
   * el cierre de la segunda deshacía la apertura de la primera.
   */
  function alternarMenu(cual: NonNullable<typeof menuAbierto>, abierto: boolean) {
    if (abierto) menuAbierto = cual;
    else if (menuAbierto === cual) menuAbierto = null;
  }

  // Cambiar de destino cierra los menús: lo que se abrió para otra pantalla no
  // tiene nada que decir en esta.
  $effect(() => {
    void destino;
    menuAbierto = null;
  });
  /** Avance de la importación en curso. Nulo cuando no hay ninguna. */
  /** La obra que el foco de la biblioteca tiene encima, para su ficha. */
  let enfocada = $state<BrowseItem | null>(null);
  /** El libro elegido para preparar su audio desde su ficha, esté abierto o no. */
  let libroParaAudio = $state<{ editionId: string; title: string } | null>(null);
  // Al abrir otro libro, el preparador vuelve a ser del que se lee.
  $effect(() => {
    void sesion?.editionId;
    libroParaAudio = null;
  });

  let avanceImportacion = $state<{
    processed: number;
    imported: number;
    skipped: number;
    rejected: number;
    duplicates: number;
    total: number;
  } | null>(null);

  /** La sesión sobrevive a cambiar de destino: eso es la regla 2 de ADR-013. */
  let sesion = $state<SessionInfo | null>(null);

  /**
   * Por dónde va cada documento abierto, para volver ahí al volver al lector.
   *
   * El lector no se cierra al ir a otro destino, pero su vista se desmonta; sin
   * esto, al volver empezaba donde estaba el libro al abrirlo. No es
   * reactivo a propósito: se lee al montar la vista y nada más.
   */
  const ultimaPosicion = new Map<string, Locator>();
  /** La segunda mitad de la vista dividida. Es otro lector, con su posición. */
  let sesionSecundaria = $state<SessionInfo | null>(null);
  let division = $state<Division>(DIVISION_INICIAL);
  /**
   * Ancho de la ventana, para decidir si la división se ofrece.
   *
   * Se observa aquí y no dentro de la carcasa porque quien decide qué comandos
   * existen es esta capa: la carcasa no sabe nada del lector.
   */
  let anchoDeLaVentana = $state(1440);
  const cabeDividir = $derived(cabeLaDivision(clasificarAncho(anchoDeLaVentana)));

  $effect(() => {
    const medir = () => (anchoDeLaVentana = globalThis.innerWidth ?? 1440);
    medir();
    globalThis.addEventListener?.('resize', medir);
    return () => globalThis.removeEventListener?.('resize', medir);
  });

  /**
   * Abre o cierra la vista dividida.
   *
   * Antes esto no existía: `alternarDivision` estaba escrita, probada y
   * exportada, y **no la llamaba nadie**. La tecla `D` y su botón estaban en la
   * barra y no hacían nada, así que la vista dividida no
   * se podía abrir por ningún camino. La única vía que la miraba era abrir un
   * segundo documento con la división ya activa, y nunca podía estarlo.
   */
  /**
   * Pasa el foco a la otra mitad, **si hay otra mitad**.
   *
   * Con la segunda vacía no se mueve: allí no hay lector que gobierne el
   * teclado, así que llevar el foco ahí dejaba la aplicación sin responder a
   * ninguna tecla hasta volver.
   */
  function cambiarDeMitad() {
    if (!division.activa || !sesionSecundaria) return;
    division = alternarFoco(division);
  }

  /** Lo que la carcasa hace cuando un lector cambia de modo o de panel. */
  function cambiarModo(
    suya: Mitad,
    lector: ReaderView | undefined,
    modo: { inmersivo: boolean; panel: PanelDelLector | null }
  ) {
    inmersivo = modo.inmersivo;
    suya.panel = modo.panel;
    // También al abrir la voz, que es donde está preparar el capítulo: si no, preparaba
    // el de la última vez que se abrió Estudiar con IA.
    if (modo.panel === 'estudio' || modo.panel === 'voz') {
      void lector?.paraEstudiar().then((v) => (suya.paraEstudiar = v));
    }
    // Al cerrar el panel se olvida a quién se había señalado: si no, volver a pulsar la
    // misma marca no cambiaría el valor y no movería nada.
    if (modo.panel !== 'anotaciones') suya.senalada = null;
  }

  function consultar(suya: Mitad, nueva: EstadoDeConsulta) {
    suya.consulta = nueva;
    if (nueva.cargando) suya.palabraPedida = null;
    // Una consulta con respuesta deja la palabra apuntada en el vocabulario: se relee
    // para que Estudio no enseñe una cuenta vieja.
    else if (nueva.resultado && nueva.resultado.entries.length > 0) void refrescarVocabulario();
  }

  function alternarLaDivision() {
    if (!division.activa && !cabeDividir) return;
    division = alternarDivision(division);
    // Cerrarla suelta el documento de la derecha: dejarlo abierto en el runtime
    // mientras no se ve es progreso que nadie está moviendo.
    if (!division.activa && sesionSecundaria) {
      const abierto = sesionSecundaria.fileId;
      if (audioEnLaSecundaria) reproductor?.parar();
      sesionSecundaria = null;
      segunda = mitadVacia();
      void closeDocument(abierto).catch(avisarDeFallo);
    }
  }
  /**
   * Lo que un lector y sus paneles comparten. Vive aquí porque los paneles son una zona
   * de la carcasa y el lector es otra. Hay uno por mitad de la vista dividida: con uno
   * solo, los paneles de la derecha se abrían con el libro de la izquierda, o ni eso.
   */
  interface Mitad {
    /** El panel abierto. Lo decide el lector; aquí solo se refleja. */
    panel: PanelDelLector | null;
    /** A dónde se le pide que vaya. */
    objetivo: Locator | null;
    /** Las anotaciones de su documento, en orden de lectura. */
    anotaciones: OutlineEntry[];
    /**
     * Las marcas que el runtime colocó y la página no pudo pintar, que **no es lo mismo
     * que una perdida**: callarlo haría que "no la veo" y "no existe" se parecieran.
     */
    sinPintar: Set<string>;
    sinSoporteDeMarcas: boolean;
    /** Anotación señalada en la página, para abrir el panel justo en ella. */
    senalada: string | null;
    /** Lo que el panel de consulta enseña. `null` si no se ha consultado nada. */
    consulta: EstadoDeConsulta | null;
    /**
     * Palabra que el panel pide consultar. Se vacía en cuanto el lector la consulta: si
     * no, volver a elegir la misma no cambiaría el valor y no pasaría nada.
     */
    palabraPedida: string | null;
    /** Dónde se estaba y qué había seleccionado al abrir el panel de estudio o de voz. */
    paraEstudiar: Awaited<ReturnType<ReaderView['paraEstudiar']>> | null;
  }

  const mitadVacia = (): Mitad => ({
    panel: null,
    objetivo: null,
    anotaciones: [],
    sinPintar: new Set(),
    sinSoporteDeMarcas: false,
    senalada: null,
    consulta: null,
    palabraPedida: null,
    paraEstudiar: null
  });
  let primera = $state(mitadVacia());
  let segunda = $state(mitadVacia());
  /**
   * El lector principal, para poder pedirle que cierre su panel.
   *
   * El estado del panel es **suyo**, no de la carcasa: aquí solo se refleja para
   * saber cuál pintar. Cerrarlo desde aquí sin decírselo dejaba el panel cerrado
   * y su botón de la barra marcado como abierto.
   */
  let lectorPrincipal = $state<ReaderView | undefined>();
  let lectorSecundario = $state<ReaderView | undefined>();
  /** De quién son los paneles y la voz ahora: de la mitad que tiene el foco. */
  const enLaSecundaria = $derived(
    division.activa && division.foco === 'secundaria' && sesionSecundaria !== null
  );
  const mitad = $derived(enLaSecundaria ? segunda : primera);
  const sesionEnFoco = $derived(enLaSecundaria ? sesionSecundaria : sesion);
  const lectorEnFoco = $derived(enLaSecundaria ? lectorSecundario : lectorPrincipal);
  let mostrarSolicitudHub = $state(false);
  let ubicacionActual = $state<Locator | null>(null);
  /**
   * Por dónde va el libro abierto, para los paneles que lo enseñan. `ultimaPosicion` no avisa
   * al cambiar, a propósito: es de donde parte el lector al montarse. Lo que avisa es
   * `ubicacionActual`, que se mueve con ella.
   */
  let ubicacionSecundaria = $state<Locator | null>(null);
  const dondeVa = $derived.by(() => {
    void ubicacionActual;
    void ubicacionSecundaria;
    return sesionEnFoco ? (ultimaPosicion.get(sesionEnFoco.fileId) ?? null) : null;
  });
  let resumenPosicion = $state<{
    capitulo: string | null;
    porcentaje: number | null;
    datos: DatosDePosicion;
    componer: (datos: DatosDePosicion, t: EtiquetasDePosicion) => string | null;
  } | null>(null);
  // Se compone aquí, con los textos vigentes: cambiar de idioma con un libro
  // abierto traduce la barra al momento, aunque el lector no esté a la vista.
  const detallePosicion = $derived.by(() =>
    resumenPosicion ? resumenPosicion.componer(resumenPosicion.datos, T.lector) : null
  );
  /** El nombre del teléfono que maneja el lector con Leer en el PC, o nulo. */
  let controladoDesde = $state<string | null>(null);

  /**
   * Si hay quien genere las funciones de estudio. Sin eso el lector no
   * ofrece estudiar: la IA es opcional y no se anuncia.
   */
  let hayIaParaEstudiar = $state(false);

  let narradorInstancia = $state<typeof tipoNarrador | null>(null);

  /**
   * El reproductor de lo preparado. Vive aquí y no en el panel de
   * voz, que es momentáneo: dentro del panel dejaría de sonar al tocar el texto.
   * Mueve el lector al fragmento que suena, y para la narración en vivo al empezar.
   */
  let reproductor = $state<ReproductorDePreparado | null>(null);
  /** Si lo preparado que suena es del libro de la segunda mitad. */
  let audioEnLaSecundaria = $state(false);
  let pistaVista: ReproductorDePreparado['preparado'] = null;

  /** Con qué se lee en voz alta, según las preferencias. */
  const conQueLeer = () => ({
    interfaz: idiomaActual(),
    guardada: texto('voice_name') || null,
    locutores: texto('announcer_voices'),
    proveedor: texto('voice_provider', 'local'),
    // Sin anfitrión no hay servicio, y el panel lo dice en lugar de ofrecer
    // botones que no harían nada.
    hayServicio: texto('speech_host').trim().length > 0
  });

  /**
   * La voz con la que se prepara el audio. Con los locutores no se manda ninguna: el
   * runtime elige la que corresponde al idioma de cada libro.
   */
  const vozParaPreparar = () =>
    texto('voice_provider') === 'neural' ? texto('voice_name') || null : null;

  async function asegurarVoz(): Promise<{
    narrador: typeof tipoNarrador;
    reproductor: ReproductorDePreparado;
  }> {
    if (!narradorInstancia) {
      const { narrador } = await cargarVoz();
      narradorInstancia = narrador;
      narrador.preferir(conQueLeer());
    }
    if (!reproductor) {
      const { ReproductorDePreparado: Ctor } = await cargarReproductor();
      const nuevo = new Ctor(
        (locator) => ((audioEnLaSecundaria ? segunda : primera).objetivo = locator),
        () => {
          narradorInstancia?.parar();
          // Un audio es de la mitad en la que se empezó, y seguir tras una pausa no lo cambia.
          if (nuevo.preparado !== pistaVista) audioEnLaSecundaria = enLaSecundaria;
          pistaVista = nuevo.preparado;
        }
      );
      reproductor = nuevo;
    }
    return { narrador: narradorInstancia, reproductor };
  }

  // Lo preparado suena a la misma velocidad que se eligió para la voz.
  $effect(() => {
    reproductor?.fijarVelocidad(narradorInstancia?.estado.velocidad ?? 1);
  });

  async function refrescarIaParaEstudiar() {
    try {
      hayIaParaEstudiar = (await studyAvailability()).ready;
    } catch {
      hayIaParaEstudiar = false;
    }
  }

  $effect(() => {
    if (sesion?.fileId) void refrescarIaParaEstudiar();
  });
  let inmersivo = $state(false);

  // Estudio: vocabulario conservado y sincronizado.
  let vocabulario = $state<VocabularyItem[]>([]);
  /**
   * Los tableros de notas.
   *
   * Un tablero es una **vista** sobre las notas que ya hay: crearlo y borrarlo
   * no toca ninguna.
   */
  let tableros = $state<Board[]>([]);
  let tableroActivo = $state<string | null>(null);
  let columnasDelTablero = $state<BoardColumn[]>([]);
  let limitesDelTablero = $state<BoardLimits>({ columns: 8, cards: 120 });
  /** Cuántas anotaciones hay de cada clase, para no ofrecer filtros vacíos. */
  let cuentasDeAnotaciones = $state<AnnotationCounts | null>(null);

  /*
   * Cuántas filas se piden de cada lista de Estudio.
   *
   * Crecen de página en página cuando alguien pulsa "Cargar Más", y no se
   * reinician al refrescar: quien ha pedido ver doscientas notas no quiere que
   * borrar una lo devuelva a cincuenta. La regla 1 del contrato de carga no
   * prohíbe llegar a doscientas, prohíbe **pedirlas sin haberlas pedido**: lo
   * que no puede haber es una consulta cuyo tamaño lo decida la biblioteca.
   */
  let limiteNotas = $state(POR_PAGINA);
  let limiteAnotaciones = $state(POR_PAGINA);
  let limiteVocabulario = $state(POR_PAGINA);
  let limiteTableros = $state(POR_PAGINA);

  /**
   * Si una lista puede tener más de lo que trajo.
   *
   * Se deduce de que venga llena, sin preguntarle al runtime cuántas hay: un
   * `COUNT(*)` por página es justo lo que J8 desaconseja. El caso en que el
   * total es exactamente el límite ofrece un botón que no trae nada, y se
   * corrige solo en cuanto se pulsa.
   */
  const hayMas = (cuantas: number, limite: number) => cuantas >= limite;

  /** Relee las notas con el límite puesto. */
  async function refrescarNotas() {
    notas = await listNotes(limiteNotas);
  }

  async function refrescarTableros() {
    tableros = await tablerosIpc(limiteTableros);
    // Si el que estaba abierto ya no está -se borró-, se cierra en lugar de
    // dejar un tablero que señala a algo que no existe.
    if (tableroActivo && !tableros.some((t) => t.id === tableroActivo)) {
      tableroActivo = null;
      columnasDelTablero = [];
    }
  }

  async function abrirTablero(id: string) {
    try {
      tableroActivo = id;
      columnasDelTablero = await columnasDeTablero(id);
    } catch (e) {
      avisarDeFallo(e);
    }
  }
  // Red: lo autorizado y lo que ha salido, y qué se envía al consultar
  //. El texto lo dice el runtime, donde vive junto al propósito.
  let red = $state<NetworkReport | null>(null);

  /** Los modelos de IA del catálogo y su instalación. */
  let modelosDeIa = $state<AiModels | null>(null);
  let avanceDeModelo = $state<AiInstallProgress | null>(null);
  /** La red de distribución a la que la descarga necesita salir, si falta su permiso. */
  let modeloPideAutorizar = $state<string | null>(null);
  /** De qué modelo era esa descarga, para seguirla al autorizar. */
  let modeloQueEspera = $state<string | null>(null);
  let falloDeModelo = $state<string | null>(null);

  /**
   * El proveedor de IA externo: su estado, la última prueba y lo que se
   * le ha enviado. La prueba guarda el mensaje que se enseña antes del primer
   * envío, y se descarta al decidir.
   */
  let ia = $state<EstadoDeIa>({
    proveedor: null,
    prueba: null,
    probando: false,
    envios: [],
    reportes: []
  });
  let credencialDeVoz = $state<CredentialStatus | null>(null);
  /** A dónde saldría el texto con el servidor escrito, como lo entiende el runtime. */
  let puntoDeVoz = $state<string | null>(null);
  let queSeEnviaAlConsultar = $state<string | null>(null);

  // Completar la ficha desde un catálogo abierto. Vacío mientras nadie
  // lo pida: la consulta es explícita, nunca automática al importar.
  let candidatos = $state<MetadataCandidate[]>([]);
  let buscandoEnLinea = $state(false);
  let errorEnLinea = $state<string | null>(null);
  let propuestas = $state<MetadataSuggestion[]>([]);
  /**
   * Señal de recarga de la biblioteca.
   *
   * Un contador y no una bandera: hay que poder pedir dos recargas seguidas, y
   * una bandera que ya estaba a cierto no dispara nada la segunda vez.
   */
  let recargaDeBiblioteca = $state(0);

  let raices = $state<LibraryRootView[]>([]);
  let revisandoRaices = $state(false);
  let revisionDeRaices = $state<AvailabilityReport | null>(null);
  // Inicio
  let enCurso = $state<BrowsePage>(VACIA);
  let novedades = $state<BrowsePage>(VACIA);
  /** Las filas de Inicio de esta visita. */
  let filasDeInicio = $state<HomeRow[]>([]);
  /**
   * La semilla de la visita a Inicio.
   *
   * Cambia **al salir** de Inicio, no al entrar, y las filas de la visita
   * siguiente se piden en ese momento: al volver ya están, y la pantalla no se
   * rehace delante de quien la mira. Mientras se está en Inicio no cambia, así que
   * un refresco —terminar una importación, guardar un progreso— no baraja lo que se
   * está leyendo.
   */
  let semillaDeInicio = nuevaSemilla();
  let estabaEnInicio = true;
  let cifras = $state<Lectura | null>(null);
  /** Las materias con más obras, para la fila de Inicio que explora por ellas. */
  let materiasDeInicio = $state<Shelf[]>([]);

  // Estudio
  let notas = $state<Note[]>([]);
  let notaAbierta = $state<Note | null>(null);
  let retroenlaces = $state<Note[]>([]);
  let vistaDeEstudio = $state(vistasGuardadas.vistaDeEstudio ?? 'hoy');

  function estadoVistasActual() {
    return {
      destino: (DESTINOS_RESTAURABLES as readonly string[]).includes(destino)
        ? (destino as DestinoRestaurable)
        : undefined,
      pestanaBiblioteca,
      orden: consultaDeBiblioteca.sort,
      ascendente: consultaDeBiblioteca.ascending,
      filtro: consultaDeBiblioteca.filter,
      coleccion: coleccionActiva ? { id: coleccionActiva.id, name: coleccionActiva.name } : null,
      estanteria: estanteriaActiva
        ? {
            kind: estanteriaActiva.kind,
            key: estanteriaActiva.key,
            label: estanteriaActiva.label
          }
        : null,
      autor: autorAbierto ?? undefined,
      plegada,
      seccionDeAjustes,
      vistaDeEstudio,
      paginaDeBiblioteca,
      libroAbierto: destino === 'lector' && sesion ? sesion.fileId : undefined
    };
  }

  // Se guarda en cuanto cambia cualquiera de estas piezas; las búsquedas no.
  $effect(() => {
    guardarEstadoVistas(estadoVistasActual());
  });

  // Cada vista vuelve al desplazamiento en que se dejó (`desplazamientoVistas.ts`).
  $effect(() => {
    const vista = destinoContenido;
    void tick()
      .then(() => import('$core/desplazamientoVistas'))
      .then((m) =>
        m.mostrarVista((DESTINOS_RESTAURABLES as readonly string[]).includes(vista) ? vista : null)
      );
  });
  /**
   * Anotaciones de toda la biblioteca.
   *
   * Es el otro alcance del mismo dato que pinta el panel del lector: allí, las
   * del documento abierto; aquí, las de todos. Se piden aparte porque la
   * consulta es otra, no porque sean otra cosa.
   */
  let anotacionesDeLaBiblioteca = $state<LibraryAnnotation[]>([]);
  let anotacionAbiertaEnEstudio = $state<LibraryAnnotation | null>(null);
  let palabraAbiertaEnEstudio = $state<VocabularyItem | null>(null);

  /**
   * Diagnóstico preparado, o nulo si no se ha pedido.
   *
   * No se prepara al abrir el panel: prepararlo lee el registro del disco, y
   * quien mira el estado de los componentes no está pidiendo eso. Se prepara
   * cuando alguien lo pide, y entonces se enseña **antes** de guardarlo.
   */
  let diagnostico = $state<DiagnosticsPackage | null>(null);

  /**
   * Qué pasó al abrir la biblioteca, si hubo que recuperarla.
   *
   * Se pregunta una sola vez al arrancar. Cuando trae algo hay que **decirlo**:
   * la biblioteca está vacía y el usuario no lo pidió, y una biblioteca vacía sin
   * explicación es la pérdida silenciosa que el producto existe para impedir.
   */
  let recuperacion = $state<RecoveryReport | null>(null);
  let diagnosticoGuardado = $state(false);
  let claseDeAnotacion = $state<AnnotationKind | null>(null);

  const composicion = $derived(composicionDe(preferencias));

  // Lo que el runtime confirma gana a la caché de arranque: regla 2 de ADR-010.
  // Sin esto, cambiar el idioma se guardaba en la base y no cambiaba nada de lo
  // que se ve hasta el siguiente arranque, que es la peor versión de un ajuste.
  $effect(() => {
    const elegido = preferencias.find((p) => p.key === 'language')?.value;
    if (typeof elegido !== 'string') return;
    // El diccionario puede tener que cargarse, y el atributo cambia con el texto y
    // no antes: el lector de pantalla leería español con la pronunciación inglesa.
    void usarIdioma(elegido).then(() => {
      document.documentElement.lang = idiomaActual();
    });
  });

  /*
   * Un cambio de preferencia se ve al instante. Nunca hay que reiniciar.
   *
   * `+layout.svelte` pinta la apariencia una vez desde la caché de arranque,
   * para que no haya destello mientras SQLite responde. A partir de ahí manda
   * esto: lo que el runtime confirmó. Sin este efecto, elegir un tema lo
   * guardaba en la base y no cambiaba nada de lo que se ve, que es la peor
   * versión de un ajuste: parece que funciona y no funciona.
   */
  let oscuroDelSistema = $state(elSistemaPrefiereOscuro());

  $effect(() => {
    const valores = Object.fromEntries(preferencias.map((p) => [p.key, p.value]));
    void aplicarApariencia(document.documentElement, leerApariencia(valores), oscuroDelSistema);
  });

  // Y si el tema es el del sistema, cambiarlo en el sistema también se ve al
  // instante: preguntarlo solo al arrancar dejaría la aplicación en claro toda
  // la noche.
  $effect(() => {
    const consulta = globalThis.matchMedia?.('(prefers-color-scheme: dark)');
    if (!consulta) return;

    oscuroDelSistema = consulta.matches;
    const alCambiar = () => (oscuroDelSistema = consulta.matches);
    consulta.addEventListener('change', alCambiar);
    return () => consulta.removeEventListener('change', alCambiar);
  });

  const contexto = $derived<ContextoDeNavegacion>({
    hayDocumentoAbierto: sesion !== null
    // Descubrir aparece en cuanto hay un catálogo, y no antes: un destino cuya
    // única pantalla es un formulario de configuración es la regla 5 de ADR-013
    // vista del otro lado. Los catálogos se añaden en Ajustes.
  });

  // Los nombres de los destinos salen del diccionario y no de una tabla escrita
  // aquí: la barra, la cabecera y el nombre accesible tienen que decir lo mismo,
  // y con dos tablas acabarían diciendo cosas distintas en algún idioma.
  const T = $derived(textos());
  const TITULOS = $derived({
    ...textos().destinos,
    lector: T.carcasa.lector
  } as Record<Destino, string>);
  const cifra = $derived(new Intl.NumberFormat(idiomaActual()));
  const cifraCorta = $derived(new Intl.NumberFormat(idiomaActual(), { notation: 'compact' }));
  /** Sin sitio para el texto de los botones de la barra: se quedan en su icono. */
  // Los menús de la barra pasan a icono hasta tener sitio de sobra: con cuatro
  // menús con nombre a 1100 px, el buscador se quedaba en "Busca" y no dejaba
  // ver lo que se escribía. Los 320 px son lo que ocupan los nombres.
  const barraEstrecha = $derived(anchoDeLaVentana < 920);
  let pantallaCompleta = $state(false);
  async function alternarPantallaCompleta() {
    const siguiente = !pantallaCompleta;
    pantallaCompleta = siguiente;
    try {
      await setFullscreen(siguiente);
    } catch {
      /* En pruebas web o gestores sin ventana nativa, mantenemos el estado local sin fallar. */
    }
  }
  /** Cómo va el índice de la biblioteca entera, para su tarjeta. */
  const indiceDeLaTarjeta = $derived.by(() => {
    if (!avanceDelIndice || avanceDelIndice.pending === 0) return null;
    // Cuánto de la biblioteca se puede buscar, contado en la base. Antes
    // salía de lo indexado en esta sesión más la cola, que sobre una biblioteca
    // indexada a medias en sesiones anteriores no era un porcentaje de nada.
    const { searchable, total, paused, pauseReason } = avanceDelIndice;
    return {
      total,
      hechas: searchable,
      fraccion: searchable / Math.max(1, total),
      paused,
      sinSitio: pauseReason === 'STORAGE_BUDGET_REACHED'
    };
  });

  /**
   * Lo que se hace con un fallo del runtime, en un solo sitio.
   *
   * Antes cada `catch` escribía en `error`, y `error` solo se pintaba **dentro
   * del panel de estado**, que a su vez solo aparece cuando algún componente
   * está en mal estado. El resultado medido: abrir un documento que falla,
   * guardar una nota que falla o importar una carpeta que falla dejaban la
   * pantalla idéntica a si hubiera ido bien. Ahora el fallo se ve siempre, y la
   * variable sigue existiendo para el panel de estado, que es donde se mira
   * cuando ya se sabe que algo va mal.
   *
   * El detalle es el **código canónico**, nunca `error.message`: en un `NbError`
   * el mensaje es el código, y el mensaje en palabras lo pone `mensajeDeError`.
   */
  function avisarDeFallo(causa: unknown): void {
    error = mensajeDeError(causa);
    notificar.error(error, codigoDeError(causa) ?? undefined);
  }

  onMount(() => {
    // Lo siguiente que se abre casi siempre es la biblioteca.
    setTimeout(() => {
      void cargarBiblioteca()
        .then((m) => {
          Biblioteca = m.default;
        })
        // Si falla, se vuelve a pedir al abrirla, que es donde se puede decir.
        .catch(() => {});
    }, 300);
    let unlisten: (() => void) | undefined;
    let unlistenImportacion: (() => void) | undefined;
    let unlistenFinal: (() => void) | undefined;
    let unlistenOrdenes: (() => void) | undefined;
    let unlistenControlador: (() => void) | undefined;
    let unlistenIndice: (() => void) | undefined;
    let unlistenCambios: (() => void) | undefined;
    let unlistenModelo: (() => void) | undefined;
    let unlistenModeloFinal: (() => void) | undefined;
    let unlistenHub: (() => void) | undefined;
    let unlistenSuite: (() => void) | undefined;

    void (async () => {
      try {
        // Si tarda más de un instante, se dice por qué: sin esto, una migración
        // sobre una biblioteca grande dejaba la carcasa vacía sin explicación.
        const aviso = setTimeout(() => (poniendoAlDia = true), 400);
        await esperarRuntime();
        clearTimeout(aviso);
        poniendoAlDia = false;
        report = await healthCheck();
        components = await componentStates();
        // Lo primero que hay que saber: si esta biblioteca es la tuya o una
        // vacía porque la tuya no se pudo abrir.
        recuperacion = await recoveryReport();
        preferencias = await cargarPreferencias();
        // Cómo se mira la biblioteca sale de las preferencias una sola vez: a
        // partir de ahí manda lo que se pulse, que además se guarda.
        porPaginaBiblioteca = numero('library_page_size', TAMANO_POR_DEFECTO);
        // Y el orden, que antes no se guardaba y volvía a "por
        // fecha" en cada arranque.
        const orden = ordenGuardado(texto('library_sort', 'addedAt:desc'));
        if (orden) consultaDeBiblioteca = { ...consultaDeBiblioteca, ...orden };
        const forma = texto('library_view', 'cuadricula');
        if (
          forma === 'cuadricula' ||
          forma === 'mosaico' ||
          forma === 'lista' ||
          forma === 'librero'
        ) {
          vistaBiblioteca = forma;
        }
        // Si se cerró leyendo, se vuelve al libro: el runtime lo abre en el
        // progreso guardado. Si ya no se puede abrir (archivo movido, volumen
        // desconectado), se queda en la vista de antes sin avisar de nada: no
        // es un fallo de lo que la persona acaba de pedir.
        const libro = vistasGuardadas.libroAbierto;
        if (libro && !sesion) {
          await Promise.all([cargarLector(), openDocument(libro)])
            .then(([modulo, abierta]) => {
              if (sesion) return;
              Lector = modulo.default;
              sesion = abierta;
              primera.objetivo = null;
              destino = 'lector';
              void ofrecerElTelefono(abierta);
            })
            .catch(() => {});
        }
        // Se publica Inicio después de resolver la reapertura para evitar mostrar
        // acciones de una vista que se va a desmontar durante el arranque.
        await refrescar();
        await refrescarImportaciones();
        // El audio preparado con una voz que una actualización retiró se borra
        // solo al arrancar; aquí se dice, una vez.
        const audioRetirado = await avisoDeAudioRetirado().catch(() => null);
        if (audioRetirado) notificar.informacion(T.avisos.audioRetirado, String(audioRetirado));
        // Se dice al arrancar, con un aviso que no interrumpe: la acción vive en
        // el panel de importar, que es donde importar tiene sentido, pero
        // enterarse no puede depender de abrirlo.
        if (importacionPendiente) notificar.informacion(T.avisos.importacionAMedias);
      } catch (e) {
        avisarDeFallo(e);
      }

      // Las suscripciones van dentro del intento: no poder escuchar el bus deja
      // la interfaz sin actualizarse sola, que es un modo degradado, pero un
      // rechazo sin capturar la dejaría con una promesa colgando y un error en
      // la consola que nadie sabría de dónde viene.
      try {
        unlisten = await onDomainEvent('ComponentStateChanged', ({ component, state }) => {
          components = components.map((c) => (c.component === component ? { ...c, state } : c));
        });

        // El avance lo escucha la aplicación y no el panel: un panel que se
        // suscribe por su cuenta deja de recibir avances en cuanto se cierra, y
        // cerrarlo no para la importación.
        unlistenImportacion = await onDomainEvent(
          'BulkImportProgress',
          ({ processed, imported, skipped, rejected, duplicates, total }) => {
            avanceImportacion = { processed, imported, skipped, rejected, duplicates, total };
          }
        );

        /*
         * El avance del índice se relee al moverse, con un freno: el runtime
         * publica un evento por documento, y repintar la tarjeta en cada uno
         * sería trabajo para enseñar lo mismo. Uno cada cuatro segundos basta
         * para que la cifra no se quede quieta toda la tarde.
         */
        let indiceProgramado = false;
        unlistenIndice = await onDomainEvent('IndexingProgress', () => {
          if (indiceProgramado) return;
          indiceProgramado = true;
          setTimeout(() => {
            indiceProgramado = false;
            void refrescarAvanceDelIndice();
          }, 4000);
        });

        /*
         * La descarga de un modelo, igual que la importación: la escucha la
         * aplicación y no Ajustes, porque salir de Ajustes no para la descarga y
         * volver tiene que encontrarla donde iba.
         */
        unlistenModelo = await onDomainEvent('AiModelProgress', ({ modelId, done, total }) => {
          avanceDeModelo = { modelId, done, total };
        });
        unlistenModeloFinal = await onDomainEvent('AiModelFinished', alTerminarUnModelo);

        // Leer en el PC: las órdenes del teléfono y quién lo maneja.
        // Abrir es de la carcasa, que monta el lector, y llega con el archivo ya
        // resuelto; lo demás entra por el registro de comandos del lector.
        unlistenOrdenes = await onDomainEvent('RemoteOrder', ({ order, fileId }) => {
          if (order.tipo === 'abrir') void abrirResultado(fileId);
          else if (destino === 'lector') lectorPrincipal?.ordenRemota(order);
        });
        unlistenControlador = await onDomainEvent(
          'RemoteControllerChanged',
          ({ deviceName }) => (controladoDesde = deviceName)
        );

        unlistenFinal = await onDomainEvent('BulkImportFinished', () => {
          avanceImportacion = null;
          notificar.exito(T.avisos.importacionTerminada);
          // Lo que la importación cambió en la biblioteca llega por `alCambiar`,
          // como cualquier otro cambio; aquí solo lo que es de la importación: el
          // informe guardado, que es el que sobrevive a cerrar el panel.
          void refrescarImportaciones();
        });

        /*
         * Lo que cambió, lo diga quien lo diga.
         *
         * Una sola suscripción para todo lo que se pinta: un documento importado,
         * un metadato corregido, una portada recuperada, un progreso guardado,
         * una colección tocada. Quien escribe es el
         * runtime y lo anuncia después de confirmar; aquí solo se decide qué
         * volver a leer. Ver `$core/vivo`.
         */
        unlistenCambios = await escucharCambios(alCambiar);
        hayBus = true;
        unlistenHub = await (
          await import('$core/enlace-hub')
        ).iniciarSolicitudHub(() => {
          mostrarSolicitudHub = true;
        });
        // Órdenes del tablero de NB Hub y resultados de Spotlight NB (contrato de la suite).
        unlistenSuite = await escucharEvento<PeticionSuite>('suite:peticion', (p) => {
          void atenderPeticionSuite(p);
        });
      } catch {
        // Sin bus, la interfaz responde igual a lo que el usuario hace; lo que
        // pierde es enterarse sola de lo que pasa por detrás.
      }
    })();

    // Volver a la ventana desde otra aplicación: el momento en que más probable es
    // que algo haya cambiado en el disco.
    const alVolverALaVentana = () => {
      // Volver a la ventana sí repasa siempre: es cuando alguien acaba de copiar
      // un libro con el explorador. El runtime frena dos seguidos.
      if (document.visibilityState === 'visible') void rescanRoots().catch(() => undefined);
    };
    window.addEventListener('focus', alVolverALaVentana);

    return () => {
      window.removeEventListener('focus', alVolverALaVentana);
      unlisten?.();
      unlistenImportacion?.();
      unlistenFinal?.();
      unlistenOrdenes?.();
      unlistenControlador?.();
      unlistenIndice?.();
      unlistenModelo?.();
      unlistenModeloFinal?.();
      unlistenCambios?.();
      unlistenHub?.();
      unlistenSuite?.();
    };
  });

  /** Atiende lo que pide NB Hub: abrir un libro, un pasaje o buscar en la biblioteca. */
  async function atenderPeticionSuite(p: PeticionSuite) {
    if (p.tipo === 'buscar') {
      if (destino !== 'buscar') destinoAntesDeBuscar = destino;
      consultaGlobal = p.texto;
      destino = 'buscar';
      return;
    }
    const { interpretarRutaSuite } = await import('$core/ipc/hub');
    const d = interpretarRutaSuite(p.ruta);
    if (!d) return;
    await abrirResultado(d.fileId, d.tipo === 'pasaje' ? (d.locator as Locator) : undefined);
  }

  /** Abre una estantería: es un filtro de la biblioteca, no otra pantalla. */
  function abrirEstanteria(estanteria: Shelf) {
    estanteriaActiva = estanteria;
    const filtro: BrowseFilter = { kind: estanteria.kind, value: estanteria.key };
    coleccionActiva = null;
    consultaDeBiblioteca = { ...consultaDeBiblioteca, filter: filtro };
    menuAbierto = null;
    pestanaBiblioteca = 'libros';
    destino = 'biblioteca';
  }

  /** Abre la página de un autor, como un artista en NB Sound. */
  function abrirAutor(nombre: string) {
    autorAbierto = nombre;
    menuAbierto = null;
    pestanaBiblioteca = 'autores';
    destino = 'biblioteca';
  }

  /** Vuelve a la biblioteca entera. */
  function quitarEstanteria() {
    estanteriaActiva = null;
    coleccionActiva = null;
    consultaDeBiblioteca = { ...consultaDeBiblioteca, filter: { kind: 'all' } };
  }

  async function refrescarColecciones() {
    try {
      colecciones = await coleccionesIpc();
      // Si la que filtraba ya no está —se borró—, la biblioteca vuelve a
      // enseñarlo todo en lugar de filtrar por algo que no existe.
      if (coleccionActiva) {
        const sigue = colecciones.find((c) => c.id === coleccionActiva?.id) ?? null;
        if (sigue) coleccionActiva = sigue;
        else quitarEstanteria();
      }
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  /** Abre una colección: es un filtro de la biblioteca, igual que una estantería. */
  function abrirColeccion(coleccion: CollectionSummary) {
    estanteriaActiva = null;
    coleccionActiva = coleccion;
    consultaDeBiblioteca = {
      ...consultaDeBiblioteca,
      filter: { kind: 'collection', value: coleccion.id }
    };
    menuAbierto = null;
    destino = 'biblioteca';
  }

  /** La ficha de una obra, que vive en la biblioteca: es el "Detalles" de Inicio. */
  function verFicha(item: BrowseItem) {
    enfocada = item;
    candidatos = [];
    errorEnLinea = null;
    void refrescarPropuestas(item.editionId);
    destino = 'biblioteca';
  }

  /** La biblioteca con lo empezado: el "Ver Todo" de lo que se está leyendo. */
  function verEmpezados() {
    estanteriaActiva = null;
    coleccionActiva = null;
    consultaDeBiblioteca = { ...consultaDeBiblioteca, filter: { kind: 'inProgress' } };
    destino = 'biblioteca';
  }

  async function crearColeccion(nombre: string) {
    try {
      await crearColeccionIpc(nombre);
      sinBus('colecciones');
      notificar.exito(T.avisos.coleccionCreada, nombre);
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  async function renombrarColeccion(id: string, nombre: string) {
    try {
      await renombrarColeccionIpc(id, nombre);
      sinBus('colecciones');
      notificar.exito(T.avisos.coleccionRenombrada, nombre);
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  async function borrarColeccion(id: string) {
    try {
      await borrarColeccionIpc(id);
      enColecciones = enColecciones.filter((c) => c !== id);
      sinBus('colecciones');
      notificar.exito(T.avisos.coleccionBorrada);
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  function seleccionarEstanteria(filtro: BrowseFilter, nombre: string) {
    estanteriaActiva = { kind: 'subject', key: filtro.kind, label: nombre, count: 0 };
    coleccionActiva = null;
    consultaDeBiblioteca = { ...consultaDeBiblioteca, filter: filtro, offset: 0 };
    paginaDeBiblioteca = 1;
    pestanaBiblioteca = 'libros';
    destino = 'biblioteca';
  }

  async function eliminarLote(editionIds: string[], incluirCopia: boolean) {
    if (editionIds.length === 0) return;
    try {
      if (sesion && editionIds.includes(sesion.editionId)) {
        await cerrarDocumento();
      }
      if (enfocada && editionIds.includes(enfocada.editionId)) {
        enfocada = null;
      }
      const res = await deleteDocuments(editionIds, incluirCopia);
      sinBus('obras');
      void refrescarFacetas();
      notificar.exito(T.biblioteca.eliminadosAviso.replace('{n}', String(res.deletedCount)));
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  async function limpiarDuplicados(incluirCopia: boolean) {
    try {
      const res = await cleanLibraryDuplicates(incluirCopia);
      if (res.editionsRemoved > 0) {
        enfocada = null;
        sinBus('obras');
        void refrescarFacetas();
        notificar.exito(
          T.biblioteca.duplicadosLimpiados
            .replace('{n}', String(res.editionsRemoved))
            .replace('{g}', String(res.groupsCleaned))
        );
      } else {
        notificar.informacion(T.biblioteca.sinDuplicadosLimpiar);
      }
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  /**
   * Pone o quita la obra enfocada de una colección.
   *
   * No se relee nada aquí: el runtime anuncia el cambio, y con él se releen la
   * pertenencia, el recuento y la biblioteca, que si está filtrando por esa
   * colección tiene que dejar de enseñar el libro que se quitó.
   */
  async function cambiarColeccion(coleccion: string, dentro: boolean) {
    const obra = enfocada;
    if (!obra) return;
    const nombre = colecciones.find((c) => c.id === coleccion)?.name ?? '';
    try {
      if (dentro) await anadirAColeccion(coleccion, [obra.editionId]);
      else await quitarDeColeccion(coleccion, obra.editionId);
      sinBus('colecciones');
      notificar.exito(dentro ? T.avisos.anadidoAColeccion : T.avisos.quitadoDeColeccion, nombre);
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  /**
   * Asigna colecciones desde la Biblioteca (lote, tarjeta, fila) o desde
   * «+ Añadir obras». Una sola escritura por colección con todas las obras; el
   * bus relee luego la ficha, los recuentos y la página.
   */
  async function asignarColecciones(ediciones: string[], anadir: string[], quitar: string[]) {
    try {
      for (const coleccion of anadir) await anadirAColeccion(coleccion, ediciones);
      for (const coleccion of quitar)
        for (const edicion of ediciones) await quitarDeColeccion(coleccion, edicion);
      sinBus('colecciones');
      const nombres = [...anadir, ...quitar]
        .map((id) => colecciones.find((c) => c.id === id)?.name)
        .filter(Boolean)
        .join(', ');
      notificar.exito(
        anadir.length > 0 ? T.avisos.anadidoAColeccion : T.avisos.quitadoDeColeccion,
        nombres
      );
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  async function crearColeccionYDevolver(nombre: string): Promise<CollectionSummary | null> {
    try {
      const nueva = await crearColeccionIpc(nombre);
      colecciones = [...colecciones, nueva];
      sinBus('colecciones');
      return nueva;
    } catch (e) {
      avisarDeFallo(e);
      return null;
    }
  }

  // La ficha dice en qué colecciones está la obra que se enfoca. La respuesta de
  // una obra que ya no está enfocada no pinta: sería la pertenencia de otra.
  $effect(() => {
    const edicion = enfocada?.editionId;
    // Y cuando cambian las colecciones, aunque la obra sea la misma.
    void versionDeColecciones;
    if (!edicion) {
      enColecciones = [];
      return;
    }
    coleccionesDeLaEdicion(edicion)
      .then((ids) => {
        if (enfocada?.editionId === edicion) enColecciones = ids;
      })
      .catch(() => (enColecciones = []));
  });

  /**
   * Si el bus respondió al suscribirse.
   *
   * Sin bus la interfaz no se entera de nada que pase por detrás, pero **sí de
   * lo que hace el propio usuario**: cada acción que escribe avisa entonces por su
   * cuenta con `sinBus`. Con bus no lo hace, y es a propósito: si lo hiciera
   * siempre, un anuncio que el runtime dejara de publicar no se notaría en ninguna
   * pantalla que el usuario toque, y el defecto aparecería solo con los cambios
   * que hacen otros.
   */
  let hayBus = false;

  /**
   * Repasar las carpetas referenciadas, como mucho cada dos minutos: cada
   * visita a Inicio o a la Biblioteca recorría las 19.350 carpetas de la
   * biblioteca real, y el runtime ya repasa por su cuenta cada pocos minutos.
   */
  const repasarRaices = espaciar(() => void rescanRoots().catch(() => undefined), 120_000);

  /** Inicio necesita releerse la próxima vez que se vea. */
  let inicioDesfasado = false;

  /**
   * Cuántas veces cambiaron las colecciones. Lo leen las pertenencias de la
   * obra enfocada, que dependen de las colecciones y no de la obra.
   */
  let versionDeColecciones = $state(0);

  /**
   * Relee lo que depende de lo que cambió.
   *
   * **Lo que se ve se relee ya; lo que no se ve, al volver a verse.** Mientras se
   * lee, el progreso se anuncia cada pocos segundos, y releer Inicio entero con
   * cada anuncio sería trabajo para una pantalla que nadie está mirando. Lo que
   * no se admite es que al volver enseñe la cifra de antes: por eso se apunta
   * como desfasada, y se relee al entrar.
   */
  function alCambiar(cambios: Cambios) {
    const { temas } = cambios;

    if (cambios.portadasRecuperadas) {
      refrescarPortadas();
    } else if (temas.has('obras')) {
      for (const edicion of cambios.ediciones) refrescarPortada(edicion);
    }

    if (temas.has('progreso') && enfocada && cambios.progresos.has(enfocada.editionId)) {
      // La ficha enseña la barra de la obra enfocada: se mueve con el dato que
      // trae el anuncio, sin pedir nada.
      enfocada = { ...enfocada, progression: cambios.progresos.get(enfocada.editionId) ?? null };
    }

    if (temas.has('obras') || temas.has('progreso') || temas.has('colecciones')) {
      // La biblioteca solo vuelve a pedir si está montada; si no, al montarse ya
      // pide la página entera.
      // También al recuperar portadas: la página que se está viendo se pidió sin ellas, y
      // no basta con cambiar la dirección de unas imágenes que no llegó a pintar.
      recargaDeBiblioteca += 1;
      if (destino === 'inicio') void refrescarInicio();
      else inicioDesfasado = true;
    }
    if (temas.has('obras') && destino === 'biblioteca') void refrescarFacetas();
    if (temas.has('colecciones')) {
      versionDeColecciones += 1;
      void refrescarColecciones();
    }
  }

  /**
   * Avisa de un cambio propio cuando no hay bus que lo anuncie. Ver `hayBus`.
   */
  function sinBus(tema: Tema) {
    if (hayBus) return;
    alCambiar({
      temas: new Set([tema]),
      ediciones: new Set(),
      progresos: new Map(),
      portadasRecuperadas: false
    });
  }

  /*
   * Dejar de ver el lector con el libro abierto escribe por dónde se iba.
   *
   * El runtime agrupa las escrituras del progreso cada cinco segundos, y la última
   * posición se queda apuntada hasta el siguiente movimiento. Mientras se lee da
   * igual; quien va a la biblioteca a mitad de capítulo vería allí la barra de hace
   * un momento y en el lector la de ahora. Escribirla anuncia el progreso, y con
   * él se mueve la barra en todas partes.
   */
  let estabaEnElLector = false;
  $effect(() => {
    const enElLector = destino === 'lector';
    if (estabaEnElLector && !enElLector) {
      for (const abierta of [sesion, sesionSecundaria]) {
        if (abierta) void flushProgress(abierta.fileId).catch(() => undefined);
      }
    }
    estabaEnElLector = enElLector;
  });

  /*
   * Ajustes enseña dos registros que crecen desde el lector: lo enviado fuera
   * -una consulta en línea, un envío a un proveedor de IA- y lo marcado como
   * incorrecto. Nadie los anuncia porque solo se leen aquí, así que se releen al
   * entrar. Antes los ponía al día, sin que nadie lo hubiera decidido, la
   * recarga completa que se hacía al cerrar un documento.
   */
  $effect(() => {
    if (destino !== 'ajustes') return;
    void refrescarProveedorDeIa();
    void refrescarRed();
  });

  /*
   * Lo que cambió en las carpetas referenciadas se mira al volver a la ventana y
   * al entrar en la biblioteca o en Inicio: es cuando alguien que acaba de
   * copiar un libro con el explorador de archivos espera verlo. El runtime frena
   * los repasos seguidos, así que pedirlo en los dos momentos no cuesta dos.
   */
  $effect(() => {
    if (destino !== 'biblioteca' && destino !== 'inicio') return;
    repasarRaices();
  });

  // Volver a Inicio con algo desfasado lo relee al entrar.
  $effect(() => {
    if (destino !== 'inicio' || !inicioDesfasado) return;
    inicioDesfasado = false;
    void refrescarInicio();
  });

  /**
   * Lo que pinta Inicio, releído con **la misma semilla**: lo que cambia son las
   * cifras y las portadas, no qué filas salen. Barajar Inicio porque se guardó un
   * progreso sería rehacer la pantalla delante de quien la mira.
   */
  // Una relectura en marcha absorbe las que lleguen mientras dura.
  const refrescarInicio = coalescer(releerInicio, 1500);

  async function releerInicio() {
    try {
      // Por lo último que se leyó, no por lo más avanzado: "sigue leyendo" es
      // el libro de anoche, no el que va por el 90 % desde hace un año.
      let empezados = await browseLibrary({
        sort: 'lastRead',
        ascending: false,
        filter: { kind: 'inProgress' },
        offset: 0,
        limit: 12
      });
      if (empezados.total === 0) {
        // Lo recién abierto no llega al 1 % y no cuenta como empezado, pero
        // Inicio decía "todavía no has empezado ningún documento" justo encima de
        // una fila titulada "porque estás leyendo Hamlet". Se ofrece lo último
        // que se abrió.
        const ultimo = await browseLibrary({
          sort: 'lastRead',
          ascending: false,
          filter: { kind: 'all' },
          offset: 0,
          limit: 1
        });
        const abierto = ultimo.items[0];
        if (abierto && abierto.progression === 0) empezados = { total: 1, items: [abierto] };
      }
      enCurso = empezados;
      novedades = await browseLibrary({
        sort: 'addedAt',
        ascending: false,
        filter: { kind: 'all' },
        offset: 0,
        limit: 12
      });
      await cargarFilasDeInicio();
      cifras = await readingStats();
    } catch {
      // Se queda lo que había: una cifra de hace un momento es mejor que una
      // pantalla vacía, y el siguiente anuncio lo vuelve a intentar.
    }
    try {
      materiasDeInicio = (await libraryShelves({ kind: 'subject', search: '', limit: 6 })).shelves;
    } catch {
      // Sin materias, Inicio no pinta esa fila: no es motivo para dejar de pintar el resto.
      materiasDeInicio = [];
    }
  }

  /** Todo lo que Inicio y Biblioteca muestran, en una sola pasada. */
  async function refrescar() {
    await refrescarInicio();
    await refrescarNotas();
    // La rejilla la decide el runtime: la interfaz la pinta, no la elige.
    limitesDelTablero = await limitesDeTablero();
    await refrescarTableros();
    await refrescarColecciones();
    await refrescarVocabulario();
    await refrescarRed();
    await refrescarModelos();
    await refrescarProveedorDeIa();
    await refrescarCredencialDeVoz();
    await refrescarRaices();
    await refrescarAvanceDelIndice();
    try {
      queSeEnviaAlConsultar = await whatIsSent('lookup');
    } catch {
      // Sin el texto del runtime, el panel usa el suyo. Lo que no hace es
      // ofrecer el permiso sin decir qué sale.
      queSeEnviaAlConsultar = null;
    }
  }

  async function abrir(item: BrowseItem) {
    if (!item.fileId) return;
    // El lector se pide ya: carga mientras el runtime abre el documento, y no después.
    void cargarLector();
    try {
      // Con la división abierta y ya un documento en la izquierda, lo siguiente
      // que se abre va a la derecha: es lo que hace que comparar dos textos sea
      // abrir dos textos y no un procedimiento.
      if (division.activa && sesion) {
        sesionSecundaria = await openDocument(item.fileId);
        segunda = mitadVacia();
        void refrescarAnotaciones();
        division = abrirEnSecundaria(division, item.fileId);
      } else {
        sesion = await openDocument(item.fileId);
        // El salto pendiente era de otro documento. Sin soltarlo, abrir un libro
        // después de saltar a un resultado de búsqueda le aplicaba al nuevo la
        // posición del anterior: un PDF se abría en la página 11 con el rótulo
        // "Sección 6" del libro de antes.
        primera.objetivo = null;
        void ofrecerElTelefono(sesion);
      }
      destino = 'lector';
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  /**
   * Si un teléfono va más adelante en el libro que se acaba de abrir, lo dice y
   * ofrece saltar. Cada dispositivo guarda su posición y ninguna pisa a la otra,
   * así que se pregunta en lugar de mover la lectura (ADR-016).
   */
  async function ofrecerElTelefono(abierta: SessionInfo) {
    const otra = await mobilePosition(abierta.editionId).catch(() => null);
    if (!otra || sesion?.fileId !== abierta.fileId) return;
    notificar.ofrecer(
      T.avisos.telefonoAdelante
        .replace('{nombre}', otra.nombre)
        .replace('{p}', String(porcentajeLeido(otra.progresion) ?? 0)),
      {
        texto: T.avisos.irAhi,
        // El aviso puede seguir a la vista con otro libro ya abierto.
        hacer: () => {
          if (sesion?.fileId === abierta.fileId) primera.objetivo = otra.locator;
        }
      }
    );
  }

  function nuevaSemilla(): number {
    return Math.floor(Math.random() * 0x1_0000_0000);
  }

  async function cargarFilasDeInicio() {
    const semilla = semillaDeInicio;
    try {
      const filas = await homeRows(semilla);
      // La respuesta de una visita que ya no es la actual no pinta.
      if (semilla === semillaDeInicio) filasDeInicio = filas;
    } catch {
      // Sin filas, Inicio sigue teniendo la marquesina y lo empezado.
      if (semilla === semillaDeInicio) filasDeInicio = [];
    }
  }

  $effect(() => {
    const enInicio = destino === 'inicio';
    if (estabaEnInicio && !enInicio) {
      semillaDeInicio = nuevaSemilla();
      void cargarFilasDeInicio();
    }
    estabaEnInicio = enInicio;
  });

  /**
   * Recarga las anotaciones del documento abierto.
   *
   * Se pide siempre al runtime en lugar de retocar la lista en memoria: cada
   * llamada reancla, y una anotación puede cambiar de sitio o de aviso porque
   * cambió el documento, no porque el usuario la tocara. Mantener una copia
   * local sería una segunda verdad sobre dónde está cada cosa.
   */
  async function refrescarAnotaciones() {
    try {
      primera.anotaciones = sesion ? await annotationOutline(sesion.fileId) : [];
      segunda.anotaciones = sesionSecundaria
        ? await annotationOutline(sesionSecundaria.fileId)
        : [];
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  async function editarAnotacion(id: string, cuerpo: string | null) {
    try {
      // Lo que vuelve es la **sucesora**, con identificador nuevo: la anterior
      // queda dada de baja. Por eso se recarga la lista entera en lugar de
      // sustituir la fila, que dejaría a la vista apuntando a un identificador
      // que ya no está vivo.
      await editAnnotation(id, { body: cuerpo });
      await refrescarAnotaciones();
      notificar.exito(T.avisos.anotacionEditada);
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  async function borrarAnotacion(id: string) {
    try {
      await deleteAnnotation(id);
      await refrescarAnotaciones();
      notificar.exito(T.avisos.anotacionBorrada);
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  async function prepararDiagnostico() {
    diagnosticoGuardado = false;
    try {
      diagnostico = await diagnosticsPreview();
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  async function guardarElDiagnostico() {
    try {
      const nombre = `nb-books-diagnostico-${new Date().toISOString().slice(0, 10)}.json`;
      diagnosticoGuardado = await guardarDiagnostico(nombre, T.ajustes.guardarDiagnostico);
      if (diagnosticoGuardado) notificar.exito(T.avisos.diagnosticoGuardado);
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  let exportandoBiblioteca = $state(false);

  /**
   * Exporta la biblioteca entera a un archivo.
   *
   * Sobre una biblioteca grande tarda segundos, así que el botón dice que está en
   * ello y no se puede pedir dos veces: dos exportaciones a la vez escribirían
   * sobre el mismo archivo a medias.
   */
  async function exportarBiblioteca() {
    if (exportandoBiblioteca) return;
    exportandoBiblioteca = true;
    try {
      const nombre = `nb-books-biblioteca-${new Date().toISOString().slice(0, 10)}.json`;
      const documentos = await guardarBiblioteca(nombre, T.ajustes.exportarBoton);
      if (documentos !== null) notificar.exito(T.avisos.bibliotecaExportada, String(documentos));
    } catch (e) {
      avisarDeFallo(e);
    } finally {
      exportandoBiblioteca = false;
    }
  }

  /**
   * Sincroniza el estado local de la página tras un borrado en Ajustes.
   *
   * El runtime ya avisa por el bus de eventos, pero si había un libro o una nota
   * abiertos y se acaban de vaciar, la página los cierra en el acto para no dejar
   * una sesión apuntando a filas que ya no existen.
   */
  function trasBorrarDatos(alcance: 'historial' | 'anotaciones' | 'biblioteca') {
    if (alcance === 'anotaciones' || alcance === 'biblioteca') {
      notaAbierta = null;
      retroenlaces = [];
      primera.anotaciones = [];
      segunda.anotaciones = [];
      anotacionesDeLaBiblioteca = [];
      void refrescarNotas();
      void refrescarTableros();
    }
    if (alcance === 'biblioteca') {
      sesion = null;
      primera.objetivo = null;
      enfocada = null;
      vocabulario = [];
      revisionDeRaices = null;
      void refrescarRaices();
      sinBus('colecciones');
    }
    sinBus('obras');
  }

  async function refrescarAnotacionesDeLaBiblioteca() {
    try {
      anotacionesDeLaBiblioteca = await libraryAnnotations(
        claseDeAnotacion ?? undefined,
        limiteAnotaciones
      );
      cuentasDeAnotaciones = await cuentasDeAnotacionesIpc();
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  /*
   * Las cuentas de las pestañas se piden al entrar en Estudio, no al abrir cada
   * pestaña: si no, "Anotaciones" no diría cuántas hay hasta pulsarla, y
   * "Tarjetas" y "Conceptos" no lo dirían nunca.
   */
  let cuentasDeTarjetas = $state<StudyCounts | null>(null);
  $effect(() => {
    if (destino !== 'estudio') return;
    void (async () => {
      try {
        cuentasDeAnotaciones = await cuentasDeAnotacionesIpc();
        cuentasDeTarjetas = await cuentasDeEstudio();
        // Notas y tableros también se releen al entrar: pueden haber cambiado
        // fuera de Estudio (desde el lector), y lo que se
        // ve tiene que ser lo que hay sin reiniciar.
        await refrescarNotas();
        await refrescarTableros();
      } catch (e) {
        avisarDeFallo(e);
      }
    })();
  });

  // Se piden al entrar en Estudio y al cambiar el filtro, no al arrancar: en una
  // biblioteca con miles de anotaciones es una consulta que no hace falta hasta
  // que alguien va a mirarlas.
  $effect(() => {
    if (destino !== 'estudio' || vistaDeEstudio !== 'anotaciones') return;
    void claseDeAnotacion;
    void refrescarAnotacionesDeLaBiblioteca();
  });

  /**
   * Abre el documento de una anotación y lleva la lectura a su posición.
   *
   * El locator viaja entero, con sus selectores: el reanclaje se resuelve **al
   * abrir**, que es cuando hay documento contra el que resolverlo. Por eso la
   * lista de Estudio no promete una posición y esta función sí la alcanza.
   */
  async function saltarAAnotacion(anotacion: LibraryAnnotation) {
    if (!anotacion.fileId) return;
    void cargarLector();
    try {
      sesion = await openDocument(anotacion.fileId);
      primera.objetivo = anotacion.annotation.target;
      destino = 'lector';
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  /**
   * Abre lo que un resultado de búsqueda señala, y si trae posición, va a ella.
   *
   * # Por qué hace falta, y qué pasaba antes
   *
   * **Antes pulsar un resultado de búsqueda no abría nada.** El
   * resultado de catálogo llegaba aquí con su edición y esta función no
   * existía: el manejador ponía `destino = 'biblioteca'` y descartaba el
   * identificador con un `void`. Ir a la biblioteca sin llevar el libro es, para
   * quien pulsa, exactamente lo mismo que no hacer nada.
   *
   * Y el salto de texto tenía el defecto hermano: ponía el objetivo sin abrir el
   * documento, lo que solo funciona si ya está abierto **y es el mismo**. Con el
   * alcance de corpus los resultados vienen de toda la biblioteca, así que
   * saltaba en el libro equivocado o en ninguno.
   *
   * Los dos salen del mismo hueco: el resultado no traía su archivo. Ahora lo
   * trae, igual que ya lo traían una anotación, una palabra del vocabulario y
   * una recomendación, y este es el mismo camino que aquellas: abrir el
   * documento y, si hay locator, poner el objetivo.
   *
   * Sin archivo disponible no se hace nada: el botón no se ofrece, así que
   * llegar aquí sin él sería un defecto de la vista.
   */
  async function abrirResultado(fileId: string | null, locator?: Locator) {
    if (!fileId) return;
    void cargarLector();
    try {
      sesion = await openDocument(fileId);
      primera.objetivo = locator ?? null;
      destino = 'lector';
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  /**
   * Salta al punto exacto donde apareció una palabra.
   *
   * Es el mismo camino que el salto desde una anotación, y a propósito: los dos
   * abren el documento y ponen el objetivo, porque los dos anclan con un
   * Locator. Que sean el mismo camino es lo que hace que un cambio de tipografía
   * los afecte igual.
   */
  async function saltarAPalabra(palabra: VocabularyItem) {
    if (!palabra.fileId) return;
    void cargarLector();
    try {
      sesion = await openDocument(palabra.fileId);
      primera.objetivo = palabra.entry.locator;
      destino = 'lector';
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  /** Abre el libro en la fuente de algo guardado en Estudio. */
  async function abrirFuenteDeEstudio(fileId: string, locator: Locator) {
    void cargarLector();
    try {
      sesion = await openDocument(fileId);
      primera.objetivo = locator;
      destino = 'lector';
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  async function refrescarVocabulario() {
    try {
      vocabulario = await listVocabulary(limiteVocabulario);
    } catch {
      // Sin vocabulario, Estudio enseña la lista vacía con su explicación. No es
      // motivo para dejar de pintar el resto de la vista.
      vocabulario = [];
    }
  }

  /**
   * Si cabe guardar una clave y si el servidor configurado ya tiene una.
   *
   * Se vuelve a preguntar cada vez que cambia el servidor, porque la respuesta
   * depende de cuál sea: la clave está guardada **para un anfitrión**, así que
   * apuntar a otro sitio deja de tenerla, que es exactamente lo que se quiere.
   */
  async function refrescarCredencialDeVoz() {
    try {
      puntoDeVoz = await speechEndpoint();
    } catch {
      puntoDeVoz = null;
    }
    try {
      credencialDeVoz = await speechCredentialStatus();
    } catch {
      // Sin respuesta, Ajustes no ofrece guardar. Es el lado seguro: mejor no
      // ofrecer un campo que no sabemos si puede cumplir.
      credencialDeVoz = null;
    }
  }

  async function refrescarProveedorDeIa() {
    try {
      ia.proveedor = await aiProviderStatus();
      ia.envios = await aiSends(50);
      ia.reportes = await aiReports(50);
    } catch {
      // Sin estado, la sección no ofrece probar: es el lado seguro.
      ia.proveedor = null;
      ia.envios = [];
      ia.reportes = [];
    }
  }

  /**
   * Lo que se pide sobre el proveedor externo. Probar la primera vez **no envía
   * nada**: el runtime devuelve el mensaje que enviaría, y Ajustes lo enseña para
   * decidir. Autorizar se hace con ese mensaje delante, y entonces sale.
   */
  async function accionDeIa(accion: AccionDeIa, secreto = '') {
    const aviso = {
      guardarClave: T.avisos.credencialGuardada,
      borrarClave: T.avisos.credencialBorrada,
      borrarEnvios: T.avisos.enviosDeIaBorrados,
      borrarReportes: T.avisos.reportesDeIaBorrados
    }[accion as string];
    ia.prueba = null;
    if (accion === 'descartarPrueba') return;
    try {
      if (accion === 'autorizarYProbar') await allowAiProvider().then(refrescarRed);
      if (accion === 'guardarClave') await setAiCredential(secreto);
      if (accion === 'borrarClave') await clearAiCredential();
      if (accion === 'borrarEnvios') await clearAiSends();
      if (accion === 'borrarReportes') await clearAiReports();
      if (accion === 'exportarReportes') {
        const nombre = `nb-books-avisos-de-ia-${new Date().toISOString().slice(0, 10)}.json`;
        if (await guardarReportesDeIa(nombre, T.ajustes.guardarAvisosDeIa)) {
          notificar.exito(T.avisos.reportesDeIaGuardados);
        }
      }
      if (accion === 'probar' || accion === 'autorizarYProbar') {
        ia.probando = true;
        ia.prueba = await probeAiProvider();
      }
      await refrescarProveedorDeIa();
      if (aviso) notificar.exito(aviso);
    } catch (e) {
      avisarDeFallo(e);
    } finally {
      ia.probando = false;
    }
  }

  /** Quita un aviso suelto de los marcados como incorrectos. */
  async function quitarReporteDeIa(id: number) {
    try {
      await forgetAiReport(id);
      await refrescarProveedorDeIa();
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  async function refrescarModelos() {
    try {
      modelosDeIa = await aiModels();
    } catch {
      // Sin la lista, la sección enseña su explicación y no ofrece descargar.
      modelosDeIa = null;
    }
  }

  /**
   * Qué hacer cuando una descarga de modelo termina, sea como sea.
   *
   * Está aparte del registro del oyente porque son cinco desenlaces y el registro
   * ya tenía los suyos: juntos pasaban de lo que el proyecto admite en una sola
   * función, y una función que hace cinco cosas se lee peor que cinco líneas.
   */
  function alTerminarUnModelo({
    modelId,
    outcome,
    host,
    reasonCode
  }: {
    modelId: string;
    outcome: string;
    host: string | null;
    reasonCode: string | null;
  }) {
    avanceDeModelo = null;
    if (outcome === 'installed') notificar.exito(T.avisos.modeloInstalado);
    void narradorInstancia?.repasar();
    if (outcome === 'cancelled') notificar.informacion(T.avisos.modeloCancelado);
    if (outcome === 'needsConsent' && host) {
      modeloPideAutorizar = host;
      modeloQueEspera = modelId;
    }
    if (outcome === 'failed') falloDeModelo = reasonCode ?? 'INTERNAL';
    void refrescarModelos();
  }

  /**
   * Autoriza el anfitrión del catálogo y empieza a descargar.
   *
   * Se llega aquí **desde la confirmación**, que ya enseñó la licencia, de quién es
   * el modelo, a dónde se sale y qué se envía. Autorizar y descargar van juntos
   * porque son la misma decisión: nadie autoriza un anfitrión de modelos para otra
   * cosa que descargar uno.
   */
  async function descargarModelo(id: string, host: string) {
    falloDeModelo = null;
    modeloPideAutorizar = null;
    try {
      await allowModelHost(host);
      await installAiModel(id);
      await refrescarModelos();
      await refrescarRed();
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  /** Autoriza la red de distribución que pidió la descarga, y la sigue. */
  async function autorizarModeloYSeguir(host: string) {
    const id = modeloQueEspera;
    modeloPideAutorizar = null;
    modeloQueEspera = null;
    if (!id) return;
    try {
      await allowModelHost(host);
      await installAiModel(id);
      await refrescarModelos();
      await refrescarRed();
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  async function quitarModelo(id: string) {
    falloDeModelo = null;
    try {
      await uninstallAiModel(id);
      void narradorInstancia?.repasar();
      await refrescarModelos();
      notificar.exito(T.avisos.modeloQuitado);
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  async function refrescarRed() {
    try {
      red = await networkReport();
    } catch {
      // Sin informe, Ajustes enseña las listas vacías con su explicación. No es
      // motivo para dejar de pintar el resto.
      red = null;
    }
  }

  /**
   * Autoriza un destino que un proveedor de consulta pidió.
   *
   * El anfitrión es **el que vino en el omitido**: quien decide a dónde sale la
   * aplicación es el runtime, y al conceder comprueba que algún proveedor lo
   * reconoce como suyo.
   */
  async function autorizarFuncionDesdeAjustes(funcion: 'metadata' | 'lookup' | 'ai') {
    try {
      if (funcion === 'metadata') {
        await allowMetadataHost();
        notificar.exito(T.avisos.permisoConcedido, T.ficha.completar);
      } else if (funcion === 'lookup') {
        const host = `${idiomaActual()}.wikipedia.org`;
        await allowLookupHost(host);
        notificar.exito(T.avisos.permisoConcedido, host);
      } else {
        await allowAiProvider();
        notificar.exito(T.avisos.permisoConcedido, T.paneles.estudio);
      }
      await refrescarRed();
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  async function refrescarPropuestas(editionId: string) {
    try {
      propuestas = await pendingSuggestions(editionId);
    } catch {
      propuestas = [];
    }
  }

  /** Busca en el catálogo abierto candidatos para la obra enfocada. */
  async function buscarEnLinea() {
    if (!enfocada) return;
    buscandoEnLinea = true;
    errorEnLinea = null;
    candidatos = [];
    try {
      candidatos = await searchOnlineMetadata(enfocada.editionId);
    } catch (e) {
      // El código, no el mensaje: la ficha distingue "falta autorizar" de
      // "modo sin red" de "no respondió", y son tres textos con tres acciones.
      errorEnLinea = e instanceof Error && 'code' in e ? String(e.code) : 'NETWORK_FAILURE';
    } finally {
      buscandoEnLinea = false;
    }
  }

  /**
   * Aplica un candidato y, si trae portada, la descarga.
   *
   * La portada va aparte porque es **otro anfitrión y otro permiso**: pedir un
   * dato de texto y descargar una imagen no son la misma decisión, así que fallar
   * al traer la imagen no puede deshacer los metadatos que sí entraron.
   */
  async function aplicarCandidato(candidato: MetadataCandidate) {
    if (!enfocada) return;
    const editionId = enfocada.editionId;
    try {
      await applyOnlineMetadata(editionId, candidato);
      if (candidato.coverUrl) {
        try {
          await fetchOnlineCover(editionId, candidato.coverUrl);
        } catch {
          // Sin portada, la ficha se queda con la que tenía. No se avisa con un
          // error porque los metadatos sí entraron.
        }
      }
      candidatos = [];
      await refrescarPropuestas(editionId);
      // La biblioteca, Inicio y la ficha se releen con el anuncio del runtime.
      sinBus('obras');
      notificar.exito(T.avisos.fichaCompletada);
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  async function resolverPropuesta(id: string, aceptar: boolean) {
    const editionId = enfocada?.editionId;
    try {
      await (aceptar ? acceptSuggestion(id) : rejectSuggestion(id));
      if (editionId) await refrescarPropuestas(editionId);
      if (aceptar) sinBus('obras');
      notificar.exito(aceptar ? T.avisos.propuestaAceptada : T.avisos.propuestaRechazada);
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  /**
   * Guarda las anotaciones del documento abierto donde el usuario diga.
   *
   * El nombre por defecto sale del título de la sesión, no del identificador:
   * quien guarda un archivo lo va a buscar después por su nombre.
   */
  async function exportarAnotaciones(formato?: 'markdown' | 'text') {
    if (!sesionEnFoco) return;
    const extension = formato === 'markdown' ? 'md' : formato === 'text' ? 'txt' : 'json';
    try {
      const guardado = await guardarAnotaciones(
        sesionEnFoco.editionId,
        `${sesionEnFoco.title}.anotaciones.${extension}`,
        T.anotaciones.exportar,
        formato,
        idiomaActual()
      );
      if (guardado) notificar.exito(T.avisos.anotacionesGuardadas);
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  async function crearTablero(titulo: string, columnas: string[]) {
    try {
      const tablero = await crearTableroIpc(titulo, columnas);
      await refrescarTableros();
      await abrirTablero(tablero.id);
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  async function borrarTablero(id: string) {
    try {
      await borrarTableroIpc(id);
      await refrescarTableros();
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  /**
   * Todo lo que cambia un tablero devuelve sus columnas ya actualizadas.
   *
   * Así la interfaz no tiene que recomponer el tablero por su cuenta: una
   * segunda fuente de verdad sobre dónde está cada nota es exactamente lo que
   * acaba enseñando una cosa distinta de lo que hay guardado.
   */
  async function conElTablero(accion: (id: string) => Promise<BoardColumn[]>) {
    if (!tableroActivo) return;
    try {
      columnasDelTablero = await accion(tableroActivo);
      await refrescarTableros();
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  /**
   * Cómo está el índice de búsqueda del documento abierto.
   *
   * Se consulta al abrir y al pedir que se prepare, no en un temporizador: el
   * estado solo cambia por esas dos cosas, y sondear tendría a la aplicación
   * preguntando por algo que casi siempre es lo mismo.
   */
  let estadoDelIndice = $state<SearchStatus | null>(null);

  /**
   * Versiones anteriores de una anotación.
   *
   * Se piden al pulsar y no al seleccionar: son otra consulta, y la mayoría de
   * las anotaciones nunca se editaron. La lista se vacía al cambiar de anotación
   * para que no se enseñe el historial de la anterior.
   */
  let historialDeAnotacion = $state<Annotation[]>([]);

  /**
   * Los pasajes que cita la nota abierta, y las notas que citan la anotación
   * abierta.
   *
   * Son los dos lados del mismo enlace, y se piden por separado porque en
   * Estudio se mira uno u otro: quien tiene una nota abierta no está mirando una
   * anotación.
   */
  let pasajesCitados = $state<LibraryAnnotation[]>([]);
  let notasQueCitanLaAnotacion = $state<Note[]>([]);

  async function refrescarPasajes() {
    const nota = notaAbierta;
    if (!nota) {
      pasajesCitados = [];
      return;
    }
    try {
      pasajesCitados = await citedAnnotations(nota.id);
    } catch {
      pasajesCitados = [];
    }
  }

  async function refrescarNotasQueCitan() {
    const anotacion = anotacionAbiertaEnEstudio;
    if (!anotacion) {
      notasQueCitanLaAnotacion = [];
      return;
    }
    try {
      notasQueCitanLaAnotacion = await notesCiting(anotacion.annotation.id);
    } catch {
      notasQueCitanLaAnotacion = [];
    }
  }

  /**
   * Cita un pasaje en una nota.
   *
   * Se refrescan los dos lados: quien acaba de citar puede estar mirando
   * cualquiera de ellos, y uno que no se entera de lo que acaba de hacer parece
   * que no lo hizo.
   */
  async function citarPasaje(noteId: string, annotationId: string) {
    try {
      await citeAnnotation(noteId, annotationId);
      await refrescarNotasQueCitan();
      await refrescarPasajes();
      notificar.exito(T.avisos.pasajeCitado);
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  async function quitarPasaje(noteId: string, annotationId: string) {
    try {
      await unciteAnnotation(noteId, annotationId);
      await refrescarPasajes();
      await refrescarNotasQueCitan();
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  $effect(() => {
    void notaAbierta?.id;
    void refrescarPasajes();
  });

  $effect(() => {
    void anotacionAbiertaEnEstudio?.annotation.id;
    void refrescarNotasQueCitan();
  });

  async function verHistorial(id: string) {
    try {
      historialDeAnotacion = await annotationHistory(id);
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  $effect(() => {
    void anotacionAbiertaEnEstudio?.annotation.id;
    historialDeAnotacion = [];
  });

  async function refrescarEstadoDelIndice() {
    if (!sesion) {
      estadoDelIndice = null;
      return;
    }
    try {
      estadoDelIndice = await searchStatus(sesion.editionId);
    } catch {
      // Sin estado, el panel no avisa de nada, que es como estaba antes: no
      // poder decir cómo va el índice no es motivo para no dejar buscar.
      estadoDelIndice = null;
    }
  }

  /**
   * Cómo va la construcción del índice de toda la biblioteca.
   *
   * Es un dato de la biblioteca entera, no del documento abierto: por eso vive
   * en Ajustes y no en el panel de búsqueda, donde lo que importa es si **este**
   * libro se puede buscar ya.
   */
  let avanceDelIndice = $state<IndexingReport | null>(null);
  let indicePausado = $state(false);

  async function refrescarAvanceDelIndice() {
    try {
      avanceDelIndice = await indexingProgress();
    } catch {
      avanceDelIndice = null;
    }
  }

  /**
   * Rehace el índice de búsqueda entero.
   *
   * No hay nada que perder: el índice es caché y los documentos siguen donde
   * estaban. Lo que sí hay es tiempo, y por eso lo pide el usuario y no ocurre
   * solo: sobre una biblioteca de ciento cincuenta mil documentos son horas.
   */
  async function rehacerIndice() {
    try {
      const encoladas = await reindex();
      notificar.exito(T.avisos.indiceEncolado, `${encoladas}`);
      await refrescarAvanceDelIndice();
      await refrescarEstadoDelIndice();
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  /** Pausa o reanuda la indexación. Pausar no pierde lo ya indexado. */
  async function pausarIndice(pausado: boolean) {
    try {
      await setIndexingPaused(pausado);
      indicePausado = pausado;
      await refrescarAvanceDelIndice();
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  async function refrescarRaices() {
    try {
      raices = await libraryRoots();
    } catch {
      // Sin raíces que enseñar, la sección dice que no hay ninguna. No es un
      // fallo que merezca un aviso: los ajustes siguen sirviendo para el resto.
      raices = [];
    }
  }

  /**
   * Revisa dónde está cada archivo y enseña el recuento.
   *
   * Se pide, no se hace sola al abrir los ajustes: sobre una biblioteca de
   * ciento cincuenta mil archivos es trabajo de disco, y quien entra a cambiar
   * el tema no lo ha pedido.
   */
  async function revisarRaices() {
    revisandoRaices = true;
    try {
      revisionDeRaices = await refreshAvailability();
      await refrescarRaices();
      recargaDeBiblioteca += 1;
    } catch (e) {
      avisarDeFallo(e);
    } finally {
      revisandoRaices = false;
    }
  }

  /**
   * Reapunta una raíz a donde estén ahora sus archivos.
   *
   * La carpeta la elige el usuario en el diálogo del sistema, igual que al
   * importar: esta capa nunca escribe una ruta que no venga de un gesto suyo.
   */
  async function reapuntarRaiz(rootId: string) {
    const carpeta = await elegirCarpetaDeRaiz();
    if (!carpeta) return;
    revisandoRaices = true;
    try {
      revisionDeRaices = await relocateLibraryRoot(rootId, carpeta);
      await refrescarRaices();
      // La biblioteca vuelve a pedir su página: las obras que estaban ausentes
      // ya no lo están, y la rejilla seguiría enseñándolas como perdidas.
      recargaDeBiblioteca += 1;
      notificar.exito(T.avisos.raizReapuntada, `${revisionDeRaices.available}`);
    } catch (e) {
      avisarDeFallo(e);
    } finally {
      revisandoRaices = false;
    }
  }

  async function borrarAnotacionDeLaBiblioteca(id: string) {
    try {
      await deleteAnnotation(id);
      await refrescarAnotacionesDeLaBiblioteca();
      notificar.exito(T.avisos.anotacionBorrada);
      // La misma anotación puede estar en el panel del documento abierto: si no
      // se refresca, quedaría a la vista una que ya no existe.
      await refrescarAnotaciones();
    } catch (e) {
      avisarDeFallo(e);
    }
  }

  // Abrir otro documento trae otras anotaciones. La dependencia es el archivo y
  // no la sesión entera: la sesión se reemplaza también al guardar progreso, y
  // volver a pedir el panel en cada página sería una consulta por página.
  $effect(() => {
    const abierto = sesion?.fileId;
    if (!abierto || !sesion) {
      primera.anotaciones = [];
      ubicacionActual = null;
      resumenPosicion = null;
      return;
    }
    ubicacionActual = ultimaPosicion.get(abierto) ?? sesion.locator;
    void refrescarAnotaciones();
    // Y con otro documento, otro índice: el estado del anterior no dice nada
    // del nuevo, y dejarlo puesto avisaría de algo que no es de este libro.
    void refrescarEstadoDelIndice();
  });

  async function cerrarDocumento() {
    if (!sesion) return;
    // Lo primero, apuntar por dónde se va: cerrar con la cruz no pasa por el
    // comando `salir`, que era el único que lo hacía.
    await lectorPrincipal?.guardarPosicion();
    // Lo preparado es de este libro: cerrar el libro lo para y suelta su audio.
    // Y la narración del libro, que suena por el mismo reproductor.
    reproductor?.parar();
    narradorInstancia?.parar();
    const abierto = sesion.fileId;
    ultimaPosicion.delete(abierto);
    ubicacionActual = null;
    resumenPosicion = null;
    sesion = null;
    primera = mitadVacia();
    inmersivo = false;
    destino = destinoTrasCerrar(destino === 'buscar' ? destinoAntesDeBuscar : destino);
    // Cerrar no es opcional: es lo que vacía el progreso pendiente, y sin ello
    // el usuario vuelve unos segundos más atrás de donde lo dejó. Lo que eso
    // cambia en Inicio y en la biblioteca llega con el anuncio del progreso.
    await closeDocument(abierto);
    sinBus('progreso');
    // Sin aviso de "Documento cerrado": la vista ya cambió y decirlo además era
    // ruido que tapaba el texto de abajo.
  }

  async function cambiarComposicion(
    campo: keyof Composicion,
    valor: Composicion[keyof Composicion]
  ) {
    const siguiente = { ...composicion, [campo]: valor };
    await guardarPreferencia(CLAVES[campo], valorDe(campo, siguiente));

    // La alineación se escribe también en la clave antigua. Es lo que va en la
    // exportación y lo que lee una biblioteca de antes: dejarla atrás haría que
    // las dos dijeran cosas distintas sobre lo mismo.
    if (campo === 'alineacion') {
      await guardarPreferencia(CLAVE_JUSTIFICADO, siguiente.alineacion === 'justificado');
    }
  }

  async function guardarPreferencia(clave: string, valor: Setting['value']) {
    // Gana lo que responda el runtime, no lo que se creía estar escribiendo:
    // regla 2 de ADR-010.
    const guardada = await escribirPreferencia(clave, valor, preferencias);
    // Se reemplaza o se añade. Solo reemplazar perdía en silencio cualquier
    // preferencia que el runtime todavía no hubiera devuelto en el listado.
    preferencias = preferencias.some((p) => p.key === guardada.key)
      ? preferencias.map((p) => (p.key === guardada.key ? guardada : p))
      : [...preferencias, guardada];

    // Tres preferencias cambian lo que Ajustes está enseñando debajo: el
    // interruptor general y los dos servidores. Sin releer, el usuario apaga el
    // modo sin red y el registro de salidas sigue contando lo de antes.
    if (clave === 'offline_mode' || clave === 'translation_host' || clave === 'speech_host') {
      await refrescarRed();
      if (clave === 'offline_mode') recargaDeBiblioteca += 1;
    }
    if (clave === 'author_photos') {
      if (valor === true) await allowAuthorPhotos().catch(() => undefined);
      else await clearAuthorPhotos().catch(() => undefined);
      recargaDeBiblioteca += 1;
      await refrescarRed();
    }
    // Y la clave está guardada **para un anfitrión**: al apuntar a otro
    // servidor deja de haberla, y el campo tiene que decirlo en el momento y no
    // seguir enseñando "ya hay una" con la del servidor anterior.
    if (clave === 'speech_host') {
      await refrescarCredencialDeVoz();
    }
    // Cambiar el tope despierta al indexador; se relee para que Ajustes deje de
    // decir que se detuvo en cuanto vuelve a haber sitio.
    if (clave === 'derived_budget') {
      setTimeout(() => void refrescarAvanceDelIndice(), 1500);
    }
    // El presupuesto de la IA cambia lo que la sección enseña debajo: un tope de
    // memoria por debajo del modelo lo deja sin cargar, y eso lo dice el runtime.
    // El tope y los hilos cambian lo que la sección enseña debajo; el modelo elegido
    // cambia cuál dice que está en uso, y eso lo decide el runtime.
    if (clave === 'ai_threads' || clave === 'ai_memory_limit_mb' || clave === 'ai_model_local') {
      await refrescarModelos();
    }
    // Y el proveedor externo: cambiar la dirección cambia a quién se autorizó y de
    // quién es la clave, y una prueba de antes ya no dice nada del nuevo.
    if (clave === 'ai_provider' || clave === 'ai_host' || clave === 'ai_model') {
      ia.prueba = null;
      await refrescarProveedorDeIa();
    }
    if (clave.startsWith('ai_')) void refrescarIaParaEstudiar();
  }

  async function importar(ruta: string, copiar: boolean): Promise<ImportReport> {
    const informe = await importPath(ruta, copiar);
    if (informe.running) {
      // Una carpeta sigue en marcha: la biblioteca se refresca con el avance,
      // no al volver de la llamada, que devuelve enseguida a propósito.
      avanceImportacion = {
        processed: 0,
        imported: 0,
        skipped: 0,
        rejected: 0,
        duplicates: 0,
        total: 0
      };
    } else {
      // Un archivo suelto entra de una vez, y el runtime lo anuncia al confirmar.
      sinBus('obras');
    }
    return informe;
  }

  /** Relee qué quedó a medias y qué dejó fuera la última importación. */
  async function refrescarImportaciones() {
    importacionPendiente = await pendingImport();
    const ultima = await lastImport();
    informeDeImportacion = ultima
      ? {
          ejecucion: ultima,
          rechazos: await importRejections(ultima.id),
          // Solo se piden si las hubo: es lo normal, y así no cuesta una llamada.
          copias: ultima.duplicates > 0 ? await importDuplicates(ultima.id) : []
        }
      : null;
  }

  /**
   * Continúa una importación que quedó a medias.
   *
   * Es volver a lanzarla sobre la misma carpeta y con el mismo modo: lo ya
   * importado se reconoce por su contenido y se salta, así que no duplica nada.
   * El modo tiene que ser el que se pidió y no el que esté por defecto ahora, o
   * la segunda mitad de la biblioteca acabaría guardada de otra forma que la
   * primera.
   */
  async function continuarImportacion(ejecucion: ImportRun) {
    importacionPendiente = null;
    try {
      await importar(ejecucion.root, ejecucion.storageMode === 'managed');
    } catch (e) {
      avisarDeFallo(e);
      await refrescarImportaciones();
    }
  }

  /** Da por zanjada una importación a medias sin continuarla. */
  async function descartarImportacion(ejecucion: ImportRun) {
    importacionPendiente = null;
    try {
      await discardPendingImport(ejecucion.id);
    } catch (e) {
      avisarDeFallo(e);
    }
    await refrescarImportaciones();
  }

  async function abrirNota(nota: Note) {
    notaAbierta = nota;
    retroenlaces = await noteBacklinks(nota.id);
  }
</script>

{#if poniendoAlDia}
  <div class="nb-poniendo-al-dia" role="status">
    <Spinner etiqueta={T.avisos.poniendoAlDia} tamano="3rem" />
    <p>{T.avisos.poniendoAlDia}</p>
  </div>
{/if}

<AppShell
  {inmersivo}
  mostrarBanner={destino !== 'lector'}
  plegada={destino === 'lector' ? plegadaEnLector : plegada}
  bind:plegadaVisible
>
  {#snippet marca()}
    <!--
      El SVG oficial conserva sus colores; el tamaño sigue la forma visible de la barra.
    -->
    <Logo tamano={plegadaVisible ? '2.75rem' : '4.5rem'} />
  {/snippet}

  {#snippet navegacion()}
    {#each [{ titulo: T.carcasa.grupoExplorar, destinos: ['inicio'] }, { titulo: T.carcasa.grupoBiblioteca, destinos: ['biblioteca', 'perfil'] }, { titulo: T.carcasa.grupoExperiencias, destinos: ['audiolibros', 'estudio'] }] as grupo (grupo.titulo)}
      <section class="nb-nav-seccion">
        <p class="nb-nav-rotulo" class:nb-nav-rotulo-oculto={plegadaVisible}>{grupo.titulo}</p>
        <div class="nb-nav-lista">
          {#each destinosPrincipales(contexto).filter( (e) => grupo.destinos.includes(e.destino) ) as entrada (entrada.destino)}
            <NavItem
              icono={entrada.icono}
              etiqueta={TITULOS[entrada.destino]}
              activo={destino === entrada.destino}
              plegado={plegadaVisible}
              onclick={() => (destino = entrada.destino)}
            />
          {/each}
        </div>
      </section>
    {/each}
  {/snippet}

  {#snippet tarjetas()}
    {#if avanceImportacion}
      <!--
        Una importación larga se ve desde cualquier sitio sin tener que estar en
        el panel de importar. Al terminar o cancelarse desaparece.
      -->
      <TarjetaLateral
        icono="importar"
        titulo={T.carcasa.tarjetaImportacion}
        cifra={avanceImportacion.total > 0
          ? `${Math.floor((avanceImportacion.processed / avanceImportacion.total) * 100)} %`
          : `${cifra.format(avanceImportacion.processed)}`}
        plegada={tarjetaPlegada('importacion')}
        etiquetaPlegar={T.carcasa.plegarTarjeta}
        etiquetaDesplegar={T.carcasa.desplegarTarjeta}
        alAlternar={(valor) => plegarTarjeta('importacion', valor)}
        onclick={async () => {
          if (destino === 'lector') {
            destino = 'biblioteca';
            await tick();
          }
          alternarMenu('importar', true);
        }}
      >
        {#if avanceImportacion.total > 0}
          <span class="nb-leyendo-barra">
            <span
              style:width="{Math.min(
                100,
                (avanceImportacion.processed / avanceImportacion.total) * 100
              )}%"
            ></span>
          </span>
          <span class="nb-lateral-tarjeta-detalle">
            {cifra.format(avanceImportacion.processed)}
            {T.carcasa.tarjetaImportacionDe}
            {cifra.format(avanceImportacion.total)}
            {T.carcasa.tarjetaImportacionDocumentos}
          </span>
        {:else}
          <span class="nb-lateral-tarjeta-detalle">
            {cifra.format(avanceImportacion.processed)}
            {T.carcasa.tarjetaImportacionDocumentos}
          </span>
        {/if}
      </TarjetaLateral>
    {/if}

    {#if indiceDeLaTarjeta}
      <!--
        El índice se construye durante horas sobre una biblioteca grande, y
        mientras no termina buscar dentro de los libros no encuentra todo. Se dice
        aquí, donde se ve sin buscarlo, y lleva a su sección de Ajustes.
      -->
      <TarjetaLateral
        icono="progreso"
        titulo={T.carcasa.tarjetaIndice}
        cifra={indiceDeLaTarjeta.sinSitio
          ? T.carcasa.tarjetaIndiceSinSitio
          : indiceDeLaTarjeta.paused
            ? T.carcasa.tarjetaIndicePausado
            : `${Math.floor(indiceDeLaTarjeta.fraccion * 100)} %`}
        plegada={tarjetaPlegada('indice')}
        etiquetaPlegar={T.carcasa.plegarTarjeta}
        etiquetaDesplegar={T.carcasa.desplegarTarjeta}
        alAlternar={(valor) => plegarTarjeta('indice', valor)}
        onclick={() => {
          seccionDeAjustes = 'indice';
          destino = 'ajustes';
        }}
      >
        <span class="nb-leyendo-barra">
          <span style:width="{indiceDeLaTarjeta.fraccion * 100}%"></span>
        </span>
        <span class="nb-lateral-tarjeta-detalle">
          {cifra.format(indiceDeLaTarjeta.hechas)}
          {T.carcasa.tarjetaIndiceDe}
          {cifra.format(indiceDeLaTarjeta.total)}
          {T.carcasa.tarjetaIndiceObras}
        </span>
      </TarjetaLateral>
    {/if}

    {#if hayAlgoQueDecir(components)}
      <!--
        Lo que antes era un botón de la barra superior que aparecía cuando algo
        fallaba. Ahora es una tarjeta que lleva a Acerca de, donde el estado de
        cada componente se ve siempre.
      -->
      <TarjetaLateral
        icono={avisos(components)[0]?.icono ?? 'informacion'}
        titulo={T.carcasa.tarjetaEstado}
        plegada={tarjetaPlegada('estado')}
        etiquetaPlegar={T.carcasa.plegarTarjeta}
        etiquetaDesplegar={T.carcasa.desplegarTarjeta}
        alAlternar={(valor) => plegarTarjeta('estado', valor)}
        onclick={() => {
          seccionDeAjustes = 'diagnostico';
          destino = 'ajustes';
        }}
      >
        <span class="nb-lateral-tarjeta-detalle">{T.carcasa.tarjetaEstadoAyuda}</span>
      </TarjetaLateral>
    {/if}
  {/snippet}

  {#snippet pie()}
    {#each destinosDelPie(contexto) as entrada (entrada.destino)}
      <NavItem
        icono={entrada.icono}
        etiqueta={TITULOS[entrada.destino]}
        activo={destino === entrada.destino}
        plegado={plegadaVisible}
        onclick={() => (destino = entrada.destino)}
      />
    {/each}
  {/snippet}

  {#snippet pieColapso(estrecha)}
    {#if !estrecha}
      <button
        type="button"
        class="nb-boton-colapso"
        onclick={() => {
          if (destino === 'lector') plegadaEnLector = !plegadaEnLector;
          else plegada = !plegada;
        }}
        title={plegadaVisible ? T.carcasa.desplegar : T.carcasa.plegar}
        aria-label={plegadaVisible ? T.carcasa.desplegar : T.carcasa.plegar}
      >
        <span class="nb-boton-colapso-icono">
          <Icon nombre={plegadaVisible ? 'derecha' : 'izquierda'} tamano={20} />
        </span>
        <span class="nb-boton-colapso-etiqueta">
          {plegadaVisible ? T.carcasa.desplegar : T.carcasa.plegar}
        </span>
      </button>
    {/if}
    <button
      type="button"
      class="nb-boton-colapso nb-boton-pantalla"
      onclick={() => void alternarPantallaCompleta()}
      title={pantallaCompleta ? T.carcasa.salirPantallaCompleta : T.carcasa.pantallaCompleta}
      aria-label={pantallaCompleta ? T.carcasa.salirPantallaCompleta : T.carcasa.pantallaCompleta}
      aria-pressed={pantallaCompleta}
    >
      <span class="nb-boton-colapso-icono">
        <Icon
          nombre={pantallaCompleta ? 'salirPantallaCompleta' : 'pantallaCompleta'}
          tamano={20}
        />
      </span>
    </button>
  {/snippet}

  {#snippet banner()}
    {#if destino === 'buscar'}
      <h1 class="nb-titulo nb-solo-lector">{T.buscar.region}</h1>
    {/if}

    {#if destino !== 'lector'}
      <div class="nb-buscador" data-abierto={destino === 'buscar'}>
        <span class="nb-buscador-icono"><Icon nombre="buscar" tamano={20} /></span>
        <input
          class="nb-buscador-entrada"
          type="search"
          aria-label={T.carcasa.buscar}
          placeholder={T.carcasa.buscarAyuda}
          autocomplete="off"
          spellcheck="false"
          bind:value={consultaGlobal}
          onfocus={() => {
            if (destino !== 'buscar') {
              destinoAntesDeBuscar = destino;
              destino = 'buscar';
            }
          }}
          oninput={() => {
            if (destino !== 'buscar') {
              destinoAntesDeBuscar = destino;
              destino = 'buscar';
            }
          }}
          onkeydown={(e) => {
            if (e.key === 'Escape' && destino === 'buscar') {
              e.preventDefault();
              e.stopPropagation();
              destino = destinoAntesDeBuscar;
            }
          }}
        />
        {#if consultaGlobal}
          <button
            class="nb-buscador-borrar"
            type="button"
            aria-label={T.carcasa.borrarBusqueda}
            title={T.carcasa.borrarBusqueda}
            onclick={() => (consultaGlobal = '')}
          >
            <Icon nombre="cerrar" tamano={16} />
          </button>
        {/if}
      </div>
    {/if}

    <span class="nb-separador"></span>

    {#if destino !== 'lector'}
      <div class="nb-acciones-barra" class:solo-iconos={barraEstrecha}>
        <button
          type="button"
          class="nb-accion-barra"
          class:activo={menuAbierto === 'audiolibros'}
          aria-label={T.carcasa.audiolibros}
          title={T.carcasa.audiolibros}
          aria-expanded={menuAbierto === 'audiolibros'}
          onclick={() => alternarMenu('audiolibros', menuAbierto !== 'audiolibros')}
        >
          <Icon nombre="voz" tamano={18} />
          <span class="nb-accion-texto">{T.carcasa.audiolibrosCorto}</span>
        </button>

        <button
          type="button"
          class="nb-accion-barra"
          class:activo={menuAbierto === 'dispositivos'}
          aria-label={T.carcasa.dispositivos}
          title={T.carcasa.dispositivos}
          aria-expanded={menuAbierto === 'dispositivos'}
          onclick={() => alternarMenu('dispositivos', menuAbierto !== 'dispositivos')}
        >
          <Icon nombre="telefono" tamano={18} />
          <span class="nb-accion-texto">{T.carcasa.dispositivos}</span>
        </button>

        <button
          type="button"
          class="nb-accion-primaria"
          class:activo={menuAbierto === 'importar'}
          aria-label={T.carcasa.importar}
          title={T.carcasa.importar}
          aria-expanded={menuAbierto === 'importar'}
          onclick={() => alternarMenu('importar', menuAbierto !== 'importar')}
        >
          <Icon nombre="mas" tamano={20} />
          <span class="nb-accion-texto">{T.carcasa.importarCorto}</span>
        </button>
      </div>
    {/if}
  {/snippet}

  {#snippet principal()}
    {#if recuperacion}
      <!--
        Lo primero que se ve, y en todas las vistas. No es un aviso más: el
        usuario está mirando una biblioteca vacía que no ha vaciado él, y sin
        esto creería que ha perdido todo. Dice qué pasó y **dónde está lo suyo**.
      -->
      <div class="nb-recuperacion" role="alert">
        <Icon nombre="advertencia" />
        <div>
          <p class="nb-recuperacion-titulo">{T.carcasa.recuperada}</p>
          <p class="nb-recuperacion-ayuda">{T.carcasa.recuperadaAyuda}</p>
          <p class="nb-recuperacion-archivo nb-selectable">{recuperacion.isolatedAs}</p>
          <p class="nb-recuperacion-ayuda">
            {T.carcasa.recuperadaMotivo}: {traducirError(recuperacion.reasonCode)}
          </p>
        </div>
      </div>
    {/if}

    {#if destinoContenido === 'lector' && sesion}
      <!--
        Dos mitades, cada una con su lector y su posición. El reparto es un
        número que se mueve a pasos, no un arrastre: arrastrar un separador es un
        gesto de puntero, y una acción exclusiva del ratón está prohibida.
      -->
      {#if Lector}
        <div class="nb-division" data-activa={division.activa}>
          <div
            class="nb-mitad"
            style:width={division.activa ? anchos(division).principal : '100%'}
            data-enfocada={!division.activa || division.foco === 'principal'}
          >
            <Lector
              bind:this={lectorPrincipal}
              {controladoDesde}
              {sesion}
              conBarraInferior={Boolean(sesion)}
              {composicion}
              objetivo={primera.objetivo}
              sonandoEn={audioEnLaSecundaria ? null : (reproductor?.sonandoEn ?? null)}
              audio={audioEnLaSecundaria ? null : reproductor}
              escenario={texto('narrator_stage', '')}
              alCambiarEscenario={(valor) => void guardarPreferencia('narrator_stage', valor)}
              desde={ultimaPosicion.get(sesion.fileId) ?? null}
              alMoverse={(l) => {
                if (sesion) {
                  ultimaPosicion.set(sesion.fileId, l);
                  ubicacionActual = l;
                }
              }}
              alCambiarPosicion={(resumen) => (resumenPosicion = resumen)}
              {cabeDividir}
              hayIa={hayIaParaEstudiar}
              dividido={division.activa}
              activo={!division.activa ||
                division.foco === 'principal' ||
                sesionSecundaria === null}
              alSalir={() => void cerrarDocumento()}
              alDividir={alternarLaDivision}
              alCambiarMitad={cambiarDeMitad}
              alComponer={(campo, valor) => void cambiarComposicion(campo, valor)}
              alRepartir={(pasos) => (division = repartir(division, pasos))}
              alCambiarModo={(modo) => cambiarModo(primera, lectorPrincipal, modo)}
              anotaciones={primera.anotaciones}
              alColocarMarcas={(informe) => {
                primera.sinSoporteDeMarcas = !informe.soportado;
                primera.sinPintar = new Set(informe.sinColocar);
              }}
              alSenalarMarca={(id) => {
                // Señalar una marca abre el panel **en esa anotación**: quien
                // pulsa un resaltado pregunta por ese, no por los cuarenta.
                primera.senalada = id;
                lectorPrincipal?.abrirPanel('anotaciones');
              }}
              alAnotar={() => void refrescarAnotaciones()}
              alConsultar={(nueva) => consultar(primera, nueva)}
              palabraPedida={primera.palabraPedida}
              seleccionConsultada={primera.consulta?.seleccion ?? ''}
            />
          </div>
          {#if division.activa}
            <div
              class="nb-mitad"
              style:width={anchos(division).secundaria}
              data-enfocada={division.foco === 'secundaria'}
            >
              {#if sesionSecundaria}
                <Lector
                  bind:this={lectorSecundario}
                  sesion={sesionSecundaria}
                  objetivo={segunda.objetivo}
                  sonandoEn={audioEnLaSecundaria ? (reproductor?.sonandoEn ?? null) : null}
                  audio={audioEnLaSecundaria ? reproductor : null}
                  desde={ultimaPosicion.get(sesionSecundaria.fileId) ?? null}
                  alMoverse={(l) => {
                    if (!sesionSecundaria) return;
                    ultimaPosicion.set(sesionSecundaria.fileId, l);
                    ubicacionSecundaria = l;
                  }}
                  hayIa={hayIaParaEstudiar}
                  alComponer={(campo, valor) => void cambiarComposicion(campo, valor)}
                  alCambiarModo={(modo) => cambiarModo(segunda, lectorSecundario, modo)}
                  anotaciones={segunda.anotaciones}
                  alColocarMarcas={(informe) => {
                    segunda.sinSoporteDeMarcas = !informe.soportado;
                    segunda.sinPintar = new Set(informe.sinColocar);
                  }}
                  alSenalarMarca={(id) => {
                    // Señalar una marca abre el panel **en esa anotación**: quien
                    // pulsa un resaltado pregunta por ese, no por los cuarenta.
                    segunda.senalada = id;
                    lectorSecundario?.abrirPanel('anotaciones');
                  }}
                  alAnotar={() => void refrescarAnotaciones()}
                  alConsultar={(nueva) => consultar(segunda, nueva)}
                  palabraPedida={segunda.palabraPedida}
                  seleccionConsultada={segunda.consulta?.seleccion ?? ''}
                  {composicion}
                  {cabeDividir}
                  dividido
                  activo={division.foco === 'secundaria'}
                  alSalir={alternarLaDivision}
                  alDividir={alternarLaDivision}
                  alCambiarMitad={cambiarDeMitad}
                  alRepartir={(pasos) => (division = repartir(division, pasos))}
                />
              {:else}
                <!--
                La segunda mitad sin documento dice qué falta y lleva a hacerlo.
                Antes, con la división abierta y una sola obra, no se pintaba
                nada: media pantalla en blanco sin explicación.
              -->
                <EmptyState icono="lector" mensaje={T.lector.segundaMitad}>
                  {#snippet accion()}
                    <Button variante="primario" onclick={() => (destino = 'biblioteca')}>
                      {T.inicio.irABiblioteca}
                    </Button>
                  {/snippet}
                </EmptyState>
              {/if}
            </div>
          {/if}
        </div>
      {/if}
    {:else if destinoContenido === 'buscar'}
      {#if Buscador}
        <Buscador
          bind:consulta={consultaGlobal}
          alBuscar={(consulta, alcance) => search(consulta, alcance)}
          alBuscarPorSignificado={semanticSearch}
          documentoAbierto={sesion
            ? {
                editionId: sesion.editionId,
                titulo: TITULOS.lector,
                navegacion: sesion.navigation.entries
              }
            : null}
          estadoDeBusqueda={estadoDelIndice}
          {colecciones}
          alAbrirEdicion={(fileId) => void abrirResultado(fileId)}
          alSaltar={(fileId, locator) => void abrirResultado(fileId, locator)}
          alElegirAutor={(autor) => abrirAutor(autor.key)}
          alElegirSerie={(serie) => abrirEstanteria(serie)}
          alElegirColeccion={(col) => abrirColeccion(col)}
          alCerrar={() => (destino = destinoAntesDeBuscar)}
        />
      {/if}
    {:else if destinoContenido === 'perfil'}
      {#if Perfil}
        <Perfil
          {preferencias}
          alCambiarNombre={(nombre) => guardarPreferencia('profile_name', nombre)}
          alAbrirBiblioteca={() => (destino = 'biblioteca')}
          alAbrirAutor={abrirAutor}
        />
      {/if}
    {:else if destinoContenido === 'biblioteca'}
      {#if Biblioteca}
        <Biblioteca
          cargar={browseLibrary}
          bind:consulta={consultaDeBiblioteca}
          bind:pagina={paginaDeBiblioteca}
          bind:pestana={pestanaBiblioteca}
          porPagina={porPaginaBiblioteca}
          modo={vistaBiblioteca}
          facetas={facetasDeBiblioteca}
          {colecciones}
          cargarEstanterias={libraryShelves}
          cargarPortadasSeries={librarySeriesCovers}
          buscarFotosAutores={authorPhotosLookup}
          alAbrirAjustes={() => {
            seccionDeAjustes = 'permisos';
            destino = 'ajustes';
          }}
          alActivarFotosAutores={async () => {
            // Enciende la preferencia, concede Wikimedia, purga las búsquedas
            // fallidas (en el runtime) y sube `recargaDeBiblioteca`.
            await guardarPreferencia('author_photos', true);
          }}
          alElegirEstanteria={seleccionarEstanteria}
          bind:autorAbierto
          cargarAutor={libraryAuthor}
          alCrearColeccion={crearColeccion}
          alCrearColeccionYDevolver={crearColeccionYDevolver}
          alAsignarColecciones={asignarColecciones}
          pertenenciaColecciones={coleccionesDeLaEdicion}
          alRenombrarColeccion={renombrarColeccion}
          alBorrarColeccion={borrarColeccion}
          alEliminarLote={eliminarLote}
          alLimpiarDuplicados={limpiarDuplicados}
          alCambiarOrden={(criterio, ascendente) =>
            void guardarPreferencia('library_sort', `${criterio}:${ascendente ? 'asc' : 'desc'}`)}
          estanteriaActiva={estanteriaActiva?.label ?? coleccionActiva?.name ?? null}
          alQuitarEstanteria={quitarEstanteria}
          alCambiarPagina={(n) => {
            // Se aplica antes de guardarlo: escribir en el disco tarda, y esperar
            // a que vuelva dejaría el control sin responder al pulsarlo.
            porPaginaBiblioteca = n;
            void guardarPreferencia('library_page_size', n);
          }}
          alCambiarModo={(m) => {
            vistaBiblioteca = m;
            void guardarPreferencia('library_view', m);
          }}
          librero={texto('library_shelf', '')}
          alCambiarLibrero={(valor) => void guardarPreferencia('library_shelf', valor)}
          alAbrir={(item) => void abrir(item)}
          recarga={recargaDeBiblioteca}
          seleccionadaId={enfocada?.editionId ?? null}
          alActualizar={(item) => {
            if (enfocada?.editionId === item.editionId) enfocada = item;
          }}
          alSeleccionar={(item) => {
            enfocada = item;
            // Cambiar de obra trae sus propuestas y borra lo que se estaba
            // mirando de la anterior: enseñar candidatos de otro libro sería peor
            // que no enseñar ninguno.
            candidatos = [];
            errorEnLinea = null;
            void refrescarPropuestas(item.editionId);
          }}
        />
      {/if}
    {:else if destinoContenido === 'audiolibros'}
      {#if Audiolibros}
        <Audiolibros.AudiolibrosView
          bind:escuchando={escuchandoAudiolibro}
          alPreparar={() => alternarMenu('audiolibros', true)}
          alLeer={(fileId, locator) => void abrirFuenteDeEstudio(fileId, locator)}
          escenario={texto('narrator_stage', '')}
          alCambiarEscenario={(valor) => void guardarPreferencia('narrator_stage', valor)}
        />
      {/if}
    {:else if destinoContenido === 'estudio'}
      {#if Estudio}
        <Estudio
          {notas}
          mas={{
            notas: hayMas(notas.length, limiteNotas)
              ? () => {
                  limiteNotas += POR_PAGINA;
                  void refrescarNotas();
                }
              : undefined,
            anotaciones: hayMas(anotacionesDeLaBiblioteca.length, limiteAnotaciones)
              ? () => {
                  limiteAnotaciones += POR_PAGINA;
                  void refrescarAnotacionesDeLaBiblioteca();
                }
              : undefined,
            vocabulario: hayMas(vocabulario.length, limiteVocabulario)
              ? () => {
                  limiteVocabulario += POR_PAGINA;
                  void refrescarVocabulario();
                }
              : undefined,
            tableros: hayMas(tableros.length, limiteTableros)
              ? () => {
                  limiteTableros += POR_PAGINA;
                  void refrescarTableros();
                }
              : undefined
          }}
          vistas={[
            { id: 'notas', etiqueta: T.estudio.notas, cuenta: notas.length },
            {
              id: 'anotaciones',
              etiqueta: T.estudio.anotaciones,
              cuenta: cuentasDeAnotaciones?.all
            },
            // El vocabulario se anuncia, que es cuando empezó a
            // llevar a alguna parte: antes habría sido un botón vacío, que es la
            // regla 5 de ADR-013 vista del otro lado.
            { id: 'vocabulario', etiqueta: T.estudio.vocabulario, cuenta: vocabulario.length },
            // Lo guardado al estudiar con IA. Se ofrece siempre,
            // como el vocabulario: vacío, dice cómo se llena.
            { id: 'tarjetas', etiqueta: T.estudio.tarjetas, cuenta: cuentasDeTarjetas?.cards },
            {
              id: 'conceptos',
              etiqueta: T.estudio.conceptos,
              cuenta: cuentasDeTarjetas?.concepts
            },
            // Los tableros: una vista **sobre las notas que ya hay**.
            { id: 'tablero', etiqueta: T.tableros.tableros, cuenta: tableros.length }
          ]}
          vistaActiva={vistaDeEstudio}
          {tableros}
          {tableroActivo}
          {columnasDelTablero}
          {limitesDelTablero}
          {cuentasDeAnotaciones}
          alAbrirTablero={(id) => void abrirTablero(id)}
          alCerrarTablero={() => {
            tableroActivo = null;
            columnasDelTablero = [];
          }}
          alCrearTablero={(titulo, columnas) => void crearTablero(titulo, columnas)}
          alBorrarTablero={(id) => void borrarTablero(id)}
          alAnadirColumna={(titulo) => void conElTablero((id) => anadirColumna(id, titulo))}
          alRenombrarColumna={(columna, titulo) =>
            void conElTablero((id) => renombrarColumna(id, columna, titulo))}
          alBorrarColumna={(columna) => void conElTablero((id) => borrarColumna(id, columna))}
          alMoverColumna={(columna, lugar) =>
            void conElTablero((id) => moverColumna(id, columna, lugar))}
          alPonerNotaEnColumna={(columna, nota) =>
            void conElTablero((id) => ponerNotaEnColumna(id, columna, nota))}
          alEnlazarEnColumna={(columna, destino) =>
            void conElTablero((id) => enlazarEnColumna(id, columna, destino))}
          alCrearNotaEnColumna={(columna, titulo) =>
            void conElTablero(async (id) => {
              const columnas = await crearNotaEnColumna(id, columna, titulo, '');
              await refrescarNotas();
              return columnas;
            })}
          alMoverTarjeta={(tarjeta, columna, lugar) =>
            void conElTablero((id) => moverTarjeta(id, tarjeta, columna, lugar))}
          alQuitarTarjeta={(tarjeta) => void conElTablero((id) => quitarTarjeta(id, tarjeta))}
          alAbrirNotaPorId={(id) =>
            void findNote(id)
              .then(async (nota) => {
                if (!nota) return;
                vistaDeEstudio = 'notas';
                await abrirNota(nota);
              })
              .catch(avisarDeFallo)}
          alAbrirFuente={(fileId, locator) => void abrirFuenteDeEstudio(fileId, locator)}
          alCambiarVista={(id) => {
            vistaDeEstudio = id;
          }}
          alCambiarTarjetas={() =>
            void cuentasDeEstudio()
              .then((c) => (cuentasDeTarjetas = c))
              .catch(avisarDeFallo)}
          anotaciones={anotacionesDeLaBiblioteca}
          clase={claseDeAnotacion}
          alFiltrar={(nueva) => (claseDeAnotacion = nueva)}
          alSaltar={(anotacion) => void saltarAAnotacion(anotacion)}
          alBorrarAnotacion={(id) => void borrarAnotacionDeLaBiblioteca(id)}
          {retroenlaces}
          abierta={notaAbierta}
          alAbrir={(nota) => void abrirNota(nota)}
          bind:anotacionActiva={anotacionAbiertaEnEstudio}
          historial={historialDeAnotacion}
          alVerHistorial={(id) => void verHistorial(id)}
          citadas={pasajesCitados}
          notasQueCitan={notasQueCitanLaAnotacion}
          alCitarEnNota={(noteId, annotationId) => void citarPasaje(noteId, annotationId)}
          alQuitarPasaje={(noteId, annotationId) => void quitarPasaje(noteId, annotationId)}
          bind:palabraActiva={palabraAbiertaEnEstudio}
          alCrear={(titulo, cuerpo, silencioso) =>
            void createNote(titulo, cuerpo)
              .then(async (nota) => {
                await refrescarNotas();
                await abrirNota(nota);
                if (!silencioso) notificar.exito(T.avisos.notaGuardada);
              })
              .catch(avisarDeFallo)}
          alGuardar={(id, titulo, cuerpo, silencioso) =>
            void updateNote(id, titulo, cuerpo)
              .then(async (nota) => {
                await refrescarNotas();
                // Solo si sigue abierta la misma: el autoguardado de la nota que
                // se deja no debe volver a abrirla encima de la que se elige.
                if (!silencioso || notaAbierta?.id === nota.id) notaAbierta = nota;
                if (!silencioso) notificar.exito(T.avisos.notaGuardada);
              })
              .catch(avisarDeFallo)}
          alBorrar={(id) =>
            void deleteNote(id)
              .then(async () => {
                await refrescarNotas();
                notaAbierta = null;
                retroenlaces = [];
                notificar.exito(T.avisos.notaBorrada);
              })
              .catch(avisarDeFallo)}
          {vocabulario}
          alSaltarAPalabra={(palabra) => void saltarAPalabra(palabra)}
          alBorrarPalabra={(id) =>
            void deleteVocabulary(id)
              .then(refrescarVocabulario)
              .then(() => notificar.exito(T.avisos.palabraBorrada))
              .catch(avisarDeFallo)}
          alBorrarVocabulario={() =>
            void clearVocabulary()
              .then(refrescarVocabulario)
              .then(() => notificar.exito(T.avisos.vocabularioBorrado))
              .catch(avisarDeFallo)}
        />
      {/if}
    {:else if destinoContenido === 'ajustes'}
      {#if Ajustes}
        <Ajustes
          {preferencias}
          esquemaOscuro={oscuroDelSistema}
          alCambiar={(clave, valor) => guardarPreferencia(clave, valor)}
          alOirVoz={() => {
            narradorInstancia?.parar();
            reproductor?.pausar();
          }}
          {diagnostico}
          {diagnosticoGuardado}
          alPrepararDiagnostico={() => void prepararDiagnostico()}
          alQuitarReporte={(id) => void quitarReporteDeIa(id)}
          alGuardarDiagnostico={() => void guardarElDiagnostico()}
          {red}
          alRevocar={(host, purpose) =>
            revokeNetworkConsent(host, purpose)
              .then(refrescarRed)
              .then(() => notificar.exito(T.avisos.permisoRevocado, host))
              .catch(avisarDeFallo)}
          alAutorizarFuncion={(fn) => void autorizarFuncionDesdeAjustes(fn)}
          credencial={credencialDeVoz}
          {puntoDeVoz}
          alGuardarCredencial={(secreto) =>
            void setSpeechCredential(secreto)
              .then(refrescarCredencialDeVoz)
              .then(() => notificar.exito(T.avisos.credencialGuardada))
              .catch(avisarDeFallo)}
          alBorrarCredencial={() =>
            void clearSpeechCredential()
              .then(refrescarCredencialDeVoz)
              .then(() => notificar.exito(T.avisos.credencialBorrada))
              .catch(avisarDeFallo)}
          alAutorizarVoz={() =>
            void allowSpeechHost()
              .then(refrescarRed)
              .then(() => notificar.exito(T.avisos.permisoConcedido, texto('speech_host')))
              .catch(avisarDeFallo)}
          indice={avanceDelIndice}
          {indicePausado}
          alPausarIndice={(pausado) => void pausarIndice(pausado)}
          alRehacerIndice={() => void rehacerIndice()}
          {raices}
          {revisandoRaices}
          revision={revisionDeRaices}
          alRevisarRaices={() => void revisarRaices()}
          alReapuntarRaiz={(rootId) => void reapuntarRaiz(rootId)}
          alExportarBiblioteca={() => void exportarBiblioteca()}
          {exportandoBiblioteca}
          alBorrarDatos={(alcance) => trasBorrarDatos(alcance)}
          bind:seccion={seccionDeAjustes}
          informe={report}
          componentes={components}
          modelos={modelosDeIa}
          {avanceDeModelo}
          {modeloPideAutorizar}
          {falloDeModelo}
          alDescargarModelo={(id, host) => void descargarModelo(id, host)}
          alAutorizarModelo={(host) => void autorizarModeloYSeguir(host)}
          alCancelarModelo={() => void cancelAiModelInstall().catch(avisarDeFallo)}
          alMedirModelo={() => void refrescarModelos()}
          alQuitarModelo={(id) => void quitarModelo(id)}
          {ia}
          alIa={(accion, secreto) => void accionDeIa(accion, secreto)}
        />
      {/if}
    {:else if destinoContenido === 'inicio'}
      <HomeView
        {enCurso}
        {novedades}
        filas={filasDeInicio}
        sugerir={preferencias.find((p) => p.key === 'home_suggestions')?.value !== false}
        lectura={cifras}
        materias={materiasDeInicio}
        alAbrir={(item) => void abrir(item)}
        alVerFicha={verFicha}
        alVerEmpezados={verEmpezados}
        alAbrirMateria={abrirEstanteria}
        alAbrirColeccion={(id) => {
          const coleccion = colecciones.find((c) => c.id === id);
          if (coleccion) abrirColeccion(coleccion);
        }}
        alIrABiblioteca={() => (destino = 'biblioteca')}
        alImportar={() => alternarMenu('importar', true)}
        alVerHistorial={() => (destino = 'perfil')}
        nombre={texto('profile_name')}
      />
    {:else}
      <EmptyState icono="informacion" mensaje={T.carcasa.sinIteracion} />
    {/if}
  {/snippet}

  {#snippet paneles()}
    {#if destino === 'lector' && sesionEnFoco && mitad.panel === 'indice'}
      <!--
        Los paneles con los que se lee -índice, anotaciones, consulta, voz,
        búsqueda y estudio- se acoplan y estrechan la columna cuando hay sitio:
        superpuestos tapaban el texto que se estaba leyendo. Los de ajustar
        -modo y ajustes del libro- siguen siendo momentáneos.
      -->
      <Panel titulo={T.paneles.indice} alCerrar={() => lectorEnFoco?.cerrarPanel()}>
        {#await cargarPanelesDelLector() then P}
          <!--
            El mapa del libro va arriba del índice: es la misma pregunta, "dónde
            estoy en el libro", con el libro entero a la vista. Y los dos
            miran dónde se está **ahora**, no dónde se estaba al abrir el libro.
          -->
          <P.MapaDelLibro
            entradas={sesionEnFoco.navigation.entries}
            anotaciones={mitad.anotaciones}
            actual={dondeVa ?? sesionEnFoco.locator}
            alSaltar={(locator) => (mitad.objetivo = locator)}
          />
          <P.OutlinePanel
            entradas={sesionEnFoco.navigation.entries}
            recursos={sesionEnFoco.navigation.resources}
            actual={dondeVa ?? sesionEnFoco.locator}
            alSaltar={(locator) => (mitad.objetivo = locator)}
          />
        {/await}
      </Panel>
    {:else if destino === 'lector' && sesionEnFoco && mitad.panel === 'mundo'}
      <Panel titulo={T.paneles.mundo} alCerrar={() => lectorEnFoco?.cerrarPanel()}>
        {#await cargarPanelesDelLector() then P}
          {#key sesionEnFoco.fileId}
            <P.MundoDelLibro
              fileId={sesionEnFoco.fileId}
              posicion={(dondeVa ?? sesionEnFoco.locator).locations.totalProgression ?? 0}
              alSaltar={(locator) => (mitad.objetivo = locator)}
            />
          {/key}
        {/await}
      </Panel>
    {:else if destino === 'lector' && sesionEnFoco && mitad.panel === 'anotaciones'}
      <Panel titulo={T.paneles.anotaciones} alCerrar={() => lectorEnFoco?.cerrarPanel()}>
        {#await cargarPanelesDelLector() then P}
          <P.AnnotationsPanel
            entradas={mitad.anotaciones}
            sinPintar={mitad.sinPintar}
            sinSoporteDeMarcas={mitad.sinSoporteDeMarcas}
            destacada={mitad.senalada}
            alSaltar={(locator) => (mitad.objetivo = locator)}
            alEditar={(id, cuerpo) => void editarAnotacion(id, cuerpo)}
            alBorrar={(id) => void borrarAnotacion(id)}
            alExportar={(formato) => void exportarAnotaciones(formato)}
          />
        {/await}
      </Panel>
    {:else if destino === 'lector' && sesionEnFoco && mitad.panel === 'consulta'}
      <Panel titulo={T.paneles.consulta} alCerrar={() => lectorEnFoco?.cerrarPanel()}>
        {#await cargarPanelesDelLector() then P}
          <P.LookupPanel
            termino={mitad.consulta?.termino ?? ''}
            seleccion={mitad.consulta?.seleccion ?? ''}
            resultado={mitad.consulta?.resultado ?? null}
            cargando={mitad.consulta?.cargando ?? false}
            error={mitad.consulta?.error ?? null}
            alElegirPalabra={(palabra) => (mitad.palabraPedida = palabra)}
            alAbrirAjustes={() => {
              seccionDeAjustes = 'permisos';
              destino = 'ajustes';
            }}
            queSeEnvia={queSeEnviaAlConsultar}
          />
        {/await}
      </Panel>
    {:else if destino === 'lector' && sesionEnFoco && mitad.panel === 'voz'}
      <Panel titulo={T.paneles.voz} alCerrar={() => lectorEnFoco?.cerrarPanel()}>
        {#await Promise.all( [cargarPanelesDelLector(), asegurarVoz()] ) then [P, { narrador: n, reproductor: rep }]}
          {#if sesionEnFoco.capabilities.synchronizedAudio}
            <!--
              La narración del propio libro va primero, como la recomendada, y la
              voz sintética debajo, sin esconderla.
            -->
            <P.NarracionDelLibro
              reproductor={rep}
              fileId={sesionEnFoco.fileId}
              entradas={sesionEnFoco.navigation.entries}
              desde={mitad.paraEstudiar?.locator ?? null}
              alIr={(locator) => (mitad.objetivo = locator)}
              alEmpezar={() => n.parar()}
            />
          {/if}
          <P.VoicePanel
            declaracion={n.declaracion}
            servicio={texto('speech_host') || null}
            voces={n.voces}
            narracion={n.estado}
            alAlternar={() => {
              rep.pausar();
              if (lectorEnFoco) lectorEnFoco.narrar();
              else n.alternar();
            }}
            alParar={() => n.parar()}
            alElegirVoz={(id) => {
              n.elegirVoz(id);
              if (n.declaracion.id === 'locutores') {
                void guardarPreferencia('announcer_voices', n.locutores);
              } else {
                void guardarPreferencia('voice_name', id);
              }
            }}
            alCambiarVelocidad={(valor) => n.cambiarVelocidad(valor)}
            alElegirOrigen={() => {
              seccionDeAjustes = 'voz';
              destino = 'ajustes';
            }}
          />
          <P.AjustesDelNarrador
            guardado={texto('narrator_stage', '')}
            paginasFijas={lectorEnFoco ? !lectorEnFoco.fluye() : false}
            alCambiar={(valor: string) => void guardarPreferencia('narrator_stage', valor)}
          />
          <!--
            Y debajo, preparar el capítulo. Va aquí y no en un destino
            propio porque es de la voz: es la forma de escuchar en un equipo que no
            narra en directo. Solo con las voces de este equipo: con la del
            sistema no hay nada que preparar, y con la de un servicio prepararlo
            sería mandar el libro entero por la red sin que nadie lo haya pedido.
          -->
          {#if ['neural', 'announcer'].includes(texto('voice_provider')) && mitad.paraEstudiar}
            <P.AudioPanel
              editionId={sesionEnFoco.editionId}
              titulo={sesionEnFoco.title ?? ''}
              entradas={sesionEnFoco.navigation.entries}
              actual={mitad.paraEstudiar.locator}
              voz={vozParaPreparar()}
              reproductor={rep}
              alAbrirPreparador={async () => {
                libroParaAudio = null;
                destino = 'biblioteca';
                await tick();
                alternarMenu('audiolibros', true);
              }}
            />
          {/if}
        {/await}
      </Panel>
    {:else if destino === 'lector' && sesionEnFoco && mitad.panel === 'buscar'}
      <!--
        Buscar dentro del libro abierto. El botón y Ctrl+F
        ponen el estado en `buscar`, pero aquí no había rama que lo pintara:
        se iluminaba el botón y no aparecía nada.
      -->
      <Panel titulo={T.paneles.busqueda} alCerrar={() => lectorEnFoco?.cerrarPanel()}>
        {#await cargarMenus() then M}
          <M.SearchPanel
            alcanceInicial="document"
            alBuscar={(consulta, alcance) => search(consulta, alcance)}
            alBuscarPorSignificado={semanticSearch}
            documentoAbierto={{
              editionId: sesionEnFoco.editionId,
              titulo: sesionEnFoco.title ?? TITULOS.lector,
              navegacion: sesionEnFoco.navigation.entries
            }}
            estadoDeBusqueda={estadoDelIndice}
            alSaltar={(_fileId, locator) => {
              mitad.objetivo = locator;
            }}
          />
        {/await}
      </Panel>
    {:else if destino === 'lector' && sesionEnFoco && mitad.panel === 'estudio'}
      <Panel titulo={T.paneles.estudio} alCerrar={() => lectorEnFoco?.cerrarPanel()}>
        {#await cargarPanelesDelLector() then P}
          {#if mitad.paraEstudiar}
            <P.StudyPanel
              editionId={sesionEnFoco.editionId}
              entradas={sesionEnFoco.navigation.entries}
              actual={mitad.paraEstudiar.locator}
              seleccion={mitad.paraEstudiar.seleccion}
              alSaltar={(locator) => (mitad.objetivo = locator)}
              alAbrirAjustes={() => {
                seccionDeAjustes = 'permisos';
                destino = 'ajustes';
              }}
            />
          {/if}
        {/await}
      </Panel>
    {:else if destino === 'lector' && mitad.panel === 'modo-de-lectura'}
      <Panel
        titulo={T.paneles.modoDeLectura}
        momentaneo
        alCerrar={() => lectorEnFoco?.cerrarPanel()}
      >
        {#await cargarPanelesDelLector() then P}
          <P.ModePanel
            modo={composicion.modo}
            kit={composicion.kit}
            alCambiarModo={(modo: string) => void guardarPreferencia(CLAVES.modo, modo)}
            alCambiarKit={(campo: keyof KitAccesible, valor: KitAccesible[keyof KitAccesible]) =>
              void guardarPreferencia(CLAVES_DEL_KIT[campo], valor as Setting['value'])}
          />
        {/await}
      </Panel>
    {:else if destino === 'lector' && mitad.panel === 'ajustes-del-libro'}
      <Panel
        titulo={T.paneles.ajustesDelLibro}
        momentaneo
        alCerrar={() => lectorEnFoco?.cerrarPanel()}
      >
        {#await cargarPanelesDelLector() then P}
          <P.BookPanel
            {composicion}
            alCambiar={(campo, valor) => void cambiarComposicion(campo, valor)}
          />
        {/await}
      </Panel>
    {:else if destino === 'biblioteca' && enfocada}
      <!--
        La ficha existe **cuando hay una obra**, no siempre.

        Antes se montaba en cuanto se entraba en Biblioteca y, sin nada elegido,
        ocupaba 288 píxeles para decir "elige una obra". Peor: en una ventana
        donde la columna de contenido baja de 720 píxeles el panel se superpone,
        así que a 800 de ancho la biblioteca **desaparecía entera** detrás de un
        panel vacío. Un panel que no tiene nada que enseñar no es un panel: es un
        hueco con un título.
      -->
      <Panel titulo={T.paneles.ficha} alCerrar={() => (enfocada = null)}>
        {#await cargarFicha() then { default: Ficha }}
          <Ficha
            item={enfocada}
            alAbrir={(item) => void abrir(item)}
            alPrepararAudio={(item) => {
              libroParaAudio = { editionId: item.editionId, title: item.title };
              alternarMenu('audiolibros', true);
            }}
            {candidatos}
            {buscandoEnLinea}
            {errorEnLinea}
            {propuestas}
            alBuscarEnLinea={() => void buscarEnLinea()}
            alAbrirAjustes={() => {
              seccionDeAjustes = 'permisos';
              destino = 'ajustes';
            }}
            alAplicarCandidato={(candidato) => void aplicarCandidato(candidato)}
            alAceptarPropuesta={(id) => void resolverPropuesta(id, true)}
            alRechazarPropuesta={(id) => void resolverPropuesta(id, false)}
            {colecciones}
            {enColecciones}
            alCambiarColeccion={(coleccion, dentro) => void cambiarColeccion(coleccion, dentro)}
            alAntesDeQuitar={async (id) => {
              // Si es el que se está leyendo, la sesión se cierra antes de la
              // baja: cerrar guarda la posición, y guardarla después sería
              // escribir sobre un documento que ya no existe.
              if (sesion?.editionId === id) await cerrarDocumento();
            }}
            alQuitado={() => {
              enfocada = null;
              sinBus('obras');
            }}
          />
        {/await}
      </Panel>
    {/if}
  {/snippet}

  {#snippet barraInferior()}
    {#if destino !== 'lector' && Audiolibros?.audiolibro.libro}
      <Audiolibros.BarraAudiolibro
        alAbrirVista={() => {
          escuchandoAudiolibro = true;
          destino = 'audiolibros';
        }}
      />
    {:else if sesion}
      {@const loc = ubicacionActual ?? sesion.locator}
      {@const enVivo = (narradorInstancia?.estado.estado ?? 'parada') !== 'parada'}
      {@const audioDelLector = !enVivo && reproductor?.preparado ? reproductor : null}
      {@const progresoActual = loc.locations.totalProgression ?? loc.locations.progression ?? null}
      {#await import('$ui/BarraLectura.svelte') then { default: BarraLectura }}
        <BarraLectura
          titulo={sesion.title}
          autor={sesion.authors}
          editionId={sesion.editionId}
          tienePortada={sesion.hasCover}
          progreso={progresoActual}
          porcentajeExplicito={resumenPosicion?.porcentaje ?? null}
          capitulo={resumenPosicion?.capitulo ??
            (esTituloDePagina(loc.title ?? null) ? null : (loc.title ?? null))}
          detallePosicion={detallePosicion ??
            (loc.locations.position != null
              ? `${T.lector.pagina} ${loc.locations.position}`
              : null)}
          enLector={destino === 'lector'}
          vozActiva={audioDelLector !== null ||
            (narradorInstancia ? narradorInstancia.estado.estado !== 'parada' : false)}
          vozPausada={audioDelLector
            ? !audioDelLector.sonando
            : narradorInstancia?.estado.estado === 'pausada'}
          velocidadLectura={(narradorInstancia?.estado.velocidad ?? 1) * 180}
          alAbrirLector={() => (destino = 'lector')}
          alAbrirIndice={async () => {
            destino = 'lector';
            await tick();
            lectorPrincipal?.abrirPanel('indice');
          }}
          alAbrirEstudio={() => (destino = 'estudio')}
          alCrearMarcador={async () => {
            if (!sesion) return;
            try {
              const cual = await ponerMarcador(sesion.fileId);
              await refrescarAnotaciones();
              notificar.exito(T.avisos[cual]);
            } catch (e) {
              avisarDeFallo(e);
            }
          }}
          alAlternarVoz={async () => {
            if (destino !== 'lector') {
              destino = 'lector';
              await tick();
            }
            const { narrador: n, reproductor: rep } = await asegurarVoz();
            if (audioDelLector) return rep.alternar();
            if (lectorPrincipal) lectorPrincipal.narrar();
            else n.alternar();
          }}
          alRetrocederVoz={narradorInstancia ? () => narradorInstancia?.saltarTramo(-1) : undefined}
          alAvanzarVoz={narradorInstancia ? () => narradorInstancia?.saltarTramo(1) : undefined}
          alCambiarVelocidad={async (ppm) => {
            const { narrador: n } = await asegurarVoz();
            n.cambiarVelocidad(Number((ppm / 180).toFixed(2)));
          }}
          alAbrirAudiolibros={async () => {
            libroParaAudio = null;
            if (destino === 'lector') {
              destino = 'biblioteca';
              await tick();
            }
            alternarMenu('audiolibros', true);
          }}
          alCerrarLibro={() => void cerrarDocumento()}
        />
      {/await}
    {/if}
  {/snippet}
</AppShell>

{#if menuAbierto === 'dispositivos'}
  <Cajon
    titulo={T.paneles.dispositivos}
    subtitulo={T.carcasa.cajonDispositivosSub}
    icono="telefono"
    alCerrar={() => (menuAbierto = null)}
  >
    {#await cargarMenus() then M}
      <M.TelefonosPanel />
    {/await}
  </Cajon>
{:else if menuAbierto === 'audiolibros'}
  <Cajon
    titulo={T.paneles.audiolibros}
    subtitulo={T.carcasa.cajonAudiolibrosSub}
    icono="voz"
    alCerrar={() => (menuAbierto = null)}
  >
    {#await cargarMenus() then M}
      <M.AudiolibrosPanel
        libro={sesion && (libroParaAudio ?? sesion).editionId === sesion.editionId
          ? {
              editionId: sesion.editionId,
              title: sesion.title ?? TITULOS.lector,
              navegacion: sesion.navigation.entries
            }
          : (libroParaAudio ?? enfocada)
            ? {
                editionId: (libroParaAudio ?? enfocada)!.editionId,
                title: (libroParaAudio ?? enfocada)!.title,
                abierto: false
              }
            : null}
        empezarPorElLibro={libroParaAudio !== null}
        coleccion={coleccionActiva ? { id: coleccionActiva.id, name: coleccionActiva.name } : null}
        {colecciones}
        cargarSeries={libraryShelves}
        voz={vozParaPreparar()}
        alVerPreparados={() => {
          escuchandoAudiolibro = false;
          destino = 'audiolibros';
          menuAbierto = null;
        }}
        alEscuchar={(editionId) => void escucharLibro(editionId)}
      />
    {/await}
  </Cajon>
{:else if menuAbierto === 'importar'}
  <Cajon
    titulo={T.paneles.importar}
    subtitulo={T.carcasa.cajonImportarSub}
    icono="importar"
    alCerrar={() => (menuAbierto = null)}
  >
    {#await cargarMenus() then M}
      <M.ImportPanel
        alImportar={importar}
        avance={avanceImportacion}
        alCancelar={() => void cancelImport()}
        alElegir={elegirParaImportar}
        pendiente={importacionPendiente}
        alContinuar={(ejecucion) => void continuarImportacion(ejecucion)}
        alDescartar={(ejecucion) => void descartarImportacion(ejecucion)}
        guardado={informeDeImportacion}
      />
    {/await}
  </Cajon>
{/if}

{#if mostrarSolicitudHub}
  {#await import('$ui/hub/AutorizacionHub.svelte') then { default: AutorizacionHub }}
    <AutorizacionHub />
  {/await}
{/if}

<style>
  .nb-nav-seccion {
    flex: 0 0 auto;
  }
  .nb-nav-lista {
    display: flex;
    flex-direction: column;
    gap: var(--nb-space-1);
  }
  .nb-nav-rotulo-oculto {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
  .nb-nav-rotulo {
    margin: 0 0 var(--nb-space-2);
    padding: 0 var(--nb-space-4);
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-text-xs);
    font-weight: 700;
    letter-spacing: 0.08em;
    line-height: 1.2;
    text-transform: uppercase;
  }

  .nb-poniendo-al-dia {
    position: fixed;
    inset: 0;
    z-index: 100;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--nb-space-4);
    background: var(--m3c-surface);
    color: var(--m3c-on-surface);
  }

  .nb-division {
    display: flex;
    height: 100%;
    min-height: 0;
  }

  .nb-division[data-activa='true'] .nb-mitad + .nb-mitad {
    border-left: 1px solid var(--nb-border);
  }

  /*
   * Cuál de las dos manda. Sin marcarlo, con dos lectores idénticos en pantalla
   * no hay forma de saber a cuál va la siguiente tecla, y `Ctrl+Tab` parecería
   * no hacer nada.
   */
  .nb-division[data-activa='true'] .nb-mitad[data-enfocada='false'] {
    opacity: 0.72;
  }

  /*
   * La marca va en una capa encima y no como sombra interior del contenedor: el
   * lector pinta su propio fondo, así que una `inset` del padre queda debajo y
   * no se ve. `pointer-events: none` para que la raya no se coma ningún clic.
   */
  .nb-division[data-activa='true'] .nb-mitad {
    position: relative;
  }

  .nb-division[data-activa='true'] .nb-mitad[data-enfocada='true']::after {
    content: '';
    position: absolute;
    inset: 0 0 auto 0;
    height: 2px;
    background: var(--nb-accent);
    pointer-events: none;
    z-index: 5;
  }

  .nb-mitad {
    min-width: 0;
    height: 100%;
  }

  .nb-titulo {
    margin: 0 var(--nb-space-2);
    min-width: 0;
    font-family: var(--nb-font-ui);
    font-size: var(--nb-text-lg);
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .nb-acciones-barra {
    flex: 0 0 auto;
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: var(--nb-space-2);
  }

  .nb-accion-barra {
    display: inline-flex;
    align-items: center;
    gap: var(--nb-space-2);
    height: 2.75rem;
    padding: 0 var(--nb-space-4);
    border: 1px solid var(--m3c-outline-variant);
    border-radius: var(--nb-radio-control);
    background: var(--m3c-surface-container);
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--nb-text-sm);
    font-weight: 600;
    white-space: nowrap;
    cursor: pointer;
    transition:
      background-color var(--nb-motion-fast) var(--nb-easing),
      border-color var(--nb-motion-fast) var(--nb-easing),
      color var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-accion-barra:hover {
    background: var(--m3c-surface-container-high);
  }

  .nb-accion-barra.activo,
  .nb-accion-barra[aria-expanded='true'] {
    background: var(--m3c-secondary-container);
    color: var(--m3c-on-secondary-container);
    border-color: var(--m3c-primary);
  }

  .nb-accion-primaria {
    display: inline-flex;
    align-items: center;
    gap: var(--nb-space-2);
    height: 2.75rem;
    padding: 0 var(--nb-space-4);
    border: none;
    border-radius: var(--nb-radio-control);
    background: var(--m3c-primary);
    color: var(--m3c-on-primary);
    font: inherit;
    font-size: var(--nb-text-sm);
    font-weight: 600;
    white-space: nowrap;
    cursor: pointer;
    transition:
      background-color var(--nb-motion-fast) var(--nb-easing),
      color var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-accion-primaria:hover {
    background: var(--m3c-primary-dim, var(--m3c-primary));
  }

  .nb-accion-primaria.activo,
  .nb-accion-primaria[aria-expanded='true'] {
    background: var(--m3c-primary-container);
    color: var(--m3c-on-primary-container);
  }

  .nb-acciones-barra.solo-iconos .nb-accion-texto {
    display: none;
  }

  .nb-acciones-barra.solo-iconos :is(.nb-accion-barra, .nb-accion-primaria) {
    width: 2.75rem;
    padding: 0;
    justify-content: center;
  }

  .nb-boton-colapso {
    display: flex;
    flex: 1 1 auto;
    min-width: 0;
    align-items: center;
    gap: var(--nb-space-3);
    min-height: 2.75rem;
    padding: 0 var(--nb-space-4);
    border: none;
    border-radius: var(--nb-radio-nav);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    font: inherit;
    font-size: var(--nb-text-sm);
    font-weight: 500;
    cursor: pointer;
    transition:
      background-color var(--nb-motion-fast) var(--nb-easing),
      color var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-boton-colapso:hover {
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
  }

  .nb-boton-colapso-icono {
    display: grid;
    place-items: center;
    flex-shrink: 0;
  }

  .nb-boton-colapso-etiqueta {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .nb-boton-pantalla {
    flex: 0 0 auto;
    width: 2.75rem;
    padding: 0;
    justify-content: center;
  }

  :global(.nb-carcasa[data-plegada='true']) .nb-boton-colapso {
    flex: 0 0 auto;
    width: 2.75rem;
    padding: 0;
    justify-content: center;
  }

  :global(.nb-carcasa[data-plegada='true']) .nb-boton-colapso-etiqueta {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }

  /* Para quien lo oye, fuera de la vista. Ver el comentario del marcado. */
  .nb-solo-lector {
    position: absolute;
    width: 1px;
    height: 1px;
    margin: -1px;
    padding: 0;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  .nb-separador {
    flex: 1 1 auto;
  }

  /*
   * La caja entera es el campo, y el icono y el botón de borrar van encima.
   *
   * Con el campo dentro de una píldora, el anillo de foco rodeaba solo el texto:
   * un rectángulo dentro de una cápsula, que se leía como un defecto. Siendo el
   * campo la cápsula, el anillo sigue su forma.
   */
  .nb-buscador {
    position: relative;
    display: flex;
    align-items: center;
    flex: 1 1 auto;
    min-width: 0;
    max-width: 40rem;
    /*
     * **Lo que hace que escribir no cueste una disposición de la pantalla
     * entera.** Medido en el motor real el 2026-09-18: cada letra tardaba 133 ms
     * en la biblioteca y 109 en Inicio, y de ellos entre 95 y 114 eran
     * disposición; un campo suelto costaba 17 ms y cero de disposición. El texto
     * que se escribe cambia el tamaño intrínseco del campo, y sin contención eso
     * ensucia a todos sus antepasados hasta la raíz, que aquí son la barra
     * superior y la carcasa enteras.
     */
    contain: layout;
  }

  .nb-buscador + .nb-separador {
    display: none;
  }

  .nb-buscador-icono {
    position: absolute;
    left: var(--nb-space-4);
    display: flex;
    color: var(--m3c-on-surface-variant);
    pointer-events: none;
  }

  .nb-buscador-entrada {
    flex: 1 1 auto;
    min-width: 0;
    min-height: 2.75rem;
    padding: 0 var(--nb-space-7) 0 calc(var(--nb-space-4) + var(--nb-space-6));
    border: none;
    border-radius: var(--nb-radio-busqueda);
    background: var(--m3c-surface-container-high);
    color: var(--m3c-on-surface);
    font: inherit;
    font-size: var(--nb-text-md);
    transition: background var(--nb-motion-fast) var(--nb-easing);
  }

  .nb-buscador[data-abierto='true'] .nb-buscador-entrada {
    background: var(--m3c-surface-container-highest);
  }

  .nb-buscador-entrada::placeholder {
    color: var(--m3c-on-surface-variant);
  }

  /* El borrar del navegador sobra: hay uno propio, con nombre y con foco. */
  .nb-buscador-entrada::-webkit-search-cancel-button {
    appearance: none;
    -webkit-appearance: none;
    /* WebKitGTK lo pintaba igual con solo `appearance`, al lado del propio. */
    display: none;
  }

  .nb-buscador-borrar {
    position: absolute;
    right: var(--nb-space-4);
    display: grid;
    place-items: center;
    width: 1.75rem;
    height: 1.75rem;
    padding: 0;
    border: none;
    border-radius: var(--nb-radius-full);
    background: transparent;
    color: var(--m3c-on-surface-variant);
    cursor: pointer;
  }
  .nb-buscador-borrar:hover {
    background: var(--m3c-surface-container-highest);
    color: var(--m3c-on-surface);
  }

  .nb-leyendo-barra {
    display: block;
    height: 4px;
    border-radius: 2px;
    background: var(--m3c-surface-container-highest);
    overflow: hidden;
  }

  .nb-leyendo-barra span {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: var(--m3c-primary);
  }

  .nb-lateral-tarjeta-detalle {
    color: var(--m3c-on-surface-variant);
    font-size: var(--nb-text-xs);
  }

  /*
   * El aviso de recuperación no se puede cerrar y va arriba de todo: mientras
   * esté, la biblioteca que se ve no es la del usuario, y eso no es un detalle
   * que se pueda descartar y olvidar.
   */
  .nb-recuperacion {
    display: flex;
    gap: var(--nb-space-3);
    margin: var(--nb-space-3);
    padding: var(--nb-space-3);
    border: 1px solid var(--nb-danger);
    border-radius: var(--nb-radius-md);
    background: var(--nb-surface-raised);
    color: var(--nb-text);
  }

  .nb-recuperacion-titulo {
    margin: 0;
    font-weight: 600;
  }

  .nb-recuperacion-ayuda {
    margin: var(--nb-space-1) 0 0;
    color: var(--nb-text-muted);
    font-size: var(--nb-text-sm);
  }

  .nb-recuperacion-archivo {
    margin: var(--nb-space-1) 0 0;
    font-family: var(--nb-font-mono);
    font-size: var(--nb-text-sm);
  }
</style>
