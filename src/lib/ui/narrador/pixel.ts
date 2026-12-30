/**
 * Dibujar píxel a píxel: un lienzo pequeño, sin suavizado, y colores por escalas.
 *
 * Todo lo del concierto en 2D se pinta aquí con código, sin imágenes: así cada
 * persona, cada peinado y cada recinto salen con los colores que hagan falta.
 */

/** Un color listo para el lienzo (`0xAABBGGRR`); 0 es transparente. */
export type Tinta = number;
/** Un material: contorno, sombra honda, sombra, base, luz y brillo. */
export type Escala = readonly [Tinta, Tinta, Tinta, Tinta, Tinta, Tinta];

export const [CONTORNO, HONDA, SOMBRA, BASE, LUZ, BRILLO] = [0, 1, 2, 3, 4, 5] as const;

const acotar = (v: number, a: number, b: number) => Math.min(b, Math.max(a, v));

export function tinta(hex: string, alfa = 1): Tinta {
  const n = Number.parseInt(hex.slice(1, 7), 16);
  const [r, g, b] = [(n >> 16) & 255, (n >> 8) & 255, n & 255];
  return ((Math.round(alfa * 255) << 24) | (b << 16) | (g << 8) | r) >>> 0;
}

function aHsl(hex: string): [number, number, number] {
  const n = Number.parseInt(hex.slice(1, 7), 16);
  const [r, g, b] = [((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255];
  const [mas, menos] = [Math.max(r, g, b), Math.min(r, g, b)];
  const l = (mas + menos) / 2;
  const d = mas - menos;
  if (d === 0) return [0, 0, l];
  const s = d / (1 - Math.abs(2 * l - 1));
  let h = (r - g) / d + 4;
  if (mas === r) h = ((g - b) / d + 6) % 6;
  else if (mas === g) h = (b - r) / d + 2;
  return [h * 60, s, l];
}

function deHsl(h: number, s: number, l: number): Tinta {
  const a = s * Math.min(l, 1 - l);
  const c = (n: number) => {
    const k = (n + h / 30 + 12) % 12;
    return Math.round(255 * (l - a * Math.max(-1, Math.min(k - 3, 9 - k, 1))));
  };
  return ((255 << 24) | (c(4) << 16) | (c(8) << 8) | c(0)) >>> 0;
}

/** Acerca un tono a otro por el camino corto. */
function haciaTono(h: number, a: number, k: number): number {
  const d = ((a - h + 540) % 360) - 180;
  return (h + d * k + 360) % 360;
}

/** Los tonos de piel y otros cálidos claros: su sombra no puede volverse roja. */
const esPiel = (h: number, s: number, l: number) =>
  h > 8 && h < 40 && s > 0.2 && s < 0.85 && l > 0.12;

const guardadas = new Map<string, Escala>();

/**
 * La escala de un color. La sombra se enfría hacia el violeta y la luz se templa
 * hacia el amarillo, como en el píxel dibujado a mano; solo oscurecer lo ensucia.
 */
export function escala(hex: string): Escala {
  const ya = guardadas.get(hex);
  if (ya) return ya;
  const [h, s, l] = aHsl(hex);
  // Ni negro ni blanco del todo: haría falta sitio para la sombra y la luz.
  const m = acotar(l, 0.1, 0.9);
  const frio = (k: number) => haciaTono(h, 262, s < 0.06 ? 1 : k);
  const tibio = (k: number) => haciaTono(h, 48, s < 0.06 ? 0 : k);
  // En un tono muy claro la saturación engaña: al oscurecerlo tal cual saldría chillón.
  const color = s * (1 - Math.abs(2 * l - 1)) * 1.3;
  const viva = (k: number, tope: number) => {
    const suya = (s < 0.06 ? 0.1 : s) * (esPiel(h, s, l) ? 0.72 : 1) * 1.05;
    return acotar(Math.min(suya, color / (1 - Math.abs(2 * m * k - 1)) + 0.02), 0, tope);
  };
  const e: Escala = [
    deHsl(frio(0.3), viva(0.28, 0.55), acotar(m * 0.28, 0.04, 0.2)),
    deHsl(frio(0.2), viva(0.52, 0.9), m * 0.52),
    deHsl(frio(0.1), viva(0.74, 0.95), m * 0.74),
    deHsl(h, s, m),
    deHsl(tibio(0.12), s, m + (1 - m) * 0.24 + 0.02),
    deHsl(tibio(0.2), acotar(s * 0.9, 0, 1), m + (1 - m) * 0.5 + 0.04)
  ];
  guardadas.set(hex, e);
  return e;
}

export class Pixeles {
  readonly datos: ImageData;
  readonly v: Uint32Array;

  constructor(
    readonly w: number,
    readonly h: number
  ) {
    this.datos = new ImageData(w, h);
    this.v = new Uint32Array(this.datos.data.buffer);
  }

  limpiar() {
    this.v.fill(0);
  }

  punto(x: number, y: number, c: Tinta) {
    if (x >= 0 && y >= 0 && x < this.w && y < this.h) this.v[y * this.w + x] = c;
  }

  en(x: number, y: number): Tinta {
    return x >= 0 && y >= 0 && x < this.w && y < this.h ? (this.v[y * this.w + x] as number) : 0;
  }

  caja(x: number, y: number, w: number, h: number, c: Tinta) {
    const [x0, x1] = [Math.max(0, x), Math.min(this.w, x + w)];
    for (let j = Math.max(0, y); j < Math.min(this.h, y + h); j++) {
      this.v.fill(c, j * this.w + x0, j * this.w + Math.max(x0, x1));
    }
  }

  /** Elipse llena; `color` puede decidir según el sitio, de -1 a 1. */
  bola(
    cx: number,
    cy: number,
    rx: number,
    ry: number,
    color: Tinta | ((u: number, v: number) => Tinta)
  ) {
    for (let y = Math.floor(cy - ry); y <= cy + ry; y++) {
      for (let x = Math.floor(cx - rx); x <= cx + rx; x++) {
        const [u, v] = [(x - cx) / rx, (y - cy) / ry];
        if (u * u + v * v <= 1) this.punto(x, y, typeof color === 'number' ? color : color(u, v));
      }
    }
  }

  linea(x0: number, y0: number, x1: number, y1: number, c: Tinta, grueso = 1) {
    const n = Math.max(1, Math.ceil(Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0))));
    const o = Math.floor((grueso - 1) / 2);
    for (let i = 0; i <= n; i++) {
      const x = Math.round(x0 + ((x1 - x0) * i) / n) - o;
      const y = Math.round(y0 + ((y1 - y0) * i) / n) - o;
      if (grueso === 1) this.punto(x, y, c);
      else this.caja(x, y, grueso, grueso, c);
    }
  }

  /**
   * Dibuja un patrón: cada letra es un color de `tintas` y el espacio, nada. Con
   * `espejo`, de derecha a izquierda.
   */
  patron(
    x: number,
    y: number,
    filas: readonly string[],
    tintas: Readonly<Record<string, Tinta>>,
    espejo = false
  ) {
    filas.forEach((fila, j) => {
      for (let i = 0; i < fila.length; i++) {
        const c = tintas[fila[espejo ? fila.length - 1 - i : i] as string];
        if (c !== undefined) this.punto(x + i, y + j, c);
      }
    });
  }

  /** Rodea lo dibujado con una línea oscura de su mismo tono. */
  contornear(oscuro: (c: Tinta) => Tinta = oscurecer) {
    const { w, h, v } = this;
    const nuevo: [number, Tinta][] = [];
    for (let y = 0; y < h; y++) {
      for (let x = 0; x < w; x++) {
        const k = y * w + x;
        if (v[k]) continue;
        const c =
          (y > 0 && v[k - w]) ||
          (x > 0 && v[k - 1]) ||
          (x < w - 1 && v[k + 1]) ||
          (y < h - 1 && v[k + w]);
        if (c) nuevo.push([k, oscuro(c)]);
      }
    }
    for (const [k, c] of nuevo) v[k] = c;
  }

  /** Pone otro dibujo encima. */
  pegar(o: Pixeles, x: number, y: number) {
    for (let j = 0; j < o.h; j++) {
      for (let i = 0; i < o.w; i++) {
        const c = o.v[j * o.w + i];
        if (c) this.punto(x + i, y + j, c);
      }
    }
  }

  /** Una copia de una parte. */
  recortar(x: number, y: number, w: number, h: number): Pixeles {
    const o = new Pixeles(w, h);
    for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) o.v[j * w + i] = this.en(x + i, y + j);
    return o;
  }

  lienzo(): HTMLCanvasElement {
    const l = document.createElement('canvas');
    l.width = this.w;
    l.height = this.h;
    l.getContext('2d')?.putImageData(this.datos, 0, 0);
    return l;
  }
}

