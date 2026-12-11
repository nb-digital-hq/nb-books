import type { AiProbe, AiProviderStatus, AiReport, AiSend } from '$lib/bindings';
import type { NombreDeIcono } from '../iconos';

/** El proveedor de IA externo, agrupado en un solo objeto para el paquete de arranque. */
export interface EstadoDeIa {
  proveedor: AiProviderStatus | null;
  prueba: AiProbe | null;
  probando: boolean;
  envios: AiSend[];
  reportes: AiReport[];
}

export type AccionDeIa =
  | 'probar'
  | 'autorizarYProbar'
  | 'descartarPrueba'
  | 'guardarClave'
  | 'borrarClave'
  | 'borrarEnvios'
  | 'borrarReportes'
  | 'exportarReportes';

/** Las secciones de Ajustes. */
export type SeccionDeAjustes =
  | 'actualizaciones'
  | 'diagnostico'
  | 'almacenamiento'
  | 'permisos'
  | 'atajos'
  | 'apariencia'
  | 'accesibilidad'
  | 'idioma'
  | 'voz'
  | 'modelos'
  | 'red'
  | 'privacidad'
  | 'hub'
  | 'telefonos'
  | 'indice'
  | 'biblioteca'
  | 'acerca';

/** Los tres alcances de borrado que ofrece Ajustes. */
export type AlcanceDeBorrado = 'historial' | 'anotaciones' | 'biblioteca';

/** Las seis categorías canónicas de Ajustes de la suite, en su orden. */
export type CategoriaDeAjustes =
  | 'biblioteca'
  | 'apariencia'
  | 'hub'
  | 'atajos'
  | 'privacidad'
  | 'acerca';

/**
 * El índice de Ajustes: las seis categorías comunes a toda la suite. La
 * categoría de dominio, Biblioteca, reúne todo lo que es propio de leer: la
 * biblioteca, el almacenamiento y el índice, la voz y los modelos.
 */
export const SECCIONES_AJUSTES: ReadonlyArray<
  readonly [CategoriaDeAjustes, NombreDeIcono, string]
> = [
  ['biblioteca', 'biblioteca', 'biblioteca'],
  ['apariencia', 'apariencia', 'apariencia'],
  ['hub', 'enlace', 'hubSeccion'],
  ['atajos', 'teclado', 'atajos'],
  ['privacidad', 'privacidad', 'privacidadSeccion'],
  ['acerca', 'informacion', 'acercaDe']
];

/**
 * La categoría a la que pertenece una sección. Las secciones siguen existiendo
 * como destino —un aviso puede llevar directamente a «permisos» o a «voz»—, pero
 * ya no tienen entrada propia en el índice.
 */
export function categoriaDe(seccion: SeccionDeAjustes): CategoriaDeAjustes {
  switch (seccion) {
    case 'biblioteca':
    case 'almacenamiento':
    case 'indice':
    case 'voz':
    case 'modelos':
      return 'biblioteca';
    case 'apariencia':
    case 'accesibilidad':
    case 'idioma':
      return 'apariencia';
    case 'hub':
    case 'telefonos':
      return 'hub';
    case 'atajos':
      return 'atajos';
    case 'privacidad':
    case 'red':
    case 'permisos':
      return 'privacidad';
    case 'acerca':
    case 'diagnostico':
    case 'actualizaciones':
      return 'acerca';
  }
}

export const PROTOCOLOS_DE_IA = ['none', 'openai', 'anthropic'] as const;
export const GENERADORES_DE_IA = ['local', 'external'] as const;
export const ORIGENES_DE_VOZ = ['local', 'neural', 'remote'] as const;
export const MEMORIAS_DE_IA = [512, 1024, 2048, 4096] as const;
export const TOPES = [20, 30, 40] as const;

export function hilosOfrecidos(nucleos: number): number[] {
  return [0, ...[1, 2, 4, 8, 16, 32].filter((n) => n <= nucleos - 1)];
}

export function anfitrionDe(escrito: string): string {
  const limpio = escrito.trim().replace(/^https?:\/\//, '');
  const autoridad = limpio.split(/[/?#]/)[0] ?? '';
  return (autoridad.split('@').pop() ?? '').replace(/:\d+$/, '').toLowerCase();
}
