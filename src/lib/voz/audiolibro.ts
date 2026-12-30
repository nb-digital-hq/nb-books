/**
 * Lo del audiolibro que no necesita ni ventana ni audio, para poder probarlo.
 *
 * Contrato: `docs/architecture/voice-services.md`, sección 5.3.
 */

import type { AudiobookLine, Locator } from '$lib/bindings';

/** Lo que dura algo: necesita un principio y un final. */
interface Tramo {
  startMs: number;
  endMs: number;
}

/**
 * El tramo que suena en `ms`, o -1. Van en orden, así que basta una búsqueda
 * binaria: en un libro son miles y se pregunta varias veces por segundo.
 */
export function tramoEn(tramos: readonly Tramo[], ms: number): number {
  let bajo = 0;
  let alto = tramos.length - 1;
  while (bajo <= alto) {
    const medio = (bajo + alto) >> 1;
    const tramo = tramos[medio];
    if (!tramo) return -1;
    if (ms < tramo.startMs) alto = medio - 1;
    else if (ms >= tramo.endMs) bajo = medio + 1;
    else return medio;
  }
  return -1;
}

/** `1:02:09`, o `2:09` si no llega a la hora. */
export function reloj(ms: number): string {
  const total = Math.max(0, Math.floor(ms / 1000));
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = String(total % 60).padStart(2, '0');
  return h > 0 ? `${h}:${String(m).padStart(2, '0')}:${s}` : `${m}:${s}`;
}

export { tituloDeCapitulo } from '$core/titulos';

/** Cómo se apaga: a los minutos, al acabar el capítulo, o nada. */
export type Sueno = { tipo: 'minutos'; minutos: number } | { tipo: 'capitulo' };

/** Los minutos que se ofrecen. */
export const MINUTOS_DE_SUENO = [10, 15, 30, 45, 60, 90] as const;

/** Lo que tarda en apagarse la voz: cortarla en seco despierta. */
export const APAGADO_MS = 12_000;

/** El volumen que toca cuando faltan `quedan` ms para dormir. */
export function volumenAlDormir(quedan: number): number {
  return Math.min(1, Math.max(0, quedan / APAGADO_MS));
}

/** Las velocidades que se ofrecen: la voz se entiende en todas. */
export const VELOCIDADES = [0.75, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2] as const;

/**
 * El sitio exacto de una frase. Una marca es un fragmento de hasta minuto y medio:
 * abrir el libro por ella devolvía al lector a algo que ya había oído.
 */
export function enLaFrase(marca: Locator, linea: AudiobookLine | null): Locator {
  if (linea?.offset == null) return marca;
  return {
    ...marca,
    locations: { ...marca.locations, fragments: [`#char=${linea.offset}`] },
    text: { highlight: linea.text }
  };
}
