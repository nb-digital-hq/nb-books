/**
 * Los peinados: cada uno es una silueta (de dónde a dónde llega el pelo) y una
 * textura. La luz, los mechones y los rizos los pone la textura, así que todos
 * salen con el mismo pulso y con cualquier color.
 *
 * Las medidas son de la cabeza: 20 de ancho por 20 de alto, con la frente arriba.
 */
import { BASE, BRILLO, type Escala, HONDA, LUZ, type Pixeles, ruido, SOMBRA } from './pixel';

type Textura = 'corta' | 'lisa' | 'onda' | 'rizo' | 'rasta';

export interface Peinado {
  /** Radios y altura del centro de la masa de pelo. */
  casco: readonly [rx: number, ry: number, cy: number];
  /** Hasta qué altura tapa la frente en cada columna. */
  linea: (x: number) => number;
  /** Hasta dónde bajan los lados, por fuera de la cara. */
  lados: number;
  /** El pelo de detrás: cuánto cae y cuánto se abre. */
  cae?: readonly [hasta: number, ancho: number];
  /** Mechones que caen por delante de los hombros. */
  delante?: number;
  textura: Textura;
  /** Los lados van rapados. */
  degradado?: boolean;
  /** Algo más, sobre la silueta: moños, coletas, una cresta. */
  extra?: (m: Masa) => void;
}

/** La silueta: qué puntos tienen pelo. */
export class Masa {
  readonly v: Uint8Array;
  constructor(
    readonly w: number,
    readonly h: number,
    readonly ox: number,
    readonly oy: number
  ) {
    this.v = new Uint8Array(w * h);
  }

  si(x: number, y: number, pone = 1) {
    const [a, b] = [Math.round(x + this.ox), Math.round(y + this.oy)];
    if (a >= 0 && b >= 0 && a < this.w && b < this.h) this.v[b * this.w + a] = pone;
  }

  hay(x: number, y: number): boolean {
    const [a, b] = [x + this.ox, y + this.oy];
    return a >= 0 && b >= 0 && a < this.w && b < this.h && this.v[b * this.w + a] === 1;
  }

