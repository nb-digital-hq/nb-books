/**
 * Coordinador reactivo de Inicio, Biblioteca, Estanterías, Colecciones,
 * Importación y Metadatos en línea.
 */
import { guardaDeRespuesta } from '$core/carga';
import { coalescer } from '$core/coalescer';
import {
  acceptSuggestion,
  anadirAColeccion,
  applyOnlineMetadata,
  borrarColeccion as borrarColeccionIpc,
  browseLibrary,
  coleccionesDeLaEdicion,
  colecciones as coleccionesIpc,
  crearColeccion as crearColeccionIpc,
  discardPendingImport,
  fetchOnlineCover,
  homeRows,
  importDuplicates,
  importPath,
  importRejections,
  lastImport,
  libraryFacets,
  libraryShelves,
  pendingImport,
  pendingSuggestions,
  quitarDeColeccion,
  readingStats,
  rejectSuggestion,
  renombrarColeccion as renombrarColeccionIpc,
  searchOnlineMetadata
} from '$core/ipc';
import { refrescarPortada } from '$core/portadas.svelte';
import type { Tema } from '$core/vivo';
import type {
  BrowseFilter,
  BrowseItem,
  BrowsePage,
  BrowseQuery,
  BrowseSort,
  CollectionSummary,
  HomeRow,
  ImportDuplicate,
  ImportRejection,
  ImportReport,
  ImportRun,
  Lectura,
  LibraryFacets,
  MetadataCandidate,
  MetadataSuggestion,
  Shelf,
  ShelfKind
} from '$lib/bindings';
import { textos } from '$lib/i18n';
import { notificar, type SeccionDeEstanteria, TAMANO_POR_DEFECTO } from '$ui';

const VACIA: BrowsePage = { total: 0, items: [] };

const CRITERIOS: readonly BrowseSort[] = [
  'addedAt',
  'title',
  'author',
  'series',
  'progress',
  'lastRead',
  'published'
];

export function ordenGuardado(valor: string): Pick<BrowseQuery, 'sort' | 'ascending'> | null {
  const [criterio, sentido] = valor.split(':');
  if (!CRITERIOS.includes(criterio as BrowseSort)) return null;
  if (sentido !== 'asc' && sentido !== 'desc') return null;
  return { sort: criterio as BrowseSort, ascending: sentido === 'asc' };
}

function nuevaSemilla(): number {
  return Math.floor(Math.random() * 0x1_0000_0000);
}

export interface AvanceImportacion {
  processed: number;
  imported: number;
  skipped: number;
  rejected: number;
  duplicates: number;
  total: number;
}

export interface InformeImportacion {
  ejecucion: ImportRun;
  rechazos: ImportRejection[];
  copias: ImportDuplicate[];
}

export interface OpcionesCoordinadorCatalogo {
  avisarDeFallo: (causa: unknown) => void;
  sinBus: (tema: Tema) => void;
  irABiblioteca: () => void;
  cerrarMenu: () => void;
}

