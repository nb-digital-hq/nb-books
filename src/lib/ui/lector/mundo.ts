/**
 * La aritmética de «Quién es quién»: qué nombres coinciden con lo escrito, con quién
 * sale cada uno y por dónde pasa cada línea. Sin DOM, para poder probarla.
 */

import type { BookWorld } from '$lib/bindings';

/** Un texto sin tildes ni mayúsculas, para buscar. */
export function plano(texto: string): string {
  return texto
    .normalize('NFD')
    .replace(/\p{Diacritic}/gu, '')
    .toLowerCase()
    .trim();
}

/** Un nombre con el que sale otro, y en cuántos pasajes. */
export interface Compania {
  indice: number;
  juntos: number;
}

/** Con quién sale el nombre de esa posición, de los que más a los que menos. */
export function companiaDe(mundo: BookWorld, indice: number): Compania[] {
  return mundo.links
    .filter((l) => l.a === indice || l.b === indice)
    .map((l) => ({ indice: l.a === indice ? l.b : l.a, juntos: l.together }))
    .sort((x, y) => y.juntos - x.juntos || x.indice - y.indice);
}

/** Una línea entre dos filas de la lista. */
export interface Arco {
  a: number;
  b: number;
  /** El atributo `d` del trazo. */
  trazo: string;
  /** De 0 a 1: cuánto pesa frente al cruce más repetido. */
  peso: number;
}

/**
 * Las líneas que unen a quienes salen juntos, a la derecha de la lista.
 *
 * Cada una sale del centro de una fila y vuelve en la otra, y se abre más cuanto más
 * lejos están: así las cortas quedan dentro de las largas y no se tapan. Con la
 * lista en el mismo orden, el dibujo es siempre el mismo.
 */
export function arcos(mundo: BookWorld, alto: number, ancho: number): Arco[] {
  const mayor = Math.max(1, ...mundo.links.map((l) => l.together));
  const lejos = Math.max(1, ...mundo.links.map((l) => Math.abs(l.b - l.a)));
  return mundo.links.map((l) => {
    const desde = (Math.min(l.a, l.b) + 0.5) * alto;
    const hasta = (Math.max(l.a, l.b) + 0.5) * alto;
    // Los dos puntos de control a la misma distancia: la curva llega a 3/4 de ella.
    const x = redondo(((ancho - 2) / 0.75) * Math.sqrt(Math.abs(l.b - l.a) / lejos));
    return {
      a: l.a,
      b: l.b,
      trazo: `M0 ${desde}C${x} ${desde} ${x} ${hasta} 0 ${hasta}`,
      peso: l.together / mayor
    };
  });
}

function redondo(n: number): number {
  return Math.round(n * 10) / 10;
}

/** Un trozo de texto, y si es uno de los nombres buscados. */
export interface Trozo {
  texto: string;
  nombre: boolean;
}

/**
 * Parte un pasaje por donde salen los nombres, sin distinguir tildes ni mayúsculas.
 */
export function senalar(texto: string, nombres: readonly string[]): Trozo[] {
  // Letra a letra, para que las posiciones de lo buscado sean las de lo escrito.
  const letras = Array.from(texto.normalize('NFC'));
  const sinTildes = letras.map(
    (letra) =>
      Array.from(
        letra
          .normalize('NFD')
          .replace(/\p{Diacritic}/gu, '')
          .toLowerCase()
      )[0] ?? ''
  );
  const buscados = nombres.map((n) => Array.from(plano(n))).filter((n) => n.length > 0);
  buscados.sort((a, b) => b.length - a.length);
  const deLetra = (i: number) => /[\p{L}\p{N}]/u.test(letras[i] ?? '');

  const trozos: Trozo[] = [];
  let suelto = 0;
  let i = 0;
  while (i < letras.length) {
    const inicio = i;
    const hallado = deLetra(inicio - 1)
      ? undefined
      : buscados.find(
          (n) => n.every((c, k) => sinTildes[inicio + k] === c) && !deLetra(inicio + n.length)
        );
    if (!hallado) {
      i += 1;
      continue;
    }
    if (inicio > suelto) {
      trozos.push({ texto: letras.slice(suelto, inicio).join(''), nombre: false });
    }
    i = inicio + hallado.length;
    trozos.push({ texto: letras.slice(inicio, i).join(''), nombre: true });
    suelto = i;
  }
  if (suelto < letras.length) trozos.push({ texto: letras.slice(suelto).join(''), nombre: false });
  return trozos;
}
