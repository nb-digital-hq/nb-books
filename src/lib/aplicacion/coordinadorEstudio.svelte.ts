/**
 * Coordinador reactivo de la vista de Estudio: notas, tableros, anotaciones
 * de toda la biblioteca, citas cruzadas, historial y vocabulario.
 */
import {
  anadirColumna,
  annotationHistory,
  borrarColumna,
  borrarTablero as borrarTableroIpc,
  citeAnnotation,
  citedAnnotations,
  clearVocabulary,
  columnasDeTablero,
  crearNotaEnColumna,
  crearTablero as crearTableroIpc,
  createNote,
  cuentasDeAnotaciones as cuentasDeAnotacionesIpc,
  cuentasDeEstudio,
  deleteAnnotation,
  deleteNote,
  deleteVocabulary,
  enlazarEnColumna,
  findNote,
  libraryAnnotations,
  limitesDeTablero,
  listNotes,
  listVocabulary,
  moverColumna,
  moverTarjeta,
  noteBacklinks,
  notesCiting,
  POR_PAGINA,
  ponerNotaEnColumna,
  quitarTarjeta,
  renombrarColumna,
  tableros as tablerosIpc,
  unciteAnnotation,
  updateNote
} from '$core/ipc';
import type {
  Annotation,
  AnnotationCounts,
  AnnotationKind,
  Board,
  BoardColumn,
  BoardLimits,
  LibraryAnnotation,
  Note,
  StudyCounts,
  VocabularyItem
} from '$lib/bindings';
import { textos } from '$lib/i18n';
import { notificar } from '$ui';

export interface OpcionesCoordinadorEstudio {
  avisarDeFallo: (causa: unknown) => void;
  alRefrescarAnotacionesDelDocumento: () => Promise<void>;
}

