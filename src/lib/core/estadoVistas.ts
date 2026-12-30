/**
 * Estado de las vistas que sobrevive entre sesiones (`nb-books:estado-vistas`).
 *
 * Igual que `ns:estado-vistas` de NB Sound: al volver a abrir, la aplicación está
 * donde se dejó —destino, pestaña de la biblioteca, orden y filtro, colección o
 * estantería, autor abierto, página de la biblioteca, barra
 * lateral plegada, sección de Ajustes, vista de Estudio y, si se cerró leyendo,
 * el libro que estaba abierto, que se reabre donde se dejó—. Lo
 * El desplazamiento de cada vista se guarda aparte, en `desplazamientoVistas.ts`. Lo
 * escrito en las cajas de búsqueda **no** se guarda: se abre limpio.
 *
 * Vive en el almacenamiento del webview, que es de este equipo. Si no está o está
 * dañado se sigue con lo de fábrica: es comodidad, no un dato del usuario.
 * La forma de la rejilla y el tamaño de página ya se guardan como preferencias del
 * runtime (`library_view`, `library_page_size`) y no se duplican aquí.
 */
import type { BrowseFilter, BrowseSort, CollectionSummary, Shelf } from '$lib/bindings';

export const CLAVE_ESTADO_VISTAS = 'nb-books:estado-vistas';

/** Los destinos que tiene sentido reabrir: el lector y la búsqueda dependen de la sesión. */
export const DESTINOS_RESTAURABLES = [
  'inicio',
  'biblioteca',
  'perfil',
  'audiolibros',
  'estudio',
  'ajustes'
] as const;
export type DestinoRestaurable = (typeof DESTINOS_RESTAURABLES)[number];

export const PESTANAS_BIBLIOTECA = ['libros', 'series', 'colecciones', 'autores'] as const;
export type PestanaBiblioteca = (typeof PESTANAS_BIBLIOTECA)[number];

const ORDENES: readonly BrowseSort[] = [
  'title',
  'author',
  'addedAt',
  'progress',
  'series',
  'published',
  'lastRead'
];
const FILTROS_SIN_VALOR = [
  'all',
  'unavailable',
  'duplicates',
  'audiobook',
  'withoutAudiobook',
  'inProgress'
] as const;
const FILTROS_CON_VALOR = [
  'author',
  'series',
  'subject',
  'collection',
  'language',
  'format',
  'year'
] as const;

export interface EstadoVistas {
  destino?: DestinoRestaurable;
  pestanaBiblioteca?: PestanaBiblioteca;
  orden?: BrowseSort;
  ascendente?: boolean;
  filtro?: BrowseFilter;
  coleccion?: Pick<CollectionSummary, 'id' | 'name'> | null;
  estanteria?: Pick<Shelf, 'kind' | 'key' | 'label'> | null;
  /** El autor cuya página estaba abierta en la pestaña Autores. */
  autor?: string;
  plegada?: boolean;
  seccionDeAjustes?: string;
  vistaDeEstudio?: string;
  /** La página de la biblioteca en la que se estaba. */
  paginaDeBiblioteca?: number;
  /**
   * El archivo abierto en el lector al cerrar. Solo el identificador: la
   * posición la guarda el runtime como progreso, que es su dueño.
   */
  libroAbierto?: string;
}

/** Tope de páginas aceptado: lo de fuera es basura, no un dato. */
const MAX_PAGINA = 100_000;

const texto = (v: unknown, max = 200): v is string => typeof v === 'string' && v.length <= max;

function filtroValido(v: unknown): BrowseFilter | undefined {
  if (!v || typeof v !== 'object') return undefined;
  const f = v as { kind?: unknown; value?: unknown };
  if ((FILTROS_SIN_VALOR as readonly unknown[]).includes(f.kind))
    return { kind: f.kind } as BrowseFilter;
  if ((FILTROS_CON_VALOR as readonly unknown[]).includes(f.kind) && texto(f.value, 400))
    return { kind: f.kind, value: f.value } as BrowseFilter;
  return undefined;
}

