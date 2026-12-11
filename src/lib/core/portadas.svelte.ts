/**
 * Revisiones reactivas de portadas por edición.
 *
 * Cuando una portada se descarga o recupera en segundo plano, solo sube la
 * revisión de esa edición (o la versión global si un lote recuperó varias) sin
 * desmontar la cuadrícula ni forzar una recarga destructiva.
 */

let versionGlobal = $state(0);
const porEdicion = $state<Record<string, number>>({});

/** Revisión numérica estable para componer la URL `portada://`. */
export function versionDePortada(editionId: string): number {
  return (porEdicion[editionId] ?? 0) + versionGlobal;
}

/** Invalida únicamente la portada de una edición concreta. */
export function refrescarPortada(editionId: string): void {
  porEdicion[editionId] = (porEdicion[editionId] ?? 0) + 1;
}

/** Invalida las portadas tras una recuperación en lote sin desmontar vistas. */
export function refrescarPortadas(): void {
  versionGlobal += 1;
}
