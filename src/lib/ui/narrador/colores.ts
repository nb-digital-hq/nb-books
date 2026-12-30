/**
 * Los colores del narrador y de donde lee: pieles, pelo, telas, madera, cielo.
 *
 * Es un mundo pintado, no interfaz: no sigue el tema, igual que no lo sigue una
 * foto. Fuera de este archivo, en esta carpeta, no se escribe ninguno.
 */
export const PIELES = [
  '#f6d7c3',
  '#eec1a2',
  '#dda37c',
  '#c68655',
  '#a5683e',
  '#80492b',
  '#6b3f29',
  '#52301f'
] as const;

export const PELOS = [
  '#17130f',
  '#2f2017',
  '#553521',
  '#82542c',
  '#b98645',
  '#e3c27a',
  '#9b3a21',
  '#8d8d92',
  '#e9e9ec',
  '#d1477f',
  '#4667d6',
  '#37a27a'
] as const;

export const ROPAS = [
  '#23242b',
  '#f1eee6',
  '#7c1f2d',
  '#c23b3b',
  '#d98a2b',
  '#e8c84a',
  '#3d7a4b',
  '#2f6f8f',
  '#31498c',
  '#6b3f8d',
  '#c9698f',
  '#8a6a4a'
] as const;

export const MATERIAL = {
  laton: '#c9a24d',
  cuero: '#1d1a1a',
  ojo: '#14110f',
  blancoOjo: '#f4f1ec',
  boca: '#4a1119',
  diente: '#f7f4ee',
  rubor: '#d2506a',
  cristal: '#15161f',
  reflejo: '#7f8bb0',
  hoja: '#f3ead2',
  agua: '#9fd3ea',
  vaso: '#d9eef5',
  metal: '#a9adb8',
  hierro: '#3a3d47'
} as const;

export const SALA = {
  nogal: '#6d452c',
  roble: '#a87a4c',
  pino: '#c79a63',
  muroCalido: '#7a4a3a',
  muroVerde: '#3f5f52',
  muroCrema: '#d8c4a0',
  muroEstudio: '#2c2b3d',
  espuma: '#413f58',
  ladrillo: '#93503e',
  junta: '#5e3730',
  piedra: '#8b8a90',
  alfombra: '#a23b42',
  alfombraAzul: '#35568c',
  borde: '#e0bd72',
  fuego: ['#ffe9a6', '#ffb03a', '#f0641f', '#a8321a'],
  neon: '#ff5d8f',
  neonFrio: '#58d0ff',
  verdes: ['#2f6b3c', '#4f9a4a', '#7cbd5c'],
  flores: ['#f0a0bd', '#ffe08a', '#ffffff'],
  dia: ['#7fc4ee', '#a5d8f3', '#cfeaf6'],
  nube: '#f6fbff',
  tarde: ['#4a3a78', '#b0597f', '#f09a62'],
  noche: ['#0d1030', '#1a1c4c', '#33306b'],
  lluvia: ['#2d3a52', '#40516c', '#5b6f8a'],
  estrella: '#eef2ff',
  luna: '#f7efcf',
  ciudad: ['#1b2145', '#262d58'],
  ventanaEncendida: '#ffd77a',
  lomos: ['#8c3038', '#2f5c86', '#3f7a52', '#c08a3c', '#6a4486', '#40444f', '#b8643c', '#2f7f88'],
  luzCalida: '#ffcf7a'
} as const;

export const ASIENTO = {
  sillon: '#8a2f3a',
  sofa: '#3f6f73',
  mecedora: '#8a5a34',
  estudio: '#26262f',
  puf: '#d9913b',
  rayado: '#e9dcc0'
} as const;
