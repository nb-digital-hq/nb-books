/**
 * La cola de una sesión de repaso.
 *
 * Lo que no se recuerda **vuelve al final de la misma sesión**, para no irse con la
 * duda, pero solo la primera respuesta se apunta: es la que dice si se recordaba.
 * Apuntar también la segunda alargaría el intervalo de algo que se acaba de leer.
 */

import type { ReviewRating, StudyCard } from '$lib/bindings';

export interface Turno {
  tarjeta: StudyCard;
  /** Si ya salió antes en esta sesión. Su respuesta no se apunta. */
  repite: boolean;
}

export interface Sesion {
  cola: readonly Turno[];
  /** Cuántas tarjetas distintas tenía al empezar. */
  total: number;
  respondidas: number;
  recordadas: number;
}

export function empezar(tarjetas: readonly StudyCard[]): Sesion {
  return {
    cola: tarjetas.map((tarjeta) => ({ tarjeta, repite: false })),
    total: tarjetas.length,
    respondidas: 0,
    recordadas: 0
  };
}

/** Lo que queda tras responder a la primera de la cola. */
export function responder(sesion: Sesion, nota: ReviewRating): Sesion {
  const [turno, ...resto] = sesion.cola;
  if (!turno) return sesion;
  const olvidada = nota === 'again';
  return {
    cola: olvidada ? [...resto, { tarjeta: turno.tarjeta, repite: true }] : resto,
    total: sesion.total,
    respondidas: sesion.respondidas + (turno.repite ? 0 : 1),
    recordadas: sesion.recordadas + (turno.repite || olvidada ? 0 : 1)
  };
}

/** Los minutos que se tarda, a unos doce segundos por tarjeta. Nunca menos de uno. */
export function minutosDeRepaso(tarjetas: number): number {
  return Math.max(1, Math.round((tarjetas * 12) / 60));
}

export type FalloDeTarjeta = 'faltanCampos' | 'faltanOpciones' | 'seContesta';

const llano = (texto: string): string =>
  texto
    .toLowerCase()
    .normalize('NFD')
    .replace(/[^\p{L}\p{N}\s]/gu, '')
    .replace(/\s+/g, ' ')
    .trim();

/**
 * Qué le falta a una tarjeta para poder guardarse: las mismas reglas que comprueba
 * el runtime, dichas antes para poder explicarlas.
 */
export function revisar(
  pregunta: string,
  respuesta: string,
  opciones: readonly string[] | null,
  correcta: number
): FalloDeTarjeta | null {
  if (opciones) {
    if (!pregunta.trim()) return 'faltanCampos';
    const llenas = opciones.filter((o) => o.trim());
    const distintas = new Set(llenas.map(llano));
    const valida = llenas.length >= 3 && distintas.size === llenas.length;
    return valida && opciones[correcta]?.trim() ? null : 'faltanOpciones';
  }
  if (!pregunta.trim() || !respuesta.trim()) return 'faltanCampos';
  return llano(pregunta) === llano(respuesta) ? 'seContesta' : null;
}
