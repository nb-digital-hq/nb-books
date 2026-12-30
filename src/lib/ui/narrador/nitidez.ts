/**
 * El dibujo, con el detalle que pide la pantalla.
 *
 * La escena se pinta con unas cien líneas de alto. En un cuadro pequeño eso es píxel
 * fino; a pantalla completa cada píxel mediría diez y se vería a bloques, con unos más
 * anchos que otros. Aquí se eligen dos cosas: cuántos píxeles de pantalla ocupa cada
 * punto de la escena, siempre enteros, y por cuánto se multiplica el dibujo antes de
 * llevarlo ahí, alisando los escalones de cada borde sin inventar colores ni emborronar.
 */
import type { Pixeles } from './pixel';

/** Las líneas que se buscan: quien lee ocupa la mitad del alto, y la sala, el resto. */
const LINEAS = 118;
/** Con menos, no cabe entero quien lee. */
const MINIMO = 88;

/** Lado de un punto en píxeles de pantalla, y por cuánto se multiplica el dibujo. */
const MEDIDAS: readonly (readonly [lado: number, veces: number])[] = [
  [1, 1],
  [2, 2],
  [3, 3],
  [4, 4],
  [6, 6],
  [8, 4],
  [9, 3],
  [12, 6],
  [16, 4],
  [18, 6],
  [24, 6]
];

/**
 * La medida para un hueco de esos píxeles de pantalla. En vertical manda el ancho: lo
 * que sobra por arriba es pared.
 */
export function medidaPara(ancho: number, alto: number): { lado: number; veces: number } {
  const manda = Math.min(alto, ancho * 1.12);
  let mejor: readonly [number, number] = [1, 1];
  let lejos = Number.POSITIVE_INFINITY;
  for (const m of MEDIDAS) {
    const lineas = manda / m[0];
    if (lineas < MINIMO && m[0] > 1) break;
    const d = Math.abs(Math.log(lineas / LINEAS));
    if (d < lejos) [mejor, lejos] = [m, d];
  }
  return { lado: mejor[0], veces: mejor[1] };
}

/** De una fila, desde dónde hasta dónde cambió; vacío si `desde` pasa de `hasta`. */
interface Cambios {
  desde: Int32Array;
  hasta: Int32Array;
}
const sinCambios = (h: number): Cambios => ({
  desde: new Int32Array(h),
  hasta: new Int32Array(h)
});

type Paso = (v: Uint32Array, w: number, h: number, s: Uint32Array, c: Cambios) => void;

/**
 * Cada punto pasa a ser 2×2, y las esquinas toman el color del borde que las cruza.
 *
 * Donde se cruzan dos diagonales no se sabe cuál va por delante: ahí no se toca nada, o
 * saldría una cruz de puntos sueltos.
 */
const porDos: Paso = (v, w, h, s, { desde, hasta }) => {
  const W = w * 2;
  for (let y = 0; y < h; y++) {
    const [sube, baja] = [y ? -w : 0, y < h - 1 ? w : 0];
    const fin = hasta[y] as number;
    for (let x = desde[y] as number; x <= fin; x++) {
      const i = y * w + x;
      const p = v[i] as number;
      const [izq, der] = [x ? -1 : 0, x < w - 1 ? 1 : 0];
      const [a, d] = [v[i + sube] as number, v[i + baja] as number];
      const [c, b] = [v[i + izq] as number, v[i + der] as number];
      const k = y * 2 * W + x * 2;
      s[k] = s[k + 1] = s[k + W] = s[k + W + 1] = p;
      if (a === d || c === b) continue;
      if (c === a && v[i + sube + izq] !== p) s[k] = a;
      if (a === b && v[i + sube + der] !== p) s[k + 1] = b;
      if (c === d && v[i + baja + izq] !== p) s[k + W] = c;
      if (d === b && v[i + baja + der] !== p) s[k + W + 1] = d;
    }
  }
};

