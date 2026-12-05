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
  | 'hub'
  | 'telefonos'
  | 'indice'
  | 'biblioteca'
  | 'acerca';

/** Los tres alcances de borrado que ofrece Ajustes. */
export type AlcanceDeBorrado = 'historial' | 'anotaciones' | 'biblioteca';

export const SECCIONES_AJUSTES: ReadonlyArray<readonly [SeccionDeAjustes, NombreDeIcono, string]> =
  [
    ['biblioteca', 'biblioteca', 'biblioteca'],
    ['almacenamiento', 'almacenamiento', 'almacenamiento'],
    ['voz', 'voz', 'voz'],
    ['apariencia', 'apariencia', 'apariencia'],
    ['hub', 'enlace', 'hubSeccion'],
    ['atajos', 'teclado', 'atajos'],
    ['permisos', 'red', 'permisosSeccion'],
    ['red', 'privacidad', 'red'],
    ['modelos', 'ia', 'modelos'],
    ['diagnostico', 'informacion', 'diagnostico'],
    ['acerca', 'informacion', 'acercaDe']
  ];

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
