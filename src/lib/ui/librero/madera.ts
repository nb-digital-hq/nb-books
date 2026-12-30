/**
 * La madera del librero, dibujada con código: vetas, poros y algún nudo.
 *
 * Cada imagen se hace una vez y se repite a lo ancho sin que se note la junta.
 */
import type { Madera } from './aspecto';

type Rgb = readonly [number, number, number];

interface Receta {
  oscuro: Rgb;
  medio: Rgb;
  claro: Rgb;
  /** Cuánto se marca la veta, de 0 a 1. */
  veta: number;
  nudos: number;
}

const RECETAS: Record<Madera, Receta> = {
  nogal: { oscuro: [58, 34, 21], medio: [98, 62, 40], claro: [134, 91, 60], veta: 0.9, nudos: 1 },
  roble: {
    oscuro: [126, 86, 46],
    medio: [172, 126, 76],
    claro: [204, 162, 108],
    veta: 0.8,
    nudos: 1
  },
  cerezo: { oscuro: [92, 38, 24], medio: [140, 66, 42], claro: [176, 96, 64], veta: 0.6, nudos: 0 },
  pino: {
    oscuro: [178, 126, 66],
    medio: [214, 168, 104],
    claro: [234, 198, 142],
    veta: 0.7,
    nudos: 3
  },
  ebano: { oscuro: [20, 17, 17], medio: [38, 33, 32], claro: [62, 54, 51], veta: 0.7, nudos: 0 },
  blanca: {
    oscuro: [206, 201, 192],
    medio: [229, 225, 217],
    claro: [243, 240, 234],
    veta: 0.35,
    nudos: 0
  }
};

const azar = (x: number, y: number) => {
  let h = Math.imul(x, 0x27d4eb2d) ^ Math.imul(y, 0x165667b1);
  h = Math.imul(h ^ (h >>> 15), 0x85ebca77);
  h = Math.imul(h ^ (h >>> 13), 0xc2b2ae3d);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
const suave = (t: number) => t * t * (3 - 2 * t);

/** Ruido suave que se repite cada `vuelta` celdas a lo ancho. */
function ruido(x: number, y: number, vuelta: number): number {
  const [xi, yi] = [Math.floor(x), Math.floor(y)];
  const [u, v] = [suave(x - xi), suave(y - yi)];
  const [a, b] = [((xi % vuelta) + vuelta) % vuelta, (((xi + 1) % vuelta) + vuelta) % vuelta];
  const arriba = azar(a, yi) * (1 - u) + azar(b, yi) * u;
  const abajo = azar(a, yi + 1) * (1 - u) + azar(b, yi + 1) * u;
  return arriba * (1 - v) + abajo * v;
}

const ANCHO = 768;

function pintar(madera: Madera, alto: number, luz: number): string {
  const lienzo = document.createElement('canvas');
  lienzo.width = ANCHO;
  lienzo.height = alto;
  const ctx = lienzo.getContext('2d');
  if (!ctx) return '';
  const imagen = ctx.createImageData(ANCHO, alto);
  const { oscuro, medio, claro, veta, nudos } = RECETAS[madera];
  const sitios = Array.from({ length: nudos }, (_, k) => [
    (0.18 + ((k * 0.37 + azar(k, 7) * 0.2) % 0.8)) * ANCHO,
    (0.2 + azar(k, 9) * 0.6) * alto,
    7 + azar(k, 11) * 7
  ]);
  for (let y = 0; y < alto; y += 1) {
    for (let x = 0; x < ANCHO; x += 1) {
      // Cerca de un nudo las vetas lo rodean.
      let desvio = 0;
      let nudo = 0;
      for (const [nx, ny, r] of sitios as [number, number, number][]) {
        const d = Math.hypot((x - nx) / 2.6, y - ny) / r;
        if (d < 4) desvio += Math.exp(-d * d * 0.35) * 9 * Math.sign(y - ny || 1);
        nudo = Math.max(nudo, 1 - d);
      }
      const onda = ruido((x / ANCHO) * 4, y * 0.02 + 3, 4) * 26;
      const anillos = (y + onda + desvio) * 0.34 + ruido((x / ANCHO) * 8, y * 0.05, 8) * 5;
      const franja = 0.5 + 0.5 * Math.sin(anillos);
      const fibra = ruido((x / ANCHO) * 24, y * 1.7, 24);
      const poro = ruido((x / ANCHO) * 96, y * 2.6 + 50, 96) > 0.86 ? 0.22 : 0;
      let t = 0.5 + (franja - 0.5) * 0.7 * veta + (fibra - 0.5) * 0.55 - poro * veta;
      t = Math.min(1, Math.max(0, t - Math.max(0, nudo) * 0.8));
      const [a, b, k] = t < 0.5 ? [oscuro, medio, t * 2] : [medio, claro, t * 2 - 1];
      const p = (y * ANCHO + x) * 4;
      for (let c = 0; c < 3; c += 1) {
        imagen.data[p + c] = ((a[c] as number) * (1 - k) + (b[c] as number) * k) * luz;
      }
      imagen.data[p + 3] = 255;
    }
  }
  ctx.putImageData(imagen, 0, 0);
  return `url(${lienzo.toDataURL('image/webp', 0.9)})`;
}

export interface Tablones {
  /** El canto de las baldas y el marco. */
  canto: string;
  /** La trasera del mueble, en penumbra. */
  fondo: string;
}

const hechas = new Map<Madera, Tablones>();

export function tablonesDe(madera: Madera): Tablones {
  let t = hechas.get(madera);
  if (!t) {
    t = {
      canto: pintar(madera, 96, 1),
      fondo: pintar(madera, 244, madera === 'blanca' ? 0.84 : 0.56)
    };
    hechas.set(madera, t);
  }
  return t;
}
