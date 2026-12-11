/**
 * Comandos y eventos para la integración local con NB Hub y copias automáticas.
 *
 * Separado de `index.ts` para no añadir peso al paquete de arranque.
 */

import type {
  CambioFrecuenciaCopia,
  EstadoCopia,
  EstadoEnlaceHub,
  FrecuenciaCopia,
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

export type { CambioFrecuenciaCopia, EstadoCopia, EstadoEnlaceHub, FrecuenciaCopia, RevisionCopia };
export { escucharEvento };
