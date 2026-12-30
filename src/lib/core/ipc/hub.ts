/**
 * Comandos y eventos para la integración local con NB Hub y copias automáticas.
 *
 * Separado de `index.ts` para no añadir peso al paquete de arranque.
 */

import type {
  CambioFrecuenciaCopia,
  CompraLibro,
  EstadoCopia,
  EstadoEnlaceHub,
  EstadoLlave,
  EstadoModelosSuite,
  EstadoSuite,
  FrecuenciaCopia,
  LecturaPorTema,
  PuentesSuite,
  RecomendacionModelo,
  RevisionCopia
} from '$lib/bindings';

import { actualizacionDelHub } from './ficha';
import { call, elegirCarpetaDeCopia, escucharEvento } from './index';

export function estadoEnlaceHub(): Promise<EstadoEnlaceHub> {
  return call<EstadoEnlaceHub>('hub_estado');
}

/**
 * Si NB Hub administra esta copia: la instaló él, o está vinculado y con
 * permisos recordados. Entonces las copias automáticas, los modelos y los
 * teléfonos se gestionan desde allí y Ajustes solo lo dice.
 *
 * Cualquier fallo cuenta como «no administrada»: sin NB Hub, NB Books tiene que
 * seguir haciéndolo todo por su cuenta.
 */
export async function hubAdministra(): Promise<boolean> {
  const [estado, instaladaPorHub] = await Promise.all([
    estadoEnlaceHub().catch(() => null),
    actualizacionDelHub().catch(() => false)
  ]);
  return instaladaPorHub || (estado?.disponible === true && (estado.recordadas ?? 0) > 0);
}

export function responderHub(id: string, permitir: boolean): Promise<void> {
  return call<void>('hub_responder', { id, permitir });
}

export function revocarHub(): Promise<void> {
  return call<void>('hub_revocar');
}

export function permitirSolicitudesHub(): Promise<void> {
  return call<void>('hub_permitir_solicitudes');
}

export function consultarFrecuenciaCopia(): Promise<FrecuenciaCopia> {
  return call<FrecuenciaCopia>('copia_frecuencia_estado');
}

export function cambiarFrecuenciaCopia(
  revision: RevisionCopia,
  dias: number
): Promise<CambioFrecuenciaCopia> {
  return call<CambioFrecuenciaCopia>('copia_frecuencia', { revision, dias });
}

export function estadoCopiaAutomatica(): Promise<EstadoCopia> {
  return call<EstadoCopia>('copia_estado');
}

export async function elegirCarpetaCopiaAutomatica(titulo: string): Promise<EstadoCopia | null> {
  const path = await elegirCarpetaDeCopia(titulo);
  if (!path) return null;
  return call<EstadoCopia>('copia_elegir_carpeta', { path });
}

/* Módulos de NB Hub 1.1 (contrato de integración de la suite). */

export function estadoSuite(): Promise<EstadoSuite> {
  return call<EstadoSuite>('suite_estado');
}

export function publicarEnTablero(activo: boolean): Promise<EstadoSuite> {
  return call<EstadoSuite>('suite_tablero', { activo });
}

export function estadoLlaveSuite(): Promise<EstadoLlave> {
  return call<EstadoLlave>('suite_llave_estado');
}

export function usarLlaveSuite(frase: string, custodiar: boolean): Promise<EstadoLlave> {
  return call<EstadoLlave>('suite_llave_usar', { frase, custodiar });
}

export function olvidarLlaveSuite(): Promise<EstadoLlave> {
  return call<EstadoLlave>('suite_llave_olvidar');
}

export function restaurarCopiaCifrada(path: string): Promise<void> {
  return call<void>('suite_copia_restaurar', { path });
}

export function modelosSuite(): Promise<EstadoModelosSuite> {
  return call<EstadoModelosSuite>('suite_modelos');
}