export function crearCoordinadorCatalogo(opciones: OpcionesCoordinadorCatalogo) {
  let consultaDeBiblioteca = $state<BrowseQuery>({
    sort: 'addedAt',
    ascending: false,
    filter: { kind: 'all' },
    offset: 0,
    limit: TAMANO_POR_DEFECTO
  });

  let paginaDeBiblioteca = $state(1);
  let porPaginaBiblioteca = $state(TAMANO_POR_DEFECTO);
  let vistaBiblioteca = $state<'cuadricula' | 'mosaico' | 'lista' | 'librero'>('cuadricula');
  let facetasDeBiblioteca = $state<LibraryFacets | null>(null);
  let recargaDeBiblioteca = $state(0);

  let estanterias = $state<SeccionDeEstanteria[]>([]);
  let busquedaDeEstanteria = $state('');
  let cargandoEstanterias = $state(false);
  let estanteriaActiva = $state<Shelf | null>(null);
  const guardaDeEstanterias = guardaDeRespuesta();

  let colecciones = $state<CollectionSummary[]>([]);
  let cargandoColecciones = $state(false);
  let coleccionActiva = $state<CollectionSummary | null>(null);
  let enColecciones = $state<string[]>([]);
  let versionDeColecciones = $state(0);

  let enfocada = $state<BrowseItem | null>(null);
  let candidatos = $state<MetadataCandidate[]>([]);
  let buscandoEnLinea = $state(false);
  let errorEnLinea = $state<string | null>(null);
  let propuestas = $state<MetadataSuggestion[]>([]);

  let enCurso = $state<BrowsePage>(VACIA);
  let novedades = $state<BrowsePage>(VACIA);
  let filasDeInicio = $state<HomeRow[]>([]);
  let semillaDeInicio = nuevaSemilla();
  let cifras = $state<Lectura | null>(null);
  let materiasDeInicio = $state<Shelf[]>([]);

  let avanceImportacion = $state<AvanceImportacion | null>(null);
  let importacionPendiente = $state<ImportRun | null>(null);
  let informeDeImportacion = $state<InformeImportacion | null>(null);

  const T = () => textos();

  const refrescarFacetas = coalescer(async () => {
    try {
      facetasDeBiblioteca = await libraryFacets();
    } catch {
      facetasDeBiblioteca = null;
    }
  }, 1500);

  async function cargarFilasDeInicio() {
    const semilla = semillaDeInicio;
    try {
      const filas = await homeRows(semilla);
      if (semilla === semillaDeInicio) filasDeInicio = filas;
    } catch {
      if (semilla === semillaDeInicio) filasDeInicio = [];
    }
  }

  function rotarSemillaDeInicio() {
    semillaDeInicio = nuevaSemilla();
    void cargarFilasDeInicio();
  }

  const refrescarInicio = coalescer(async () => {
    try {
      let empezados = await browseLibrary({
        sort: 'lastRead',
        ascending: false,
        filter: { kind: 'inProgress' },
        offset: 0,
        limit: 12
      });
      if (empezados.total === 0) {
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
      // Mantiene los últimos datos disponibles en pantalla.
    }
    try {
      materiasDeInicio = (await libraryShelves({ kind: 'subject', search: '', limit: 6 })).shelves;
    } catch {
      materiasDeInicio = [];
    }
  }, 1500);

  async function refrescarEstanterias() {
    cargandoEstanterias = true;
    try {
      const clases: ShelfKind[] = ['author', 'series', 'subject', 'language', 'format', 'year'];
      const texto = busquedaDeEstanteria;
      const respuesta = await guardaDeEstanterias(() =>
        Promise.all(clases.map((kind) => libraryShelves({ kind, search: texto, limit: 20 })))
      );
      if (!respuesta.vigente) return;
      estanterias = clases.map((kind, i) => ({
        kind,
        shelves: respuesta.valor[i]?.shelves ?? [],
        total: respuesta.valor[i]?.total ?? 0
      }));
    } catch (e) {
      estanterias = [];
      opciones.avisarDeFallo(e);
    } finally {
      cargandoEstanterias = false;
    }
  }

  function abrirEstanteria(estanteria: Shelf) {
    estanteriaActiva = estanteria;
    const filtro: BrowseFilter = { kind: estanteria.kind, value: estanteria.key };
    coleccionActiva = null;
    consultaDeBiblioteca = { ...consultaDeBiblioteca, filter: filtro };
    opciones.cerrarMenu();
    opciones.irABiblioteca();
  }

  function quitarEstanteria() {
    estanteriaActiva = null;
    coleccionActiva = null;
    consultaDeBiblioteca = { ...consultaDeBiblioteca, filter: { kind: 'all' } };
  }

  async function refrescarColecciones() {
    cargandoColecciones = true;
    try {
      colecciones = await coleccionesIpc();
      if (coleccionActiva) {
        const sigue = colecciones.find((c) => c.id === coleccionActiva?.id) ?? null;
        if (sigue) coleccionActiva = sigue;
        else quitarEstanteria();
      }
    } catch (e) {
      opciones.avisarDeFallo(e);
    } finally {
      cargandoColecciones = false;
    }
  }

  function abrirColeccion(coleccion: CollectionSummary) {
    estanteriaActiva = null;
    coleccionActiva = coleccion;
    consultaDeBiblioteca = {
      ...consultaDeBiblioteca,
      filter: { kind: 'collection', value: coleccion.id }
    };
    opciones.cerrarMenu();
    opciones.irABiblioteca();
  }

  function verFicha(item: BrowseItem) {
    enfocada = item;
    candidatos = [];
    errorEnLinea = null;
    void refrescarPropuestas(item.editionId);
    opciones.irABiblioteca();
  }

  function seleccionarObra(item: BrowseItem) {
    enfocada = item;
    candidatos = [];
    errorEnLinea = null;
    void refrescarPropuestas(item.editionId);
  }

  function verEmpezados() {
    estanteriaActiva = null;
    coleccionActiva = null;
    consultaDeBiblioteca = { ...consultaDeBiblioteca, filter: { kind: 'inProgress' } };
    opciones.irABiblioteca();
  }

  async function crearColeccion(nombre: string) {
    try {
      await crearColeccionIpc(nombre);
      opciones.sinBus('colecciones');
      notificar.exito(T().avisos.coleccionCreada, nombre);
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function renombrarColeccion(id: string, nombre: string) {
    try {
      await renombrarColeccionIpc(id, nombre);
      opciones.sinBus('colecciones');
      notificar.exito(T().avisos.coleccionRenombrada, nombre);
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function borrarColeccion(id: string) {
    try {
      await borrarColeccionIpc(id);
      enColecciones = enColecciones.filter((c) => c !== id);
      opciones.sinBus('colecciones');
      notificar.exito(T().avisos.coleccionBorrada);
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function cambiarColeccion(coleccion: string, dentro: boolean) {
    const obra = enfocada;
    if (!obra) return;
    const nombre = colecciones.find((c) => c.id === coleccion)?.name ?? '';
    try {
      if (dentro) await anadirAColeccion(coleccion, [obra.editionId]);
      else await quitarDeColeccion(coleccion, obra.editionId);
      opciones.sinBus('colecciones');
      notificar.exito(
        dentro ? T().avisos.anadidoAColeccion : T().avisos.quitadoDeColeccion,
        nombre
      );
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  function sincronizarEnColecciones(edicion: string | undefined) {
    if (!edicion) {
      enColecciones = [];
      return;
    }
    coleccionesDeLaEdicion(edicion)
      .then((ids) => {
        if (enfocada?.editionId === edicion) enColecciones = ids;
      })
      .catch(() => (enColecciones = []));
  }

  async function refrescarPropuestas(editionId: string) {
    try {
      propuestas = await pendingSuggestions(editionId);
    } catch {
      propuestas = [];
    }
  }

  async function buscarEnLinea() {
    if (!enfocada) return;
    buscandoEnLinea = true;
    errorEnLinea = null;
    candidatos = [];
    try {
      candidatos = await searchOnlineMetadata(enfocada.editionId);
    } catch (e) {
      errorEnLinea = e instanceof Error && 'code' in e ? String(e.code) : 'NETWORK_FAILURE';
    } finally {
      buscandoEnLinea = false;
    }
  }

  async function aplicarCandidato(candidato: MetadataCandidate) {
    if (!enfocada) return;
    const editionId = enfocada.editionId;
    try {
      await applyOnlineMetadata(editionId, candidato);
      if (candidato.coverUrl) {
        try {
          await fetchOnlineCover(editionId, candidato.coverUrl);
          // Actualiza solo el token de revisión de la portada modificada sin destellos.
          refrescarPortada(editionId);
        } catch {
          // Si la descarga de portada falla, los metadatos ya aplicados se conservan.
        }
      }
      candidatos = [];
      await refrescarPropuestas(editionId);
      opciones.sinBus('obras');
      notificar.exito(T().avisos.fichaCompletada);
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function resolverPropuesta(id: string, aceptar: boolean) {
    const editionId = enfocada?.editionId;
    try {
      await (aceptar ? acceptSuggestion(id) : rejectSuggestion(id));
      if (editionId) await refrescarPropuestas(editionId);
      if (aceptar) opciones.sinBus('obras');
      notificar.exito(aceptar ? T().avisos.propuestaAceptada : T().avisos.propuestaRechazada);
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function importar(ruta: string, copiar: boolean): Promise<ImportReport> {
    const informe = await importPath(ruta, copiar);
    if (informe.running) {
      avanceImportacion = {
        processed: 0,
        imported: 0,
        skipped: 0,
        rejected: 0,
        duplicates: 0,
        total: 0
      };
    } else {
      opciones.sinBus('obras');
    }
    return informe;
  }

  async function refrescarImportaciones() {
    importacionPendiente = await pendingImport();
    const ultima = await lastImport();
    informeDeImportacion = ultima
      ? {
          ejecucion: ultima,
          rechazos: await importRejections(ultima.id),
          copias: ultima.duplicates > 0 ? await importDuplicates(ultima.id) : []
        }
      : null;
  }

  async function continuarImportacion(ejecucion: ImportRun) {
    importacionPendiente = null;
    try {
      await importar(ejecucion.root, ejecucion.storageMode === 'managed');
    } catch (e) {
      opciones.avisarDeFallo(e);
      await refrescarImportaciones();
    }
  }

  async function descartarImportacion(ejecucion: ImportRun) {
    importacionPendiente = null;
    try {
      await discardPendingImport(ejecucion.id);
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
    await refrescarImportaciones();
  }

  return {
    get consultaDeBiblioteca() {
      return consultaDeBiblioteca;
    },
    set consultaDeBiblioteca(v: BrowseQuery) {
      consultaDeBiblioteca = v;
    },
    get paginaDeBiblioteca() {
      return paginaDeBiblioteca;
    },
    set paginaDeBiblioteca(v: number) {
      paginaDeBiblioteca = v;
    },
    get porPaginaBiblioteca() {
      return porPaginaBiblioteca;
    },
    set porPaginaBiblioteca(v: number) {
      porPaginaBiblioteca = v;
    },
    get vistaBiblioteca() {
      return vistaBiblioteca;
    },
    set vistaBiblioteca(v: 'cuadricula' | 'mosaico' | 'lista' | 'librero') {
      vistaBiblioteca = v;
    },
    get facetasDeBiblioteca() {
      return facetasDeBiblioteca;
    },
    get recargaDeBiblioteca() {
      return recargaDeBiblioteca;
    },
    set recargaDeBiblioteca(v: number) {
      recargaDeBiblioteca = v;
    },
    get estanterias() {
      return estanterias;
    },
    get busquedaDeEstanteria() {
      return busquedaDeEstanteria;
    },
    set busquedaDeEstanteria(v: string) {
      busquedaDeEstanteria = v;
    },
    get cargandoEstanterias() {
      return cargandoEstanterias;
    },
    get estanteriaActiva() {
      return estanteriaActiva;
    },
    get colecciones() {
      return colecciones;
    },
    get cargandoColecciones() {
      return cargandoColecciones;
    },
    get coleccionActiva() {
      return coleccionActiva;
    },
    get enColecciones() {
      return enColecciones;
    },
    get versionDeColecciones() {
      return versionDeColecciones;
    },
    set versionDeColecciones(v: number) {
      versionDeColecciones = v;
    },
    get enfocada() {
      return enfocada;
    },
    set enfocada(v: BrowseItem | null) {
      enfocada = v;
    },
    get candidatos() {
      return candidatos;
    },
    get buscandoEnLinea() {
      return buscandoEnLinea;
    },
    get errorEnLinea() {
      return errorEnLinea;
    },
    get propuestas() {
      return propuestas;
    },
    get enCurso() {
      return enCurso;
    },
    get novedades() {
      return novedades;
    },
    get filasDeInicio() {
      return filasDeInicio;
    },
    get cifras() {
      return cifras;
    },
    get materiasDeInicio() {
      return materiasDeInicio;
    },
    get avanceImportacion() {
      return avanceImportacion;
    },
    set avanceImportacion(v: AvanceImportacion | null) {
      avanceImportacion = v;
    },
    get importacionPendiente() {
      return importacionPendiente;
    },
    get informeDeImportacion() {
      return informeDeImportacion;
    },
    refrescarFacetas,
    refrescarInicio,
    rotarSemillaDeInicio,
    refrescarEstanterias,
    abrirEstanteria,
    quitarEstanteria,
    refrescarColecciones,
    abrirColeccion,
    verFicha,
    seleccionarObra,
    verEmpezados,
    crearColeccion,
    renombrarColeccion,
    borrarColeccion,
    cambiarColeccion,
    sincronizarEnColecciones,
    refrescarPropuestas,
    buscarEnLinea,
    aplicarCandidato,
    resolverPropuesta,
    importar,
    refrescarImportaciones,
    continuarImportacion,
    descartarImportacion
  };
}