/** El contorno de un color: el mismo, muy oscuro y algo frío. */
export function oscurecer(c: Tinta): Tinta {
  const [r, g, b] = [c & 255, (c >> 8) & 255, (c >> 16) & 255];
  return (
    ((255 << 24) |
      (Math.round(b * 0.24 + 14) << 16) |
      (Math.round(g * 0.18 + 6) << 8) |
      Math.round(r * 0.22 + 10)) >>>
    0
  );
}

/** Mezcla dos tintas a partes iguales, o las que se digan. */
export function mezclar(a: Tinta, b: Tinta, k = 0.5): Tinta {
  const c = (d: number) => Math.round(((a >> d) & 255) * (1 - k) + ((b >> d) & 255) * k);
  return ((255 << 24) | (c(16) << 16) | (c(8) << 8) | c(0)) >>> 0;
}

/** Un azar que siempre da lo mismo para el mismo sitio. */
export function ruido(x: number, y: number, k = 0): number {
  let h = Math.imul(x, 0x27d4eb2d) + Math.imul(y, 0x165667b1) + Math.imul(k + 1, 0x9e3779b1);
  h = Math.imul(h ^ (h >>> 15), 0x85ebca77);
  h = Math.imul(h ^ (h >>> 13), 0xc2b2ae3d);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}