export function puentesSuite(): Promise<PuentesSuite> {
  return call<PuentesSuite>('suite_puentes');
}

export function fijarPuente(id: string, activo: boolean): Promise<PuentesSuite> {
  return call<PuentesSuite>('suite_puente', { id, activo });
}

export function fijarMetaLectura(minutos: number): Promise<PuentesSuite> {
  return call<PuentesSuite>('suite_meta_lectura', { minutos });
}

export function anotarCompraLibro(compra: CompraLibro): Promise<PuentesSuite> {
  return call<PuentesSuite>('suite_compra', { compra });
}

/** Decimales ISO 4217 de la moneda; misma tabla que `decimales_iso` en Rust (COP = 2). */
export function decimalesIso(moneda: string): number {
  if (/^(BIF|CLP|DJF|GNF|ISK|JPY|KMF|KRW|PYG|RWF|UGX|UYI|VND|VUV|XAF|XOF|XPF)$/.test(moneda))
    return 0;
  if (/^(BHD|IQD|JOD|KWD|LYD|OMR|TND)$/.test(moneda)) return 3;
  if (/^(CLF|UYW)$/.test(moneda)) return 4;
  return 2;
}

/** Pone o pausa la música de lectura en NB Sound. */
export function musicaDeLectura(): Promise<void> {
  return call<void>('suite_musica');
}

/** Libros de la biblioteca para los temas de salud que publica NB SelfCare (puente `lecturas`). */
export function lecturasDeSalud(): Promise<LecturaPorTema[]> {
  return call<LecturaPorTema[]>('suite_lecturas');
}

/** Abre una ruta interna `nb-books://…` por la misma vía que las órdenes del tablero. */
export function abrirRutaSuite(ruta: string): Promise<void> {
  return call<void>('suite_abrir_ruta', { enlace: ruta });
}

/** Lo que pide el tablero de NB Hub al abrir NB Books (`suite:peticion`). */
export type PeticionSuite =
  | { tipo: 'abrir'; ruta: string | null }
  | { tipo: 'buscar'; texto: string };

/** Destino de una ruta interna `nb-books://…` de Spotlight NB o del tablero. */
export type DestinoSuite =
  | { tipo: 'archivo'; fileId: string }
  | { tipo: 'pasaje'; fileId: string; locator: unknown };

const ID = /^[A-Za-z0-9_-]{1,128}$/;

/**
 * Interpreta una ruta `nb-books://libro/<id>` (también la antigua `nb-books://archivo/<id>`) o
 * `nb-books://pasaje/<id>/<locator hex>`: el mismo valor que `Resultado.accion` de Spotlight.
 */
export function interpretarRutaSuite(ruta: string | null | undefined): DestinoSuite | null {
  if (!ruta?.startsWith('nb-books://') || ruta.length > 1024) return null;
  const [tipo, fileId, hex] = ruta.slice('nb-books://'.length).split('/');
  if (!fileId || !ID.test(fileId)) return null;
  if ((tipo === 'libro' || tipo === 'archivo') && hex === undefined)
    return { tipo: 'archivo', fileId };
  if (tipo === 'pasaje' && hex && /^(?:[0-9a-f]{2})+$/.test(hex)) {
    try {
      const bytes = new Uint8Array((hex.match(/../g) ?? []).map((b) => parseInt(b, 16)));
      const locator: unknown = JSON.parse(new TextDecoder().decode(bytes));
      if (locator && typeof locator === 'object') return { tipo: 'pasaje', fileId, locator };
    } catch {
      return null;
    }
  }
  return null;
}

export type {
  CambioFrecuenciaCopia,
  CompraLibro,
  EstadoCopia,
  EstadoEnlaceHub,
  EstadoLlave,
  EstadoModelosSuite,
  EstadoSuite,
  FrecuenciaCopia,
  PuentesSuite,
  RecomendacionModelo,
  RevisionCopia
};
export { escucharEvento };