function paginaValida(v: unknown): number | undefined {
  return typeof v === 'number' && Number.isInteger(v) && v >= 1 && v <= MAX_PAGINA ? v : undefined;
}

/**
 * Dónde estaba dentro de la biblioteca: la colección, la estantería o el autor
 * abiertos. Aparte para que `analizarEstadoVistas` siga leyéndose de un vistazo.
 */
function leerUbicacion(v: Record<string, unknown>, r: EstadoVistas): void {
  const c = v.coleccion as { id?: unknown; name?: unknown } | null | undefined;
  if (c && texto(c.id) && texto(c.name, 400)) r.coleccion = { id: c.id, name: c.name };
  const e = v.estanteria as { kind?: unknown; key?: unknown; label?: unknown } | null | undefined;
  if (e && texto(e.kind) && texto(e.key, 400) && texto(e.label, 400))
    r.estanteria = { kind: e.kind, key: e.key, label: e.label } as EstadoVistas['estanteria'];
  if (texto(v.autor, 400) && v.autor.trim() !== '') r.autor = v.autor;
}

/** Lo de fuera de la biblioteca: la barra plegada, Ajustes, Estudio y el libro abierto. */
function leerCarcasa(v: Record<string, unknown>, r: EstadoVistas): void {
  if (typeof v.plegada === 'boolean') r.plegada = v.plegada;
  if (texto(v.seccionDeAjustes, 40)) r.seccionDeAjustes = v.seccionDeAjustes;
  if (texto(v.vistaDeEstudio, 40)) r.vistaDeEstudio = v.vistaDeEstudio;
  if (texto(v.libroAbierto, 200) && /^[\w:-]+$/.test(v.libroAbierto))
    r.libroAbierto = v.libroAbierto;
}

/** Valida campo a campo: lo que no encaja se descarta sin tumbar el resto. */
export function analizarEstadoVistas(crudo: string | null): EstadoVistas {
  let v: Record<string, unknown>;
  try {
    const leido = JSON.parse(crudo ?? 'null');
    if (!leido || typeof leido !== 'object' || Array.isArray(leido)) return {};
    v = leido as Record<string, unknown>;
  } catch {
    return {};
  }
  const r: EstadoVistas = {};
  if ((DESTINOS_RESTAURABLES as readonly unknown[]).includes(v.destino))
    r.destino = v.destino as DestinoRestaurable;
  if ((PESTANAS_BIBLIOTECA as readonly unknown[]).includes(v.pestanaBiblioteca))
    r.pestanaBiblioteca = v.pestanaBiblioteca as PestanaBiblioteca;
  if ((ORDENES as readonly unknown[]).includes(v.orden)) r.orden = v.orden as BrowseSort;
  if (typeof v.ascendente === 'boolean') r.ascendente = v.ascendente;
  const filtro = filtroValido(v.filtro);
  if (filtro) r.filtro = filtro;
  leerUbicacion(v, r);
  leerCarcasa(v, r);
  const pagina = paginaValida(v.paginaDeBiblioteca);
  if (pagina) r.paginaDeBiblioteca = pagina;
  // Un filtro de colección sin su colección no se puede pintar: se vuelve a todo.
  if (r.filtro?.kind === 'collection' && r.coleccion?.id !== r.filtro.value) {
    r.filtro = { kind: 'all' };
    r.coleccion = null;
  }
  return r;
}

export function leerEstadoVistas(
  almacen: Pick<Storage, 'getItem'> | null = almacenLocal()
): EstadoVistas {
  try {
    return analizarEstadoVistas(almacen?.getItem(CLAVE_ESTADO_VISTAS) ?? null);
  } catch {
    return {};
  }
}

export function guardarEstadoVistas(
  estado: EstadoVistas,
  almacen: Pick<Storage, 'setItem'> | null = almacenLocal()
): void {
  try {
    almacen?.setItem(CLAVE_ESTADO_VISTAS, JSON.stringify(estado));
  } catch {
    /* Sin almacenamiento (cuota, modo privado): se sigue sin recordar. */
  }
}

function almacenLocal(): Storage | null {
  try {
    return typeof localStorage === 'undefined' ? null : localStorage;
  } catch {
    return null;
  }
}