export function crearCoordinadorEstudio(opciones: OpcionesCoordinadorEstudio) {
  let notas = $state<Note[]>([]);
  let notaAbierta = $state<Note | null>(null);
  let retroenlaces = $state<Note[]>([]);
  let vistaDeEstudio = $state('notas');
  let anotacionesDeLaBiblioteca = $state<LibraryAnnotation[]>([]);
  let anotacionAbiertaEnEstudio = $state<LibraryAnnotation | null>(null);
  let palabraAbiertaEnEstudio = $state<VocabularyItem | null>(null);
  let vocabulario = $state<VocabularyItem[]>([]);

  let tableros = $state<Board[]>([]);
  let tableroActivo = $state<string | null>(null);
  let columnasDelTablero = $state<BoardColumn[]>([]);
  let limitesDelTablero = $state<BoardLimits>({ columns: 8, cards: 120 });

  let cuentasDeAnotaciones = $state<AnnotationCounts | null>(null);
  let cuentasDeTarjetas = $state<StudyCounts | null>(null);
  let claseDeAnotacion = $state<AnnotationKind | null>(null);

  let historialDeAnotacion = $state<Annotation[]>([]);
  let pasajesCitados = $state<LibraryAnnotation[]>([]);
  let notasQueCitanLaAnotacion = $state<Note[]>([]);

  let limiteNotas = $state(POR_PAGINA);
  let limiteAnotaciones = $state(POR_PAGINA);
  let limiteVocabulario = $state(POR_PAGINA);
  let limiteTableros = $state(POR_PAGINA);

  const T = () => textos();
  const hayMas = (cuantas: number, limite: number) => cuantas >= limite;

  async function refrescarNotas() {
    notas = await listNotes(limiteNotas);
  }

  async function refrescarTableros() {
    tableros = await tablerosIpc(limiteTableros);
    if (tableroActivo && !tableros.some((t) => t.id === tableroActivo)) {
      tableroActivo = null;
      columnasDelTablero = [];
    }
  }

  async function refrescarLimites() {
    limitesDelTablero = await limitesDeTablero();
  }

  async function refrescarVocabulario() {
    try {
      vocabulario = await listVocabulary(limiteVocabulario);
    } catch {
      vocabulario = [];
    }
  }

  async function refrescarAnotacionesDeLaBiblioteca() {
    try {
      anotacionesDeLaBiblioteca = await libraryAnnotations(
        claseDeAnotacion ?? undefined,
        limiteAnotaciones
      );
      cuentasDeAnotaciones = await cuentasDeAnotacionesIpc();
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function refrescarAlEntrar() {
    try {
      cuentasDeAnotaciones = await cuentasDeAnotacionesIpc();
      cuentasDeTarjetas = await cuentasDeEstudio();
      await refrescarNotas();
      await refrescarTableros();
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function abrirNota(nota: Note) {
    notaAbierta = nota;
    retroenlaces = await noteBacklinks(nota.id);
  }

  async function abrirNotaPorId(id: string) {
    try {
      const nota = await findNote(id);
      if (!nota) return;
      vistaDeEstudio = 'notas';
      await abrirNota(nota);
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function crearNota(titulo: string, cuerpo: string, silencioso = false) {
    try {
      const nota = await createNote(titulo, cuerpo);
      await refrescarNotas();
      await abrirNota(nota);
      if (!silencioso) notificar.exito(T().avisos.notaGuardada);
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function guardarNota(id: string, titulo: string, cuerpo: string, silencioso = false) {
    try {
      const nota = await updateNote(id, titulo, cuerpo);
      await refrescarNotas();
      if (!silencioso || notaAbierta?.id === nota.id) notaAbierta = nota;
      if (!silencioso) notificar.exito(T().avisos.notaGuardada);
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function borrarNota(id: string) {
    try {
      await deleteNote(id);
      await refrescarNotas();
      notaAbierta = null;
      retroenlaces = [];
      notificar.exito(T().avisos.notaBorrada);
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function abrirTablero(id: string) {
    try {
      tableroActivo = id;
      columnasDelTablero = await columnasDeTablero(id);
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  function cerrarTablero() {
    tableroActivo = null;
    columnasDelTablero = [];
  }

  async function crearTablero(titulo: string, columnas: string[]) {
    try {
      const tablero = await crearTableroIpc(titulo, columnas);
      await refrescarTableros();
      await abrirTablero(tablero.id);
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function borrarTablero(id: string) {
    try {
      await borrarTableroIpc(id);
      await refrescarTableros();
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function conElTablero(accion: (id: string) => Promise<BoardColumn[]>) {
    if (!tableroActivo) return;
    try {
      columnasDelTablero = await accion(tableroActivo);
      await refrescarTableros();
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function refrescarPasajes() {
    if (!notaAbierta) {
      pasajesCitados = [];
      return;
    }
    try {
      pasajesCitados = await citedAnnotations(notaAbierta.id);
    } catch {
      pasajesCitados = [];
    }
  }

  async function refrescarNotasQueCitan() {
    if (!anotacionAbiertaEnEstudio) {
      notasQueCitanLaAnotacion = [];
      return;
    }
    try {
      notasQueCitanLaAnotacion = await notesCiting(anotacionAbiertaEnEstudio.annotation.id);
    } catch {
      notasQueCitanLaAnotacion = [];
    }
  }

  async function citarPasaje(noteId: string, annotationId: string) {
    try {
      await citeAnnotation(noteId, annotationId);
      await refrescarNotasQueCitan();
      await refrescarPasajes();
      notificar.exito(T().avisos.pasajeCitado);
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function quitarPasaje(noteId: string, annotationId: string) {
    try {
      await unciteAnnotation(noteId, annotationId);
      await refrescarPasajes();
      await refrescarNotasQueCitan();
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function verHistorial(id: string) {
    try {
      historialDeAnotacion = await annotationHistory(id);
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function borrarAnotacionDeLaBiblioteca(id: string) {
    try {
      await deleteAnnotation(id);
      await refrescarAnotacionesDeLaBiblioteca();
      notificar.exito(T().avisos.anotacionBorrada);
      await opciones.alRefrescarAnotacionesDelDocumento();
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function borrarPalabra(id: string) {
    try {
      await deleteVocabulary(id);
      await refrescarVocabulario();
      notificar.exito(T().avisos.palabraBorrada);
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  async function borrarVocabulario() {
    try {
      await clearVocabulary();
      await refrescarVocabulario();
      notificar.exito(T().avisos.vocabularioBorrado);
    } catch (e) {
      opciones.avisarDeFallo(e);
    }
  }

  function limpiarTrasBorrado(alcance: 'historial' | 'anotaciones' | 'biblioteca') {
    if (alcance === 'anotaciones' || alcance === 'biblioteca') {
      notaAbierta = null;
      retroenlaces = [];
      anotacionesDeLaBiblioteca = [];
      void refrescarNotas();
      void refrescarTableros();
    }
    if (alcance === 'biblioteca') {
      vocabulario = [];
    }
  }

  return {
    get notas() {
      return notas;
    },
    get notaAbierta() {
      return notaAbierta;
    },
    get retroenlaces() {
      return retroenlaces;
    },
    get vistaDeEstudio() {
      return vistaDeEstudio;
    },
    set vistaDeEstudio(v: string) {
      vistaDeEstudio = v;
    },
    get anotacionesDeLaBiblioteca() {
      return anotacionesDeLaBiblioteca;
    },
    get anotacionAbiertaEnEstudio() {
      return anotacionAbiertaEnEstudio;
    },
    set anotacionAbiertaEnEstudio(v: LibraryAnnotation | null) {
      anotacionAbiertaEnEstudio = v;
    },
    get palabraAbiertaEnEstudio() {
      return palabraAbiertaEnEstudio;
    },
    set palabraAbiertaEnEstudio(v: VocabularyItem | null) {
      palabraAbiertaEnEstudio = v;
    },
    get vocabulario() {
      return vocabulario;
    },
    get tableros() {
      return tableros;
    },
    get tableroActivo() {
      return tableroActivo;
    },
    get columnasDelTablero() {
      return columnasDelTablero;
    },
    get limitesDelTablero() {
      return limitesDelTablero;
    },
    get cuentasDeAnotaciones() {
      return cuentasDeAnotaciones;
    },
    get cuentasDeTarjetas() {
      return cuentasDeTarjetas;
    },
    get claseDeAnotacion() {
      return claseDeAnotacion;
    },
    set claseDeAnotacion(v: AnnotationKind | null) {
      claseDeAnotacion = v;
    },
    get historialDeAnotacion() {
      return historialDeAnotacion;
    },
    set historialDeAnotacion(v: Annotation[]) {
      historialDeAnotacion = v;
    },
    get pasajesCitados() {
      return pasajesCitados;
    },
    get notasQueCitanLaAnotacion() {
      return notasQueCitanLaAnotacion;
    },
    masNotas: () =>
      hayMas(notas.length, limiteNotas)
        ? () => {
            limiteNotas += POR_PAGINA;
            void refrescarNotas();
          }
        : undefined,
    masAnotaciones: () =>
      hayMas(anotacionesDeLaBiblioteca.length, limiteAnotaciones)
        ? () => {
            limiteAnotaciones += POR_PAGINA;
            void refrescarAnotacionesDeLaBiblioteca();
          }
        : undefined,
    masVocabulario: () =>
      hayMas(vocabulario.length, limiteVocabulario)
        ? () => {
            limiteVocabulario += POR_PAGINA;
            void refrescarVocabulario();
          }
        : undefined,
    masTableros: () =>
      hayMas(tableros.length, limiteTableros)
        ? () => {
            limiteTableros += POR_PAGINA;
            void refrescarTableros();
          }
        : undefined,
    refrescarNotas,
    refrescarTableros,
    refrescarLimites,
    refrescarVocabulario,
    refrescarAnotacionesDeLaBiblioteca,
    refrescarAlEntrar,
    refrescarPasajes,
    refrescarNotasQueCitan,
    abrirNota,
    abrirNotaPorId,
    crearNota,
    guardarNota,
    borrarNota,
    abrirTablero,
    cerrarTablero,
    crearTablero,
    borrarTablero,
    anadirColumna: (titulo: string) => void conElTablero((id) => anadirColumna(id, titulo)),
    renombrarColumna: (columna: string, titulo: string) =>
      void conElTablero((id) => renombrarColumna(id, columna, titulo)),
    borrarColumna: (columna: string) => void conElTablero((id) => borrarColumna(id, columna)),
    moverColumna: (columna: string, lugar: number) =>
      void conElTablero((id) => moverColumna(id, columna, lugar)),
    ponerNotaEnColumna: (columna: string, nota: string) =>
      void conElTablero((id) => ponerNotaEnColumna(id, columna, nota)),
    enlazarEnColumna: (columna: string, destino: Parameters<typeof enlazarEnColumna>[2]) =>
      void conElTablero((id) => enlazarEnColumna(id, columna, destino)),
    crearNotaEnColumna: (columna: string, titulo: string) =>
      void conElTablero(async (id) => {
        const columnas = await crearNotaEnColumna(id, columna, titulo, '');
        await refrescarNotas();
        return columnas;
      }),
    moverTarjeta: (tarjeta: string, columna: string, lugar: number) =>
      void conElTablero((id) => moverTarjeta(id, tarjeta, columna, lugar)),
    quitarTarjeta: (tarjeta: string) => void conElTablero((id) => quitarTarjeta(id, tarjeta)),
    citarPasaje,
    quitarPasaje,
    verHistorial,
    borrarAnotacionDeLaBiblioteca,
    borrarPalabra,
    borrarVocabulario,
    limpiarTrasBorrado
  };
}
