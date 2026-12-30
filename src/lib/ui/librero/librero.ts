/**
 * El librero: qué grosor, qué alto y qué encuadernación tiene cada lomo, y en qué
 * balda cae. Sin dibujo ni DOM, para poder comprobarlo.
 */
import type { BrowseItem } from '$lib/bindings';

import { ADORNOS, type NombreDeAdorno } from './adornos';
import type { Decoracion } from './aspecto';

/** Un número que siempre es el mismo para el mismo texto. */
export function huella(texto: string): number {
  let h = 0x811c9dc5;
  for (let i = 0; i < texto.length; i += 1) {
    h ^= texto.charCodeAt(i);
    h = Math.imul(h, 0x01000193);
  }
  h = Math.imul(h ^ (h >>> 15), 0x85ebca77);
  return (h ^ (h >>> 13)) >>> 0;
}

/** El de un libro del que no se sabe lo largo que es. */
export const GROSOR_MEDIO = 38;
const [MAS_FINO, MAS_GRUESO] = [24, 88];

/**
 * El grosor de un lomo, en píxeles.
 *
 * Crece con la raíz de lo largo: en proporción directa, un tomo de mil páginas
 * ocuparía media balda y un relato no tendría sitio ni para su título.
 */
export function grosorDe(fragmentos: number | undefined): number {
  if (!fragmentos) return GROSOR_MEDIO;
  return Math.round(Math.min(MAS_GRUESO, Math.max(MAS_FINO, 10 + 1.95 * Math.sqrt(fragmentos))));
}

export const ENCUADERNACIONES = ['lisa', 'nervios', 'etiqueta', 'filetes', 'bolsillo'] as const;
export type Encuadernacion = (typeof ENCUADERNACIONES)[number];

/** Lo que mide de alto el hueco de una balda. */
export const HUECO = 224;

export interface Lomo {
  ancho: number;
  alto: number;
  encuadernacion: Encuadernacion;
}

type LoQueSeMira = Pick<BrowseItem, 'editionId' | 'seriesTitle'>;

/** Los tomos de una serie salen iguales, como en una estantería de verdad. */
export function lomoDe(item: LoQueSeMira, fragmentos: number | undefined): Lomo {
  const h = huella(item.seriesTitle ? `serie:${item.seriesTitle}` : item.editionId);
  return {
    ancho: grosorDe(fragmentos),
    alto: 164 + (h % 9) * 5,
    encuadernacion: ENCUADERNACIONES[(h >>> 8) % ENCUADERNACIONES.length] as Encuadernacion
  };
}

/** Desde qué grosor el título va en dos renglones, y desde cuál con letra mayor. */
export const DOS_RENGLONES = 40;
export const LETRA_MAYOR = 56;

/** Lo que ocupa una letra del título a lo largo del lomo, y lo que no es título. */
const [LETRA, LETRA_GRANDE, BORDES, NERVIOS, SITIO_DEL_AUTOR] = [7.6, 8.8, 26, 48, 46];

/**
 * Si el autor cabe sin recortar el título, que es lo que se busca en un lomo. En uno
 * ancho el título va en dos renglones.
 */
export function cabeElAutor(titulo: string, lomo: Lomo): boolean {
  if (lomo.ancho < 30) return false;
  const letra = lomo.ancho >= LETRA_MAYOR ? LETRA_GRANDE : LETRA;
  const largo = (titulo.length * letra) / (lomo.ancho >= DOS_RENGLONES ? 2 : 1);
  const bordes = lomo.encuadernacion === 'nervios' ? NERVIOS : BORDES;
  return largo + bordes + SITIO_DEL_AUTOR <= lomo.alto;
}

export type Pieza =
  | { tipo: 'libro'; indice: number; recostado: boolean }
  | { tipo: 'adorno'; nombre: NombreDeAdorno };

export interface Balda {
  piezas: Pieza[];
}

const DE_CADA: Record<Decoracion, readonly NombreDeAdorno[]> = {
  plantas: ['potos', 'cactus', 'helecho', 'suculenta', 'lengua'],
  clasica: ['globo', 'reloj', 'lampara', 'vela', 'arena'],
  acogedora: ['gato', 'taza', 'farol', 'cuadro', 'buho'],
  mixta: ['potos', 'globo', 'gato', 'reloj', 'suculenta', 'lampara', 'buho', 'helecho', 'cuadro'],
  ninguna: []
};

/** El aire a cada lado de un adorno. */
export const AIRE = 14;
const anchoDeAdorno = (n: NombreDeAdorno) => ADORNOS[n].ancho + AIRE * 2;
/** Por debajo de esto, un adorno le quitaría a la balda demasiados libros. */
const BALDA_CON_ADORNO = 460;
/** Lo que pide de más un libro recostado sobre el de al lado. */
export const RECUESTO = 26;

/**
 * Reparte los libros en baldas, por su orden y sin partir ninguna.
 *
 * El adorno cambia de sitio de una balda a otra, y una de cada tres va solo de
 * libros: repetido en el mismo sitio dejaría de parecer puesto por alguien.
 * `minimas` completa el mueble con baldas sin libros hasta llenar la pantalla.
 */
export function repartir(
  lomos: readonly Lomo[],
  ancho: number,
  decoracion: Decoracion,
  minimas = 0
): Balda[] {
  const cuales = DE_CADA[decoracion];
  let turno = 0;
  const otro = () => cuales[turno++ % cuales.length] as NombreDeAdorno;
  const adornan = cuales.length > 0 && ancho >= BALDA_CON_ADORNO;
  const baldas: Balda[] = [];
  let i = 0;

  while (i < lomos.length) {
    const n = baldas.length;
    const adorno = adornan && n % 3 !== 2 ? otro() : null;
    let queda = ancho - (adorno ? anchoDeAdorno(adorno) : 0);
    const desde = i;
    while (i < lomos.length && (i === desde || (lomos[i] as Lomo).ancho <= queda)) {
      queda -= (lomos[i] as Lomo).ancho;
      i += 1;
    }
    const cuantos = i - desde;
    const ultimo = lomos[i - 1] as Lomo;
    const recostado = cuantos > 2 && ultimo.ancho < 56 && queda >= RECUESTO;
    const piezas: Pieza[] = Array.from({ length: cuantos }, (_, k) => ({
      tipo: 'libro',
      indice: desde + k,
      recostado: recostado && k === cuantos - 1
    }));
    if (recostado) queda -= RECUESTO;
    if (adorno) {
      const donde = n % 3 === 0 ? cuantos : 0;
      piezas.splice(donde, 0, { tipo: 'adorno', nombre: adorno });
    }
    // La última se queda a medias: lo que sobra se viste.
    if (adornan && i >= lomos.length) queda = vestir(piezas, queda, otro);
    baldas.push({ piezas });
  }

  while (baldas.length < minimas) {
    const piezas: Pieza[] = [];
    // Un mueble vacío lleno de adornos parecería una tienda de regalos.
    if (adornan) vestir(piezas, Math.min(ancho, 640), otro);
    baldas.push({ piezas });
  }
  return baldas;
}

/** Pone adornos mientras quepan holgados, dos como mucho. */
function vestir(piezas: Pieza[], sitio: number, otro: () => NombreDeAdorno): number {
  let queda = sitio;
  for (let k = 0; k < 2 && queda > 260; k += 1) {
    const nombre = otro();
    piezas.push({ tipo: 'adorno', nombre });
    queda -= anchoDeAdorno(nombre);
  }
  return queda;
}
