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

/**
 * Las entradas del índice de Ajustes, en su orden.
 *
 * Una por tema, como en NB Sound: antes eran seis categorías y «Biblioteca»
 * juntaba raíces, copias, índice, voz e inteligencia artificial en una sola
 * página larga que costaba recorrer.
 */
export type CategoriaDeAjustes =
  | 'biblioteca'
  | 'almacenamiento'
  | 'indice'
  | 'voz'
  | 'modelos'
  | 'apariencia'
  | 'accesibilidad'
  | 'hub'
  | 'telefonos'
  | 'atajos'
  | 'privacidad'
  | 'acerca';

/** El índice de Ajustes: clave, icono y texto de cada entrada. */
export const SECCIONES_AJUSTES: ReadonlyArray<
  readonly [CategoriaDeAjustes, NombreDeIcono, string]
> = [
  ['biblioteca', 'biblioteca', 'biblioteca'],
  ['almacenamiento', 'almacenamiento', 'almacenamiento'],
  ['indice', 'buscar', 'busquedaSeccion'],
  ['voz', 'voz', 'vozSeccion'],
  ['modelos', 'ia', 'modelos'],
  ['apariencia', 'apariencia', 'apariencia'],
  ['accesibilidad', 'accesibilidad', 'accesibilidad'],
  ['hub', 'enlace', 'hubSeccion'],
  ['telefonos', 'telefono', 'movilSeccion'],
  ['atajos', 'teclado', 'atajos'],
  ['privacidad', 'privacidad', 'privacidadSeccion'],
  ['acerca', 'informacion', 'acercaDe']
];

/**
 * La entrada del índice a la que pertenece una sección. Las secciones siguen
 * existiendo como destino —un aviso puede llevar directamente a «permisos» o a
 * «diagnóstico»—, y las que comparten página se traen a la vista dentro de ella.
 */
export function categoriaDe(seccion: SeccionDeAjustes): CategoriaDeAjustes {
  switch (seccion) {
    case 'biblioteca':
    case 'almacenamiento':
    case 'indice':
    case 'voz':
    case 'modelos':
    case 'apariencia':
    case 'accesibilidad':
    case 'hub':
    case 'telefonos':
    case 'atajos':
    case 'privacidad':
    case 'acerca':
      return seccion;
    case 'idioma':
      return 'accesibilidad';
    case 'red':
    case 'permisos':
      return 'privacidad';
    case 'diagnostico':
    case 'actualizaciones':
      return 'acerca';
  }
}

export const PROTOCOLOS_DE_IA = ['none', 'openai', 'anthropic'] as const;
export const GENERADORES_DE_IA = ['local', 'external'] as const;
export const ORIGENES_DE_VOZ = ['local', 'announcer', 'neural', 'remote'] as const;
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

/**
 * Lo medido de una voz, dicho para quien escucha: el factor de tiempo real es lo que
 * tarda en decir un segundo, y a nadie le dice nada «0,15».
 */
export function lecturaDeVoz(
  factor: number,
  texto: (clave: string) => string,
  idioma: string
): string {
  const rapida = factor <= 1;
  const veces = new Intl.NumberFormat(idioma, { maximumFractionDigits: 1 }).format(
    rapida ? 1 / Math.max(factor, 0.01) : factor
  );
  return texto(rapida ? 'velocidadVozRapida' : 'velocidadVozLenta').replace('{n}', veces);
}
