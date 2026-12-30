/** Quién puede narrar, en qué sala y dónde se sienta. */
import type { Look } from './muneco';

export const SALAS = ['biblioteca', 'estudio', 'cabana', 'jardin', 'azotea', 'cafe'] as const;
export type Sala = (typeof SALAS)[number];

export const ASIENTOS = ['sillon', 'sofa', 'mecedora', 'estudio', 'puf'] as const;
export type Asiento = (typeof ASIENTOS)[number];

/**
 * Dónde sale: a un lado del libro, sin el libro, o en un cuadro en una esquina, con el
 * texto rodeándolo.
 */
export const COLOCACIONES = ['derecha', 'izquierda', 'cuadro', 'completa'] as const;
export type Colocacion = (typeof COLOCACIONES)[number];

export const ESQUINAS = [
  'arriba-izquierda',
  'arriba-derecha',
  'abajo-izquierda',
  'abajo-derecha'
] as const;
export type Esquina = (typeof ESQUINAS)[number];

export const TAMANOS = ['pequeno', 'mediano', 'grande'] as const;
export type Tamano = (typeof TAMANOS)[number];

const DE_BASE: Look = {
  mujer: false,
  piel: '#dda37c',
  pelo: '#2f2017',
  peinado: 2,
  barba: 0,
  gafas: 0,
  tocado: 0,
  colorTocado: '#31498c',
  prenda: 0,
  arriba: '#2f6f8f',
  dentro: '#f1eee6',
  bajo: 0,
  abajo: '#23242b',
  zapatos: '#8a6a4a',
  labios: null,
  aretes: false,
  cadena: false,
  altura: 1
};
const con = (l: Partial<Look>): Look => ({ ...DE_BASE, ...l });

/** Los de partida. Se guarda el nombre: el orden puede cambiar. */
export const ELENCO = {
  ines: con({
    mujer: true,
    peinado: 13,
    pelo: '#553521',
    gafas: 2,
    prenda: 2,
    arriba: '#7c1f2d',
    bajo: 2,
    abajo: '#8a6a4a',
    aretes: true
  }),
  bruno: con({
    piel: '#c68655',
    barba: 2,
    peinado: 9,
    prenda: 1,
    arriba: '#3d7a4b',
    abajo: '#31498c'
  }),
  amara: con({
    mujer: true,
    piel: '#6b3f29',
    pelo: '#17130f',
    peinado: 7,
    prenda: 5,
    arriba: '#d98a2b',
    aretes: true,
    labios: '#a8324a'
  }),
  teo: con({
    piel: '#f6d7c3',
    pelo: '#e9e9ec',
    peinado: 22,
    barba: 2,
    gafas: 2,
    prenda: 7,
    arriba: '#8a6a4a',
    altura: 0.96
  }),
  yuki: con({
    mujer: true,
    piel: '#f6d7c3',
    pelo: '#17130f',
    peinado: 12,
    prenda: 3,
    arriba: '#c9698f',
    abajo: '#f1eee6',
    altura: 0.94
  }),
  dario: con({
    piel: '#80492b',
    pelo: '#17130f',
    peinado: 5,
    prenda: 3,
    arriba: '#23242b',
    abajo: '#31498c',
    zapatos: '#f1eee6',
    cadena: true
  }),
  vera: con({
    mujer: true,
    piel: '#eec1a2',
    pelo: '#9b3a21',
    peinado: 17,
    prenda: 1,
    arriba: '#f1eee6',
    bajo: 1,
    abajo: '#31498c',
    labios: '#c23b3b'
  }),
  otto: con({
    piel: '#eec1a2',
    pelo: '#b98645',
    peinado: 6,
    barba: 3,
    tocado: 2,
    colorTocado: '#d98a2b',
    prenda: 0,
    arriba: '#31498c'
  })
} as const satisfies Record<string, Look>;

export type NombreDelElenco = keyof typeof ELENCO;
export const NOMBRES = Object.keys(ELENCO) as NombreDelElenco[];