/** Lo mismo, a 3×3. */
const porTres: Paso = (v, w, h, s, { desde, hasta }) => {
  const W = w * 3;
  for (let y = 0; y < h; y++) {
    const [sube, baja] = [y ? -w : 0, y < h - 1 ? w : 0];
    const fin = hasta[y] as number;
    for (let x = desde[y] as number; x <= fin; x++) {
      const i = y * w + x;
      const [izq, der] = [x ? -1 : 0, x < w - 1 ? 1 : 0];
      const p = v[i] as number;
      const [a, d] = [v[i + sube] as number, v[i + baja] as number];
      const [c, b] = [v[i + izq] as number, v[i + der] as number];
      const k = y * 3 * W + x * 3;
      for (const j of [k, k + W, k + W * 2]) s[j] = s[j + 1] = s[j + 2] = p;
      if (a === d || c === b) continue;
      const [ca, ab] = [v[i + sube + izq] as number, v[i + sube + der] as number];
      const [cd, db] = [v[i + baja + izq] as number, v[i + baja + der] as number];
      if (c === a && ca !== p) s[k] = a;
      if (a === b && ab !== p) s[k + 2] = b;
      if (c === d && cd !== p) s[k + W * 2] = c;
      if (d === b && db !== p) s[k + W * 2 + 2] = d;
      if ((c === a && ca !== p && ab !== p) || (a === b && ab !== p && ca !== p)) s[k + 1] = a;
      if ((c === a && ca !== p && cd !== p) || (c === d && cd !== p && ca !== p)) s[k + W] = c;
      if ((a === b && ab !== p && db !== p) || (d === b && db !== p && ab !== p)) s[k + W + 2] = b;
      if ((c === d && cd !== p && db !== p) || (d === b && db !== p && cd !== p))
        s[k + W * 2 + 1] = d;
    }
  }
};

const PASOS: Readonly<Record<number, readonly (2 | 3)[]>> = {
  1: [],
  2: [2],
  3: [3],
  4: [2, 2],
  6: [3, 2]
};

/**
 * Multiplica un dibujo, siempre en los mismos lienzos. Se hace doce veces por segundo y
 * casi todo sigue igual de una a otra: solo se rehace lo que cambió y su borde.
 */
export class Lupa {
  /** Lo que se enseña. */
  readonly datos: ImageData;
  readonly #pasos: { k: 2 | 3; w: number; h: number; sale: Uint32Array; c: Cambios }[] = [];
  readonly #antes: Uint32Array;
  #primera = true;

  constructor(
    readonly w: number,
    readonly h: number,
    readonly veces: number
  ) {
    this.datos = new ImageData(w * veces, h * veces);
    this.#antes = new Uint32Array(w * h);
    const pasos = PASOS[veces] ?? [];
    let [a, b] = [w, h];
    pasos.forEach((k, i) => {
      const ultimo = i === pasos.length - 1;
      const sale = ultimo
        ? new Uint32Array(this.datos.data.buffer)
        : new Uint32Array(a * b * k * k);
      this.#pasos.push({ k, w: a, h: b, sale, c: sinCambios(b) });
      [a, b] = [a * k, b * k];
    });
  }

  /** Devuelve si cambió algo respecto a la vez anterior. */
  ampliar(p: Pixeles): boolean {
    const primero = this.#pasos[0];
    if (!primero) {
      this.datos.data.set(p.datos.data);
      return true;
    }
    if (!this.#mirar(p.v, primero.c)) return false;
    let v = p.v;
    this.#pasos.forEach(({ k, w, h, sale, c }, i) => {
      (k === 2 ? porDos : porTres)(v, w, h, sale, c);
      v = sale;
      const sigue = this.#pasos[i + 1];
      if (sigue) crecer(c, k, w * k, sigue.c);
    });
    return true;
  }

  /** Apunta qué cambió, con un punto más por cada lado: cada uno mira a sus vecinos. */
  #mirar(v: Uint32Array, c: Cambios): boolean {
    const { w, h } = this;
    const antes = this.#antes;
    let alguno = false;
    c.desde.fill(w);
    c.hasta.fill(-1);
    for (let y = 0; y < h; y++) {
      let [a, b] = [y * w, y * w + w - 1];
      if (!this.#primera) {
        while (a <= b && v[a] === antes[a]) a++;
        while (b > a && v[b] === antes[b]) b--;
      }
      if (a > b) continue;
      alguno = true;
      const [x0, x1] = [Math.max(0, a - y * w - 1), Math.min(w - 1, b - y * w + 1)];
      for (let j = Math.max(0, y - 1); j <= Math.min(h - 1, y + 1); j++) {
        c.desde[j] = Math.min(c.desde[j] as number, x0);
        c.hasta[j] = Math.max(c.hasta[j] as number, x1);
      }
    }
    if (alguno) antes.set(v);
    this.#primera = false;
    return alguno;
  }
}

/** Lo que cambió, en las medidas del paso siguiente y con su punto de más. */
function crecer(c: Cambios, k: number, w: number, s: Cambios) {
  s.desde.fill(w);
  s.hasta.fill(-1);
  for (let y = 0; y < c.desde.length; y++) {
    if ((c.desde[y] as number) > (c.hasta[y] as number)) continue;
    const x0 = Math.max(0, (c.desde[y] as number) * k - 1);
    const x1 = Math.min(w - 1, ((c.hasta[y] as number) + 1) * k);
    for (let j = Math.max(0, y * k - 1); j <= Math.min(s.desde.length - 1, (y + 1) * k); j++) {
      s.desde[j] = Math.min(s.desde[j] as number, x0);
      s.hasta[j] = Math.max(s.hasta[j] as number, x1);
    }
  }
}
