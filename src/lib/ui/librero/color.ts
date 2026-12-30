/** El color de un lomo: el que manda en su portada, con un título que se lea. */
import { huella } from './librero';

export type Rgb = readonly [number, number, number];

export interface Tintas {
  fondo: string;
  /** Para la etiqueta, los nervios y los filetes. */
  segundo: string;
  /** El título sobre `fondo`. */
  titulo: string;
  /** El título sobre `segundo`. */
  enSegundo: string;
}

const CREMA: Rgb = [250, 241, 220];
const TINTA: Rgb = [24, 18, 14];

export function luminancia([r, g, b]: Rgb): number {
  const c = (v: number) => {
    const s = v / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * c(r) + 0.7152 * c(g) + 0.0722 * c(b);
}

export function contraste(a: Rgb, b: Rgb): number {
  const [x, y] = [luminancia(a), luminancia(b)];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

const texto = (c: Rgb) => `#${c.map((v) => Math.round(v).toString(16).padStart(2, '0')).join('')}`;
const mezclar = (a: Rgb, b: Rgb, k: number): Rgb => [
  a[0] + (b[0] - a[0]) * k,
  a[1] + (b[1] - a[1]) * k,
  a[2] + (b[2] - a[2]) * k
];

/** Aparta el color de los tonos medios hasta que uno de los dos títulos se lea. */
function legible(fondo: Rgb): [fondo: Rgb, titulo: Rgb] {
  const claro = contraste(fondo, CREMA) >= contraste(fondo, TINTA);
  const [letra, hacia]: [Rgb, Rgb] = claro ? [CREMA, [0, 0, 0]] : [TINTA, [255, 255, 255]];
  let c = fondo;
  // Con margen sobre 4,5: el brillo del lomo aclara un poco lo que hay debajo.
  for (let k = 0; k < 14 && contraste(c, letra) < 6; k += 1) c = mezclar(c, hacia, 0.08);
  return [c, letra];
}

/** Una tela o una piel nunca son tan vivas como la tinta de una portada. */
function tenida(c: Rgb): Rgb {
  const gris = c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11;
  const viveza = (Math.max(...c) - Math.min(...c)) / 255;
  return mezclar(c, [gris, gris, gris], 0.1 + viveza * 0.28);
}

export function tintasDe(uno: Rgb, dos: Rgb): Tintas {
  const [principal, otro] = [tenida(uno), tenida(dos)];
  const [fondo, titulo] = legible(principal);
  // Si los dos se confunden, el segundo es el mismo color, más hondo o más claro.
  const base =
    contraste(fondo, otro) >= 1.5 ? otro : mezclar(fondo, titulo, titulo === CREMA ? 0.3 : 0.2);
  const [segundo, enSegundo] = legible(base);
  return {
    fondo: texto(fondo),
    segundo: texto(segundo),
    titulo: texto(titulo),
    enSegundo: texto(enSegundo)
  };
}

/** Los dos colores que más pesan en una imagen RGBA, a favor de los vivos. */
export function dominantes(datos: ArrayLike<number>): [Rgb, Rgb] | null {
  const cubos = new Map<number, [peso: number, r: number, g: number, b: number, n: number]>();
  for (let i = 0; i + 3 < datos.length; i += 4) {
    if ((datos[i + 3] as number) < 128) continue;
    const [r, g, b] = [datos[i], datos[i + 1], datos[i + 2]] as [number, number, number];
    const clave = ((r >> 5) << 6) | ((g >> 5) << 3) | (b >> 5);
    const viveza = (Math.max(r, g, b) - Math.min(r, g, b)) / 255;
    const c = cubos.get(clave) ?? [0, 0, 0, 0, 0];
    cubos.set(clave, [c[0] + 0.35 + viveza, c[1] + r, c[2] + g, c[3] + b, c[4] + 1]);
  }
  const orden = [...cubos.values()]
    .sort((a, b) => b[0] - a[0])
    .map(([, r, g, b, n]): Rgb => [r / n, g / n, b / n]);
  const primero = orden[0];
  if (!primero) return null;
  const lejos = (c: Rgb) =>
    Math.abs(c[0] - primero[0]) + Math.abs(c[1] - primero[1]) + Math.abs(c[2] - primero[2]);
  return [primero, orden.slice(1, 12).find((c) => lejos(c) > 120) ?? primero];
}

const TELAS: readonly Rgb[] = [
  [112, 34, 38],
  [30, 58, 88],
  [36, 74, 56],
  [122, 84, 36],
  [74, 44, 82],
  [52, 56, 64],
  [142, 70, 40],
  [28, 82, 90],
  [196, 180, 146]
];
const ORO: Rgb = [206, 168, 92];

/** Las de un libro sin portada: una tela de encuadernar, siempre la misma. */
export const tintasDeTela = (titulo: string): Tintas =>
  tintasDe(TELAS[huella(titulo) % TELAS.length] as Rgb, ORO);

const LADO = [24, 36] as const;
const TOPE = 600;
const sabidas = new Map<string, Tintas>();

/** Las que da una portada, o `null` si no se puede leer. */
export async function tintasDePortada(url: string): Promise<Tintas | null> {
  const ya = sabidas.get(url);
  if (ya) return ya;
  try {
    const imagen = new Image();
    imagen.crossOrigin = 'anonymous';
    imagen.src = url;
    await imagen.decode();
    const lienzo = document.createElement('canvas');
    [lienzo.width, lienzo.height] = LADO;
    const ctx = lienzo.getContext('2d', { willReadFrequently: true });
    if (!ctx) return null;
    ctx.drawImage(imagen, 0, 0, ...LADO);
    const dos = dominantes(ctx.getImageData(0, 0, ...LADO).data);
    if (!dos) return null;
    const t = tintasDe(...dos);
    if (sabidas.size >= TOPE) sabidas.delete(sabidas.keys().next().value ?? '');
    sabidas.set(url, t);
    return t;
  } catch {
    return null;
  }
}

export const tintasSabidas = (url: string) => sabidas.get(url);