  bola(cx: number, cy: number, rx: number, ry: number, vale?: (x: number, y: number) => boolean) {
    for (let y = Math.floor(cy - ry); y <= cy + ry; y++)
      for (let x = Math.floor(cx - rx); x <= cx + rx; x++)
        if (((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 <= 1 && (!vale || vale(x, y)))
          this.si(x, y);
  }
}

const raya = (en: number, alto: number, cae: number) => (x: number) =>
  alto + Math.min(cae, Math.abs(x - en) * 0.55);
const dentada = (y: number, k: number) => (x: number) => y + (ruido(x >> 1, k) > 0.5 ? 2 : 0);

/** En el orden en que se guardan: los nuevos, siempre al final. */
export const PEINADOS: readonly (Peinado | null)[] = [
  // 0: sin pelo.
  null,
  // 1: rapado.
  {
    casco: [10.4, 9.4, 8.6],
    linea: (x) => 4.2 + Math.abs(x - 9.5) * 0.16,
    lados: 9,
    textura: 'corta'
  },
  // 2: corto, con raya a un lado.
  {
    casco: [11.3, 11, 8],
    linea: (x) => (x < 5 ? 6 : 3.4 + (x - 5) * 0.16),
    lados: 10,
    textura: 'lisa'
  },
  // 3: hacia arriba.
  {
    casco: [11, 10.4, 8],
    linea: (x) => 3 + Math.abs(x - 9.5) * 0.22,
    lados: 9,
    textura: 'lisa',
    extra: (m) => {
      m.bola(10.5, -1.5, 9.4, 5.4);
      m.bola(14, -4, 5.4, 3.4);
    }
  },
  // 4: corto, con flequillo.
  { casco: [11.2, 10.8, 8], linea: dentada(6, 4), lados: 10, textura: 'lisa' },
  // 5: degradado, corto arriba.
  {
    casco: [10.3, 9.6, 8.4],
    linea: (x) => 3.4 + (Math.abs(x - 9.5) > 7 ? 2 : 0),
    lados: 9,
    textura: 'corta',
    degradado: true,
    extra: (m) => m.bola(9.5, 0.6, 9, 3.6)
  },
  // 6: rizado corto.
  {
    casco: [11.8, 11.4, 7.6],
    linea: (x) => 4 + (ruido(x >> 1, 7) > 0.5 ? 1.6 : 0),
    lados: 9,
    textura: 'rizo',
    degradado: true,
    extra: (m) => m.bola(9.5, -1, 10, 5)
  },
  // 7: afro.
  {
    casco: [16.5, 15.5, 5.4],
    linea: (x) => 3.4 + Math.abs(x - 9.5) * 0.14,
    lados: 14,
    textura: 'rizo'
  },
  // 8: media melena con raya en medio.
  { casco: [12.3, 11.6, 8], linea: raya(9.5, 2, 6), lados: 17, cae: [19, 12.4], textura: 'lisa' },
  // 9: despeinado, con cuerpo.
  {
    casco: [12.6, 12, 7.6],
    linea: dentada(5.4, 9),
    lados: 12,
    textura: 'onda',
    extra: (m) => {
      for (const [x, y] of [
        [-2, 2],
        [3, -4.6],
        [9, -5.4],
        [15, -4.4],
        [21, 2.4],
        [20.6, 7]
      ] as const)
        m.bola(x, y, 2.6, 2.4);
    }
  },
  // 10: rizos por los hombros.
  {
    casco: [13.6, 12.6, 7.2],
    linea: (x) => 3.4 + Math.abs(x - 7) * 0.3,
    lados: 19,
    cae: [23, 14],
    delante: 21,
    textura: 'rizo',
    extra: (m) => {
      m.si(6, 5);
      m.si(6, 6);
      m.si(7, 7);
    }
  },
  // 11: largo y liso, con raya en medio.
  {
    casco: [12, 11.4, 8],
    linea: raya(9.5, 1.8, 7),
    lados: 22,
    cae: [33, 12.6],
    delante: 30,
    textura: 'lisa'
  },
  // 12: largo y liso, con flequillo.
  {
    casco: [12, 11.4, 8],
    linea: (x) => 7 - (x % 5 === 2 ? 1 : 0),
    lados: 22,
    cae: [32, 12.6],
    delante: 28,
    textura: 'lisa'
  },
  // 13: largo y ondulado.
  {
    casco: [13, 12, 7.6],
    linea: raya(7, 2, 7),
    lados: 24,
    cae: [34, 15.4],
    delante: 31,
    textura: 'onda'
  },
  // 14: largo y rizado.
  {
    casco: [15, 13.4, 7],
    linea: (x) => 3 + Math.abs(x - 9.5) * 0.3,
    lados: 24,
    cae: [32, 17],
    delante: 29,
    textura: 'rizo'
  },
  // 15: recto, por la barbilla.
  {
    casco: [12.4, 11.4, 8],
    linea: (x) => 6.6 - (x % 4 === 1 ? 1 : 0),
    lados: 18,
    cae: [19, 12.8],
    textura: 'lisa'
  },
  // 16: coleta alta.
  {
    casco: [10.8, 10.4, 8.2],
    linea: (x) => 2.8 + Math.abs(x - 9.5) * 0.3,
    lados: 9,
    textura: 'lisa',
    extra: (m) => {
      m.bola(9.5, -4, 4.4, 3.6);
      for (let y = -4; y < 30; y++) {
        const a = 3.6 + Math.min(2.4, (y + 4) * 0.3) - Math.max(0, y - 21) * 0.4;
        const x = 18 + Math.min(6, (y + 6) * 0.7) - Math.max(0, y - 14) * 0.14;
        for (let i = -a; i <= a; i++) m.si(x + i, y);
      }
    }
  },
  // 17: recogido en un moño.
  {
    casco: [10.8, 10.4, 8.2],
    linea: (x) => 2.8 + Math.abs(x - 9.5) * 0.3,
    lados: 9,
    textura: 'lisa',
    extra: (m) => m.bola(9.5, -5, 5, 4.4)
  },
  // 18: corto, con el flequillo de lado.
  {
    casco: [11.6, 11.4, 7.8],
    linea: (x) => (x < 13 ? 7.6 - x * 0.12 : 4 + (x - 13) * 0.5),
    lados: 12,
    textura: 'lisa',
    extra: (m) => m.bola(8, -1.4, 9, 4)
  },
  // 19: rastas o trenzas.
  {
    casco: [12, 11.6, 7.8],
    linea: (x) => 4 + Math.abs(x - 9.5) * 0.24,
    lados: 24,
    cae: [30, 13],
    delante: 25,
    textura: 'rasta'
  },
  // 20: cresta.
  {
    casco: [10, 9, 8.6],
    linea: () => 3.2,
    lados: 8,
    textura: 'lisa',
    degradado: true,
    extra: (m) => {
      for (let y = -9; y < 4; y++)
        for (let x = 9.5 - 3.4 - (y + 9) * 0.1; x <= 9.5 + 3.4 + (y + 9) * 0.1; x++)
          if (y > -9 + (Math.round(x) % 3) * 1.6) m.si(x, y);
    }
  },
  // 21: dos coletas.
  {
    casco: [11, 10.6, 8.2],
    linea: raya(9.5, 2, 5),
    lados: 10,
    textura: 'lisa',
    extra: (m) => {
      for (const s of [-1, 1])
        for (let y = 3; y < 24; y++) {
          const a = 1.6 + Math.min(2.6, (y - 3) * 0.5) - Math.max(0, y - 16) * 0.34;
          for (let i = -a; i <= a; i++) m.si(9.5 + s * (13.6 + Math.min(2, y * 0.14)) + i, y);
        }
    }
  },
  // 22: con entradas.
  {
    casco: [10.7, 10, 8.4],
    linea: (x) => (x < 5 || x > 14 ? 1 : 3) + (x < 2 || x > 17 ? 4 : 0),
    lados: 11,
    textura: 'corta'
  },
  // 23: largo, echado hacia atrás.
  {
    casco: [11.6, 11, 8],
    linea: (x) => 2.4 + Math.abs(x - 9.5) * 0.2,
    lados: 20,
    cae: [28, 13],
    delante: 22,
    textura: 'onda'
  }
];

type Tono = 1 | 2 | 3 | 4 | 5;

/** Cada mechón sale de la coronilla: su ángulo dice cuál es. */
function lisa(x: number, y: number, onda: number): Tono {
  const dx = x - 9.5 + onda * Math.sin(y * 0.55 + (x > 9.5 ? 1 : 0));
  const dy = y + 7;
  const lejos = Math.hypot(dx, dy);
  const mechon = y > 13 ? Math.round(dx) : Math.round(Math.atan2(dx, Math.max(1, dy)) * 11);
  const suerte = ruido(mechon, 3);
  // El brillo da la vuelta a la cabeza, como un aro partido.
  if (lejos > 9.4 && lejos < 12.4 && y < 8) return suerte > 0.8 ? BRILLO : LUZ;
  if (y > 13 && ruido(mechon, 5) > 0.7) return LUZ;
  if (suerte < 0.26) return SOMBRA;
  return y > 25 && suerte < 0.5 ? SOMBRA : BASE;
}

/** Rizos sueltos: cada uno, una bolita con su luz, y ninguno en fila con otro. */
function rizo(x: number, y: number): Tono {
  let cerca = 99;
  let [cx, cy] = [0, 0];
  const [ci, cj] = [Math.floor((x + 60) / 4), Math.floor((y + 60) / 4)];
  for (let j = cj - 1; j <= cj + 1; j++) {
    for (let i = ci - 1; i <= ci + 1; i++) {
      const [px, py] = [i * 4 + ruido(i, j, 1) * 3.6 - 60, j * 4 + ruido(i, j, 2) * 3.6 - 60];
      const d = Math.hypot(x - px, y - py);
      if (d < cerca) [cerca, cx, cy] = [d, px, py];
    }
  }
  if (cerca > 2.5) return HONDA;
  const luz = cx - x + (cy - y);
  if (luz > 1.5) return y < 5 && ruido(x, y, 3) > 0.6 ? BRILLO : LUZ;
  return luz < -1 ? SOMBRA : BASE;
}

function rasta(x: number, y: number): Tono {
  const i = (x + 40) % 3;
  if (i === 2) return HONDA;
  if ((y + 40 + Math.floor((x + 40) / 3)) % 4 === 0) return SOMBRA;
  return i === 0 && y < 12 ? LUZ : BASE;
}

function corta(x: number, y: number): Tono {
  const lejos = Math.hypot(x - 9.5, y + 5);
  if (lejos > 6 && lejos < 8.4 && ruido(x, y, 2) > 0.45) return LUZ;
  return ruido(x, y, 1) > 0.72 ? SOMBRA : BASE;
}

const TEXTURAS: Record<Textura, (x: number, y: number) => Tono> = {
  corta,
  rizo,
  rasta,
  lisa: (x, y) => lisa(x, y, 0),
  onda: (x, y) => lisa(x, y, 1.7)
};

/** Pasa la silueta al dibujo, con la textura y la sombra del borde. */
function pintar(p: Pixeles, m: Masa, textura: Textura, e: Escala, detras: boolean) {
  const de = TEXTURAS[textura];
  for (let b = 0; b < m.h; b++) {
    for (let a = 0; a < m.w; a++) {
      if (!m.v[b * m.w + a]) continue;
      const [x, y] = [a - m.ox, b - m.oy];
      let tono: number = de(x, y);
      // Lo de detrás va en sombra; por delante, el borde de abajo a la derecha.
      if (detras) tono = Math.max(HONDA, tono - 1);
      else if (!m.hay(x + 1, y) || !m.hay(x, y + 1)) tono = Math.max(HONDA, tono - 1);
      p.punto(a, b, e[tono] as number);
    }
  }
}

/** Por dónde va la cara: ahí el pelo solo entra hasta su línea. */
const enCara = (x: number) => x >= 0 && x <= 19;

/**
 * Pinta un peinado con la cabeza en `ox, oy`. `capa`: lo de detrás del cuerpo o lo de
 * delante de la cara.
 */
export function peinar(
  p: Pixeles,
  n: number,
  e: Escala,
  [ox, oy]: readonly [number, number],
  capa: 'detras' | 'delante',
  /** Por encima de esta altura lo tapa un sombrero. */
  tope = -99
) {
  const q = PEINADOS[n];
  if (!q) return;
  const m = new Masa(p.w, p.h, ox, oy);
  if (capa === 'detras') melena(m, q);
  else porDelante(m, q);
  if (tope > -99) borrar(m, -20, 40, -16, tope);
  if (q.degradado && capa !== 'detras') desvanecer(p, m, e, q);
  pintar(p, m, q.textura, e, capa === 'detras');
}

function borrar(m: Masa, x0: number, x1: number, y0: number, y1: number) {
  for (let y = y0; y < y1; y++) for (let x = x0; x < x1; x++) m.si(x, y, 0);
}

/** Lo que cae por la espalda. */
function melena(m: Masa, { cae, casco: [rx] }: Peinado) {
  if (!cae) return;
  const [hasta, ancho] = cae;
  for (let y = 4; y < hasta; y++) {
    const a = Math.min(ancho, rx + (y - 4) * 0.35) - Math.max(0, y - hasta + 4) * 0.9;
    for (let x = 9.5 - a; x <= 9.5 + a; x++)
      // Las puntas no acaban todas a la vez.
      if (y < hasta - 3 * ruido(Math.round(x) >> 1, 11)) m.si(x, y);
  }
}

function porDelante(m: Masa, q: Peinado) {
  const [rx, ry, cy] = q.casco;
  m.bola(9.5, cy, rx, ry, (x, y) => (enCara(x) ? y < q.linea(x) : y < q.lados));
  if (q.delante) mechones(m, q.delante);
  q.extra?.(m);
}

/** Los de delante dejan ver la cara y caen sobre los hombros. */
function mechones(m: Masa, hasta: number) {
  for (let y = 8; y < hasta; y++)
    for (const s of [-1, 1])
      for (let i = 0; i < 4 - Math.max(0, y - hasta + 3); i++) m.si(9.5 + s * (10.5 + i), y);
}

/** Los lados rapados: el pelo se va aclarando hacia la oreja. */
function desvanecer(p: Pixeles, m: Masa, e: Escala, q: Peinado) {
  for (let y = 2; y < 12; y++) {
    for (let x = -1; x <= 20; x++) {
      if ((x >= 1 && x <= 18) || !m.hay(x, y)) continue;
      m.si(x, y, 0);
      if (y < q.lados && ruido(x, y, 9) > (y - 2) / 10) p.punto(x + m.ox, y + m.oy, e[SOMBRA]);
    }
  }
}
